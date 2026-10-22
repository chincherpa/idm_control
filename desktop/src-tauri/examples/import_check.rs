//! Prüft den CSV-Import gegen ein Verzeichnis, ohne die App-DB anzufassen
//! (In-Memory-DB): Dry-Run, echter Import, Wiederholung.
//!
//!     cargo run --example import_check -- ../../logs

use idm_control_lib::db::Db;
use idm_control_lib::db::import::import_legacy_csv;

fn main() {
    let dir = std::env::args().nth(1).expect("Verzeichnis angeben");
    let mut db = Db::open_in_memory().unwrap();
    for (label, dry) in [("dry-run", true), ("import", false), ("re-import", false)] {
        let r = import_legacy_csv(&mut db, dir.as_ref(), dry).unwrap();
        println!(
            "{label}: files={} rows_read={} inserted={} skipped={} warnings={:?}",
            r.files.len(),
            r.rows_read(),
            r.inserted(),
            r.skipped(),
            r.warnings
        );
    }
}
