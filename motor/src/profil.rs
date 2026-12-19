use serde::{Deserialize, Serialize};

/// Un interval de valori DMX, capetele incluse.
pub type Interval = [u8; 2];

/// Mijlocul intervalului. Valorile de la margine pot nimeri între două poziții
/// ale roții (gobo sau culoare) și aparatul tremură.
pub fn mijloc(i: Interval) -> u8 {
    ((i[0] as u16 + i[1] as u16) / 2) as u8
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Culoare {
    pub nume: String,
    pub hex: String,
    pub interval: Interval,
}

/// Pe ce canal (de la 1) stă fiecare funcție a aparatului.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Harta {
    pub culoare: usize,
    pub shutter: usize,
    pub dimmer: usize,
    pub gobo: usize,
    pub prisma: usize,
    pub prisma_rotire: usize,
    pub frost: usize,
    pub focus: usize,
    pub pan: usize,
    pub pan_fin: usize,
    pub tilt: usize,
    pub tilt_fin: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shutter {
    pub inchis: Interval,
    pub strobo: Interval,
    pub deschis: Interval,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profil {
    pub id: String,
    pub nume: String,
    /// Fals până când fiecare valoare e verificată pe aparatul real.
    pub confirmat: bool,
    pub canale: usize,
    pub pan_grade: f64,
    pub tilt_grade: f64,
    pub harta: Harta,
    pub shutter: Shutter,
    pub culori: Vec<Culoare>,
}

impl Profil {
    pub fn din_json(text: &str) -> Result<Self, String> {
        let p: Profil = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let h = &p.harta;
        let canale = [
            h.culoare, h.shutter, h.dimmer, h.gobo, h.prisma, h.prisma_rotire, h.frost, h.focus,
            h.pan, h.pan_fin, h.tilt, h.tilt_fin,
        ];
        for (i, c) in canale.iter().enumerate() {
            if *c == 0 || *c > p.canale {
                return Err(format!("{}: canalul {c} nu există", p.nume));
            }
            if canale[..i].contains(c) {
                return Err(format!("{}: canalul {c} e folosit de două ori", p.nume));
            }
        }
        if p.culori.is_empty() {
            return Err(format!("{}: nu are nicio culoare", p.nume));
        }
        Ok(p)
    }
}
