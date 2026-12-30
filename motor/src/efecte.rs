//! Efectele de moment (strobo, strobo alb, blitz, pulsație) și secvențele lor, care merg singure pe tempoul piesei.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Efect {
    Strobo,
    Alb,
    Blitz,
    /// Blitzul clipește pe bătăile piesei, câte o pereche de beam-uri pe rând.
    BlitzTempo,
    /// Lumina pulsează pe bătăile piesei (după tap), în culorile și mișcarea de acum.
    Pulsatie,
}

/// La Pulsație: cât din intensitate rămâne acum, cu vârful pe fiecare bătaie; nu se stinge de tot.
pub fn puls(batai: f64) -> f64 {
    0.1 + 0.9 * (0.5 + 0.5 * (batai * std::f64::consts::TAU).cos())
}

/// Un pas dintr-o secvență: un efect, ținut câteva măsuri (o măsură = 4 bătăi).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PasEfect {
    pub efect: Efect,
    pub masuri: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Secventa {
    pub nume: String,
    pub pasi: Vec<PasEfect>,
    /// Schimbată de utilizator: nu se mai ia din versiunea nouă.
    #[serde(default)]
    pub modificata: bool,
}

/// Cât poate ține un pas, în măsuri.
pub const MASURI: [u32; 5] = [1, 2, 4, 8, 16];
pub const PASI_MAX: usize = 8;
pub const BATAI_PE_MASURA: f64 = 4.0;
/// Tempoul folosit până se bate primul tap.
pub const TEMPO_IMPLICIT: f64 = 128.0;

impl Secventa {
    fn noua(nume: &str, pasi: &[(Efect, u32)]) -> Self {
        Self { nume: nume.into(), pasi: pasi.iter().map(|&(efect, masuri)| PasEfect { efect, masuri }).collect(), modificata: false }
    }

    pub fn batai(&self) -> f64 {
        self.pasi.iter().map(|p| p.masuri as f64 * BATAI_PE_MASURA).sum()
    }

    /// Pasul la care s-a ajuns după atâtea bătăi de la pornire.
    pub fn pas_la(&self, batai: f64) -> Option<usize> {
        let mut capat = 0.0;
        self.pasi.iter().position(|p| {
            capat += p.masuri as f64 * BATAI_PE_MASURA;
            batai < capat
        })
    }
}

/// Pașii primiți din fereastră, curățați: măsuri doar dintre cele permise, cel mult PASI_MAX.
pub fn curata(pasi: Vec<PasEfect>) -> Vec<PasEfect> {
    pasi.into_iter()
        .take(PASI_MAX)
        .map(|p| PasEfect { masuri: *MASURI.iter().min_by_key(|m| m.abs_diff(p.masuri)).unwrap(), ..p })
        .collect()
}

pub fn initiale() -> Vec<Secventa> {
    use Efect::*;
    vec![
        Secventa::noua("Refren", &[(Blitz, 4), (Alb, 8), (Strobo, 4)]),
        Secventa::noua("Drop", &[(Alb, 4), (BlitzTempo, 4)]),
        Secventa::noua("Blitz pe tempo", &[(BlitzTempo, 8)]),
        Secventa::noua("Final de piesă", &[(Strobo, 2), (Alb, 2), (Blitz, 4)]),
    ]
}

/// Ce secvență merge acum și cât a mers din ea; fereastra o întreabă des, ca să arate progresul.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rulare {
    pub care: usize,
    pub pas: usize,
    /// 0–1, din toată secvența.
    pub progres: f64,
}
