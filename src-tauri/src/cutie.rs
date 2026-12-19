//! Cutia DMX de pe USB. Merg cele două familii care apar ca port serial:
//! - „simplă” (tip Open DMX, cu cip FTDI sau CH340): programul face singur tot semnalul;
//! - „Pro” (tip Enttec DMX USB Pro): cutia face semnalul, noi îi trimitem doar valorile.

use crate::blocheaza;
use motor::Cadru;
use serde::{Deserialize, Serialize};
use serialport::{ClearBuffer, DataBits, FlowControl, Parity, SerialPort, SerialPortType, StopBits};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Cipurile folosite de obicei în cutiile DMX: pe acestea le încercăm singuri.
const CUNOSCUTE: [u16; 2] = [0x0403, 0x1A86];

/// Cutii pe care le recunoaștem, dar cu care încă nu știm să vorbim.
const NESUPORTATE: [(u16, Option<u16>, &str); 3] = [
    (0x16C0, Some(0x05DC), "uDMX"),
    (0x10CF, None, "Velleman"),
    (0x6244, None, "Sunlite / Daslight"),
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tip {
    Simpla,
    Pro,
}

/// Ce a ales utilizatorul; `None` înseamnă automat.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Preferinta {
    pub port: Option<String>,
    pub tip: Option<Tip>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Port {
    pub nume: String,
    pub descriere: String,
    /// Are un cip întâlnit în cutiile DMX.
    pub probabil: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct StareCutie {
    /// `lipsa`, `conectata`, `ocupata`, `eroare` sau `nesuportata`
    pub fel: &'static str,
    pub port: Option<String>,
    pub tip: Option<Tip>,
    pub detalii: String,
    pub porturi: Vec<Port>,
}

fn porturi() -> Vec<Port> {
    let mut p: Vec<Port> = serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| match p.port_type {
            SerialPortType::UsbPort(u) => Some(Port {
                descriere: u.product.unwrap_or_else(|| format!("USB {:04X}:{:04X}", u.vid, u.pid)),
                probabil: CUNOSCUTE.contains(&u.vid),
                nume: p.port_name,
            }),
            _ => None,
        })
        .collect();
    p.sort_by(|a, b| (!a.probabil, &a.nume).cmp(&(!b.probabil, &b.nume)));
    p
}

fn usb() -> Vec<nusb::DeviceInfo> {
    use nusb::MaybeFuture;
    nusb::list_devices().wait().map(|d| d.collect()).unwrap_or_default()
}

/// Lista aparatelor USB, pentru identificarea unei cutii necunoscute.
pub fn lista_usb() -> Vec<String> {
    usb()
        .iter()
        .map(|d| {
            format!(
                "{:04X}:{:04X} {} {}",
                d.vendor_id(),
                d.product_id(),
                d.manufacturer_string().unwrap_or("-"),
                d.product_string().unwrap_or("-")
            )
        })
        .collect()
}

fn nesuportata() -> Option<&'static str> {
    usb().iter().find_map(|d| {
        NESUPORTATE
            .iter()
            .find(|(v, p, _)| *v == d.vendor_id() && p.is_none_or(|p| p == d.product_id()))
            .map(|x| x.2)
    })
}

/// Un mesaj în protocolul Enttec Pro.
fn mesaj_pro(eticheta: u8, date: &[u8]) -> Vec<u8> {
    let [jos, sus] = (date.len() as u16).to_le_bytes();
    let mut m = vec![0x7E, eticheta, jos, sus];
    m.extend_from_slice(date);
    m.push(0xE7);
    m
}

/// Pachetul DMX: codul de start 0, apoi cele 512 canale.
fn cu_cod_start(cadru: &Cadru) -> [u8; 513] {
    let mut d = [0u8; 513];
    d[1..].copy_from_slice(cadru);
    d
}

/// Răspunsul unei cutii Pro la „ce parametri ai?” (3) sau „ce serie ai?” (10).
fn raspuns_pro(primit: &[u8]) -> bool {
    (0..primit.len()).any(|i| match primit[i..] {
        [0x7E, 3 | 10, jos, sus, ..] => {
            primit.get(i + 4 + u16::from_le_bytes([jos, sus]) as usize) == Some(&0xE7)
        }
        _ => false,
    })
}

struct Cutie {
    port: Box<dyn SerialPort>,
    tip: Tip,
}

impl Cutie {
    fn deschide(nume: &str, tip: Option<Tip>) -> Result<Self, serialport::Error> {
        let mut port = serialport::new(nume, 250_000)
            .data_bits(DataBits::Eight)
            .parity(Parity::None)
            .stop_bits(StopBits::Two)
            .flow_control(FlowControl::None)
            .timeout(Duration::from_millis(250))
            .open()?;
        let tip = match tip {
            Some(t) => t,
            None if intreaba(&mut *port)? => Tip::Pro,
            None => Tip::Simpla,
        };
        // La cutiile simple, RTS coborât pune cutia pe emisie.
        port.write_request_to_send(false)?;
        Ok(Self { port, tip })
    }

    fn trimite(&mut self, cadru: &Cadru) -> io::Result<()> {
        let inceput = Instant::now();
        let date = cu_cod_start(cadru);
        match self.tip {
            Tip::Pro => {
                self.port.write_all(&mesaj_pro(6, &date))?;
                asteapta(inceput, 25);
            }
            Tip::Simpla => {
                // Pauza care anunță începutul pachetului; standardul cere minimum 92 µs.
                self.port.set_break()?;
                std::thread::sleep(Duration::from_micros(200));
                self.port.clear_break()?;
                std::thread::sleep(Duration::from_micros(50));
                self.port.write_all(&date)?;
                self.port.flush()?;
                // 513 octeți × 44 µs = 22,6 ms. Nu începem pachetul următor peste acesta.
                asteapta(inceput, 25);
            }
        }
        Ok(())
    }
}

fn asteapta(de_la: Instant, ms: u64) {
    std::thread::sleep(Duration::from_millis(ms).saturating_sub(de_la.elapsed()));
}

/// O cutie Pro răspunde la întrebări; una simplă nu are cum.
fn intreaba(port: &mut dyn SerialPort) -> Result<bool, serialport::Error> {
    port.clear(ClearBuffer::All)?;
    port.write_all(&mesaj_pro(3, &[0, 0]))?;
    port.write_all(&mesaj_pro(10, &[]))?;
    let (inceput, mut primit, mut bucata) = (Instant::now(), Vec::new(), [0u8; 256]);
    while inceput.elapsed() < Duration::from_millis(400) {
        if port.bytes_to_read()? > 0 {
            let n = port.read(&mut bucata)?;
            primit.extend_from_slice(&bucata[..n]);
            if raspuns_pro(&primit) {
                return Ok(true);
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(false)
}

/// Firul cutiei: o caută, trimite semnalul și o reconectează singur dacă a fost scoasă.
pub fn bucla(
    cadru: Arc<Mutex<Cadru>>,
    preferinta: Arc<Mutex<Preferinta>>,
    anunta: impl Fn(StareCutie),
) {
    loop {
        let p = blocheaza(&preferinta).clone();
        let porturi = porturi();
        let ales = match &p.port {
            Some(nume) => porturi.iter().find(|x| &x.nume == nume),
            None => porturi.iter().find(|x| x.probabil),
        };
        let baza = StareCutie { porturi: porturi.clone(), ..Default::default() };
        if let Some(port) = ales {
            let cu_port = StareCutie { port: Some(port.nume.clone()), detalii: port.descriere.clone(), ..baza };
            match Cutie::deschide(&port.nume, p.tip) {
                Ok(mut cutie) => {
                    anunta(StareCutie { fel: "conectata", tip: Some(cutie.tip), ..cu_port.clone() });
                    while *blocheaza(&preferinta) == p {
                        let c = *blocheaza(&cadru);
                        if cutie.trimite(&c).is_err() {
                            anunta(StareCutie { fel: "lipsa", ..cu_port.clone() });
                            break;
                        }
                    }
                    // Fără pauză lungă: la o atingere de cablu luminile trebuie să revină repede.
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
                Err(e) => {
                    let ocupat = matches!(e.kind(), serialport::ErrorKind::NoDevice)
                        || matches!(e.kind(), serialport::ErrorKind::Io(io::ErrorKind::PermissionDenied));
                    anunta(StareCutie {
                        fel: if ocupat { "ocupata" } else { "eroare" },
                        detalii: if ocupat { cu_port.detalii.clone() } else { e.to_string() },
                        ..cu_port
                    });
                }
            }
        } else if let Some(nume) = nesuportata() {
            anunta(StareCutie { fel: "nesuportata", detalii: nume.into(), ..baza });
        } else {
            anunta(StareCutie { fel: "lipsa", ..baza });
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pachetul_pro_e_corect() {
        let mut c = [0u8; 512];
        (c[0], c[511]) = (11, 99);
        let m = mesaj_pro(6, &cu_cod_start(&c));
        assert_eq!(m.len(), 518);
        assert_eq!(m[..6], [0x7E, 6, 0x01, 0x02, 0, 11]);
        assert_eq!(m[516..], [99, 0xE7]);
    }

    #[test]
    fn recunoaste_cutia_pro() {
        assert!(raspuns_pro(&[0x7E, 10, 4, 0, 1, 2, 3, 4, 0xE7]));
        assert!(raspuns_pro(&[0xFF, 0x7E, 3, 5, 0, 1, 1, 9, 1, 40, 0xE7]), "cu zgomot înainte");
        assert!(!raspuns_pro(&[]));
        assert!(!raspuns_pro(&[0x7E, 10, 4, 0, 1, 2]), "răspuns neterminat");
        assert!(!raspuns_pro(&mesaj_pro(6, &[0; 10])), "propriul semnal întors nu contează");
    }
}
