use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Verbindung zu {host}:{port} fehlgeschlagen: {reason}")]
    Connect {
        host: String,
        port: u16,
        reason: String,
    },
    #[error("Zeitüberschreitung nach {0} ms")]
    Timeout(u64),
    #[error("Modbus-Exception bei {key}@{addr}: {code}")]
    Exception {
        key: String,
        addr: u16,
        code: String,
    },
    #[error("Transportfehler: {0}")]
    Transport(String),
    #[error("Register '{0}' unbekannt")]
    UnknownRegister(String),
    #[error("Register {0} ist nicht beschreibbar (access=R)")]
    NotWritable(String),
    #[error("{key}: Wert {value} {bound}")]
    OutOfRange {
        key: String,
        value: String,
        bound: String,
    },
    #[error("{key}: Typ passt nicht (erwartet {expected}, erhalten {got})")]
    TypeMismatch {
        key: String,
        expected: String,
        got: String,
    },
    #[error("Datenbankfehler: {0}")]
    Db(String),
    #[error("Konfigurationsfehler: {0}")]
    Config(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Connect { .. } => "connect",
            AppError::Timeout(_) => "timeout",
            AppError::Exception { .. } => "exception",
            AppError::Transport(_) => "transport",
            AppError::UnknownRegister(_) => "unknown_register",
            AppError::NotWritable(_) => "not_writable",
            AppError::OutOfRange { .. } => "out_of_range",
            AppError::TypeMismatch { .. } => "type_mismatch",
            AppError::Db(_) => "db",
            AppError::Config(_) => "config",
        }
    }

    /// Transport-/Verbindungsfehler vergiften den tokio-modbus-`Context`;
    /// der Aufrufer muss die Verbindung danach verwerfen.
    pub fn poisons_connection(&self) -> bool {
        matches!(
            self,
            AppError::Connect { .. } | AppError::Timeout(_) | AppError::Transport(_)
        )
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("AppError", 2)?;
        st.serialize_field("code", self.code())?;
        st.serialize_field("message", &self.to_string())?;
        st.end()
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Db(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_code_and_german_message() {
        let j = serde_json::to_value(AppError::Timeout(5000)).unwrap();
        assert_eq!(j["code"], "timeout");
        assert_eq!(j["message"], "Zeitüberschreitung nach 5000 ms");
    }
}
