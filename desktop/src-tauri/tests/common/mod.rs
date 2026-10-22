//! In-Process-Modbus-TCP-Gerät für Integrationstests.
//!
//! Hält Input-/Holding-Register und Coils in HashMaps, beantwortet unbekannte
//! Adressen mit `IllegalDataAddress` (das echte Verhalten von Register 1090) und
//! protokolliert jeden Request, damit Tests Function-Code und Payload prüfen können.
#![allow(dead_code)]

use std::collections::HashMap;
use std::future::{self, Future};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::net::TcpListener;
use tokio_modbus::prelude::*;
use tokio_modbus::server::tcp::{Server, accept_tcp_connection};

#[derive(Debug, Clone, PartialEq)]
pub struct Logged {
    pub unit: u8,
    pub fc: u8,
    pub addr: u16,
    pub words: Vec<u16>,
    pub coil: Option<bool>,
}

#[derive(Default)]
pub struct DeviceState {
    pub input: HashMap<u16, u16>,
    pub holding: HashMap<u16, u16>,
    pub coils: HashMap<u16, bool>,
    pub log: Vec<Logged>,
}

#[derive(Clone, Default)]
pub struct MockDevice {
    pub state: Arc<Mutex<DeviceState>>,
    /// Wenn gesetzt, bleiben alle Requests unbeantwortet (simuliertes Kabelziehen).
    pub hang: Arc<AtomicBool>,
}

impl MockDevice {
    pub fn set_hang(&self, v: bool) {
        self.hang.store(v, Ordering::SeqCst);
    }

    /// Belegt alle Register der Tabelle mit 0 (Floats/Words) bzw. false (Coils).
    pub fn populate_all(&self) {
        use idm_control_lib::registers::{Access, DType, REGISTERS};
        for r in REGISTERS {
            let zeros = vec![0; r.dtype.word_count() as usize];
            match (r.dtype, r.access) {
                (DType::Bool, _) => self.set_coil(r.addr, false),
                (_, Access::R) => self.set_input_words(r.addr, &zeros),
                _ => self.set_holding_words(r.addr, &zeros),
            }
        }
    }

    pub fn set_input_words(&self, addr: u16, words: &[u16]) {
        let mut s = self.state.lock().unwrap();
        for (i, w) in words.iter().enumerate() {
            s.input.insert(addr + i as u16, *w);
        }
    }
    pub fn set_holding_words(&self, addr: u16, words: &[u16]) {
        let mut s = self.state.lock().unwrap();
        for (i, w) in words.iter().enumerate() {
            s.holding.insert(addr + i as u16, *w);
        }
    }
    pub fn set_coil(&self, addr: u16, v: bool) {
        self.state.lock().unwrap().coils.insert(addr, v);
    }
    pub fn holding(&self, addr: u16) -> Option<u16> {
        self.state.lock().unwrap().holding.get(&addr).copied()
    }
    pub fn coil(&self, addr: u16) -> Option<bool> {
        self.state.lock().unwrap().coils.get(&addr).copied()
    }
    pub fn log(&self) -> Vec<Logged> {
        self.state.lock().unwrap().log.clone()
    }
    pub fn clear_log(&self) {
        self.state.lock().unwrap().log.clear();
    }

    fn handle(&self, req: SlaveRequest<'static>) -> Result<Response, ExceptionCode> {
        let unit = req.slave;
        let req = req.request;
        let mut s = self.state.lock().unwrap();
        let fc = req.function_code().value();
        let read_words = |map: &HashMap<u16, u16>, addr: u16, cnt: u16| {
            (addr..addr + cnt)
                .map(|a| {
                    map.get(&a)
                        .copied()
                        .ok_or(ExceptionCode::IllegalDataAddress)
                })
                .collect::<Result<Vec<_>, _>>()
        };
        let (entry, resp) = match req {
            Request::ReadCoils(addr, _) => {
                let v = s
                    .coils
                    .get(&addr)
                    .copied()
                    .ok_or(ExceptionCode::IllegalDataAddress);
                (
                    Logged {
                        unit,
                        fc,
                        addr,
                        words: vec![],
                        coil: None,
                    },
                    v.map(|b| Response::ReadCoils(vec![b])),
                )
            }
            Request::ReadInputRegisters(addr, cnt) => (
                Logged {
                    unit,
                    fc,
                    addr,
                    words: vec![],
                    coil: None,
                },
                read_words(&s.input, addr, cnt).map(Response::ReadInputRegisters),
            ),
            Request::ReadHoldingRegisters(addr, cnt) => (
                Logged {
                    unit,
                    fc,
                    addr,
                    words: vec![],
                    coil: None,
                },
                read_words(&s.holding, addr, cnt).map(Response::ReadHoldingRegisters),
            ),
            Request::WriteSingleRegister(addr, w) => {
                let ok = s.holding.contains_key(&addr);
                if ok {
                    s.holding.insert(addr, w);
                }
                (
                    Logged {
                        unit,
                        fc,
                        addr,
                        words: vec![w],
                        coil: None,
                    },
                    if ok {
                        Ok(Response::WriteSingleRegister(addr, w))
                    } else {
                        Err(ExceptionCode::IllegalDataAddress)
                    },
                )
            }
            Request::WriteMultipleRegisters(addr, words) => {
                let ok = (addr..addr + words.len() as u16).all(|a| s.holding.contains_key(&a));
                if ok {
                    for (i, w) in words.iter().enumerate() {
                        s.holding.insert(addr + i as u16, *w);
                    }
                }
                let n = words.len() as u16;
                (
                    Logged {
                        unit,
                        fc,
                        addr,
                        words: words.into_owned(),
                        coil: None,
                    },
                    if ok {
                        Ok(Response::WriteMultipleRegisters(addr, n))
                    } else {
                        Err(ExceptionCode::IllegalDataAddress)
                    },
                )
            }
            Request::WriteSingleCoil(addr, v) => {
                let ok = s.coils.contains_key(&addr);
                if ok {
                    s.coils.insert(addr, v);
                }
                (
                    Logged {
                        unit,
                        fc,
                        addr,
                        words: vec![],
                        coil: Some(v),
                    },
                    if ok {
                        Ok(Response::WriteSingleCoil(addr, v))
                    } else {
                        Err(ExceptionCode::IllegalDataAddress)
                    },
                )
            }
            _ => (
                Logged {
                    unit,
                    fc,
                    addr: 0,
                    words: vec![],
                    coil: None,
                },
                Err(ExceptionCode::IllegalFunction),
            ),
        };
        s.log.push(entry);
        resp
    }
}

impl tokio_modbus::server::Service for MockDevice {
    type Request = SlaveRequest<'static>;
    type Response = Response;
    type Exception = ExceptionCode;
    type Future = Pin<Box<dyn Future<Output = Result<Response, ExceptionCode>> + Send>>;

    fn call(&self, req: Self::Request) -> Self::Future {
        if self.hang.load(Ordering::SeqCst) {
            return Box::pin(future::pending());
        }
        Box::pin(future::ready(self.handle(req)))
    }
}

/// Startet das Mock-Gerät auf einem freien Port. Läuft, bis der Test-Runtime endet.
pub async fn spawn(dev: MockDevice) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = Server::new(listener);
    tokio::spawn(async move {
        let dev = dev.clone();
        let new_service = move |_| Ok(Some(dev.clone()));
        let on_connected = move |stream, socket_addr| {
            let new_service = new_service.clone();
            async move { accept_tcp_connection(stream, socket_addr, new_service) }
        };
        let _ = server.serve(&on_connected, |_err| {}).await;
    });
    addr
}

/// Nimmt Verbindungen an, antwortet aber nie — für den Timeout-Test.
pub async fn spawn_black_hole() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((sock, _)) = listener.accept().await {
            held.push(sock);
        }
    });
    addr
}
