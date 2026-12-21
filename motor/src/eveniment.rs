//! Cum sunt puse beam-urile la evenimentul curent.
//!
//! Direcțiile sunt cele din sală, văzute de public, aceleași pentru orice montaj:
//! - lateral: 0 = drept în față, plus = dreapta, minus = stânga;
//! - înălțime: 0 = drept în jos, 90 = orizontal, 180 = drept în sus.

use crate::profil::Profil;
use serde::{Deserialize, Serialize};

pub const CORECTIE_MAX: f64 = 20.0;
/// Cel mai mic spațiu dintre două limite opuse.
const ZONA_MIN: f64 = 4.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zona {
    pub stanga: f64,
    pub dreapta: f64,
    pub jos: f64,
    pub sus: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Montaj {
    /// Fals = atârnat pe schelă; adevărat = în picioare, pe case.
    pub pe_case: bool,
    /// Beam-ul se mișcă în oglindă față de ce ne așteptăm.
    pub intoarce: bool,
    /// Grade adăugate ca beam-ul să bată drept, dacă e prins puțin strâmb.
    pub corectie: [f64; 2],
    /// Unde are voie să bată; fără = oriunde poate ajunge.
    pub zona: Option<Zona>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Eveniment {
    /// Câte beam-uri sunt folosite, începând cu primul.
    pub active: usize,
    pub montaje: Vec<Montaj>,
}

impl Eveniment {
    pub fn nou(cate: usize) -> Self {
        Self { active: cate, montaje: vec![Montaj::default(); cate] }
    }

    /// Aduce valorile în limite, oricum ar fi venit (din interfață sau dintr-un fișier stricat).
    pub fn corecteaza(mut self, cate: usize) -> Self {
        self.montaje.resize(cate, Montaj::default());
        self.active = self.active.clamp(1, cate.max(1));
        for m in &mut self.montaje {
            for c in &mut m.corectie {
                *c = if c.is_finite() { c.clamp(-CORECTIE_MAX, CORECTIE_MAX) } else { 0.0 };
            }
            if let Some(z) = &mut m.zona {
                if ![z.stanga, z.dreapta, z.jos, z.sus].iter().all(|v| v.is_finite()) {
                    m.zona = None;
                    continue;
                }
                z.stanga = z.stanga.clamp(-180.0, 180.0 - ZONA_MIN);
                z.dreapta = z.dreapta.clamp(z.stanga + ZONA_MIN, 180.0);
                z.jos = z.jos.clamp(0.0, 180.0 - ZONA_MIN);
                z.sus = z.sus.clamp(z.jos + ZONA_MIN, 180.0);
            }
        }
        self
    }
}

impl Montaj {
    /// Până unde poate bate beam-ul, cu tot cu limitele alese: (lateral, înălțime).
    pub fn cursa(&self, p: &Profil) -> [(f64, f64); 2] {
        let t = p.tilt_grade / 2.0;
        let inaltime = if self.pe_case { (180.0 - t, 225.0) } else { (-45.0, t) };
        let Some(z) = &self.zona else { return [(-180.0, 180.0), inaltime] };
        // O zonă la care beam-ul nu ajunge îl lasă la marginea cea mai apropiată.
        let h = |v: f64| v.clamp(inaltime.0, inaltime.1);
        [(z.stanga, z.dreapta), (h(z.jos), h(z.sus))]
    }

    /// Drumul invers: din unghiurile motoarelor (pan, tilt) în direcția din sală.
    pub fn din_fizic(&self, p: &Profil, pan: f64, tilt: f64) -> [f64; 2] {
        let mut pan = pan - p.pan_fata;
        let mut tilt = tilt - p.tilt_grade / 2.0;
        if self.intoarce {
            pan = -pan;
        }
        if self.pe_case {
            pan = -pan;
            tilt = 180.0 - tilt;
        }
        [pan - self.corectie[0], tilt - self.corectie[1]]
    }

    /// Din direcția din sală în unghiurile motoarelor: (pan, tilt).
    pub fn fizic(&self, p: &Profil, lateral: f64, inaltime: f64) -> (f64, f64) {
        let mut pan = lateral + self.corectie[0];
        let mut tilt = inaltime + self.corectie[1];
        if self.pe_case {
            // Răsturnat, dar tot cu meniul spre sală: stânga devine dreapta, susul devine jos.
            pan = -pan;
            tilt = 180.0 - tilt;
        }
        if self.intoarce {
            pan = -pan;
        }
        (
            (p.pan_fata + pan).clamp(0.0, p.pan_grade),
            (p.tilt_grade / 2.0 + tilt).clamp(0.0, p.tilt_grade),
        )
    }
}
