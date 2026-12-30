//! Mișcările: o formă desenată în jurul direcției alese.
//! Ca la mișcările clasice, beam-urile fac de regulă aceeași figură, în același loc, fiecare pe urma celui dinainte.

use crate::drum::{self, Punct};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// După atâtea ture, faza o ia de la capăt fără salt, la orice mișcare.
pub const PERIOADA: f64 = 32.0;
/// Mișcările importate au cheia cu acest început.
pub const IMPORT: &str = "import:";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fel {
    /// Nu se mișcă: beam-urile se strâng spre mijloc.
    SpreCentru,
    Cerc,
    Opt,
    Clepsidra,
    Stea,
    ZigZag,
    Val,
    Lateral,
    Vertical,
    Evantai,
    Foarfeca,
    /// Fiecare beam pe drumul lui, prin toată zona.
    TotRingul,
    /// Lentă, aparent la întâmplare.
    Plimbare,
}

/// Cum merg beam-urile unul față de altul.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mod {
    /// Aceeași figură, fiecare pe urma celui dinainte.
    #[default]
    Impreuna,
    /// Stânga face invers față de dreapta.
    Oglinda,
    /// 1 și 3 într-o parte, 2 și 4 în cealaltă.
    Alternativ,
    /// Fiecare cu ritmul și sensul lui.
    Haotic,
}

impl Mod {
    pub const TOATE: [Mod; 4] = [Mod::Impreuna, Mod::Oglinda, Mod::Alternativ, Mod::Haotic];
}

/// Pentru „haotic”: ritmuri care se reiau toate după `PERIOADA` ture, ca să nu apară salturi.
const RITM: [f64; 4] = [1.0, 37.0 / 32.0, 27.0 / 32.0, 34.0 / 32.0];
const DEFAZAJ: [f64; 4] = [0.0, 0.37, 0.71, 0.19];
const SENS: [[f64; 2]; 4] = [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];

impl Fel {
    pub const TOATE: [Fel; 13] = [
        Fel::SpreCentru, Fel::Cerc, Fel::Opt, Fel::Clepsidra, Fel::Stea, Fel::ZigZag, Fel::Val, Fel::Lateral,
        Fel::Vertical, Fel::Evantai, Fel::Foarfeca, Fel::TotRingul, Fel::Plimbare,
    ];

    pub fn cheie(self) -> String {
        serde_json::to_value(self).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
    }

    pub fn din(cheie: &str) -> Option<Fel> {
        serde_json::from_value(serde_json::Value::String(cheie.into())).ok()
    }

    fn initiale(self) -> Reglaje {
        let (viteza, marime, decalaj) = match self {
            Fel::SpreCentru => (1.0, 15.0, 0.0),
            Fel::Cerc => (6.0, 30.0, 0.12),
            Fel::Opt => (3.5, 50.0, 0.07),
            Fel::Clepsidra => (3.5, 45.0, 0.07),
            Fel::Stea => (3.0, 45.0, 0.08),
            Fel::ZigZag => (3.0, 45.0, 0.06),
            Fel::Val => (2.5, 40.0, 0.05),
            Fel::Lateral => (5.0, 40.0, 0.08),
            Fel::Vertical => (5.0, 30.0, 0.08),
            Fel::Evantai => (6.0, 30.0, 0.0),
            Fel::Foarfeca => (6.0, 30.0, 0.0),
            Fel::TotRingul => (4.0, 60.0, 0.25),
            Fel::Plimbare => (1.5, 35.0, 0.75),
        };
        Reglaje { viteza, marime, decalaj, mod_: Mod::Impreuna }
    }

    /// Cât din mărime folosește pe fiecare direcție: [lateral, înălțime].
    pub fn intindere(self) -> [f64; 2] {
        match self {
            Fel::Cerc | Fel::Stea | Fel::TotRingul => [1.0, 1.0],
            Fel::Opt => [1.0, 0.45],
            Fel::Clepsidra | Fel::ZigZag => [1.0, 0.6],
            Fel::Val => [1.0, 0.45],
            Fel::Vertical => [0.0, 1.0],
            Fel::SpreCentru | Fel::Lateral | Fel::Evantai | Fel::Foarfeca => [1.0, 0.0],
            Fel::Plimbare => [1.0, 0.6],
        }
    }

    /// De câte ori mai repede se mișcă beam-urile, față de un cerc, când se schimbă decalajul.
    pub fn efect_decalaj(self) -> f64 {
        match self {
            Fel::Opt | Fel::Clepsidra => 2.0,
            Fel::Stea | Fel::ZigZag | Fel::Val => 3.0,
            Fel::Plimbare | Fel::TotRingul => self.ture_decalaj(),
            _ => 1.0,
        }
    }

    /// Câte ture înseamnă un decalaj de 100%. La drumurile libere, mai multe, ca beam-urile să nu pară că se urmăresc.
    fn ture_decalaj(self) -> f64 {
        if matches!(self, Fel::Plimbare | Fel::TotRingul) { 4.0 } else { 1.0 }
    }

    /// Ascultă de felul în care merg beam-urile unul față de altul?
    pub fn are_mod(self) -> bool {
        !matches!(self, Fel::SpreCentru | Fel::Evantai | Fel::Foarfeca)
    }

    /// Unde e beam-ul `i` din `n` la momentul `faza` (în ture); ambele valori între -1 și 1.
    pub fn forma(self, m: Mod, faza: f64, decalaj: f64, i: usize, n: usize) -> [f64; 2] {
        // Locul față de mijlocul rândului: negativ = stânga.
        let loc = i as f64 - (n.max(1) - 1) as f64 / 2.0;
        let margine = if n < 2 { 0.0 } else { loc / ((n - 1) as f64 / 2.0) };
        let pereche = loc.abs().floor();
        let s = |ture: f64| (ture * TAU).sin();
        let c = |ture: f64| (ture * TAU).cos();
        match self {
            // Cei din stânga bat spre dreapta și invers.
            Fel::SpreCentru => return [-margine, 0.0],
            Fel::Evantai => {
                let m = if n < 2 { 1.0 } else { margine };
                return [m * (1.0 - c(faza + decalaj * pereche)) / 2.0, 0.0];
            }
            Fel::Foarfeca => {
                let sens = if i % 2 == 0 { 1.0 } else { -1.0 };
                return [sens * s(faza + decalaj * (i / 2) as f64), 0.0];
            }
            _ => {}
        }
        let j = i % 4;
        let (rand, faza, sens) = match m {
            Mod::Impreuna => (i as f64, faza, [1.0, 1.0]),
            Mod::Oglinda => (pereche, faza, if loc < 0.0 { [-1.0, 1.0] } else { [1.0, 1.0] }),
            Mod::Alternativ => ((i / 2) as f64, faza, if i % 2 == 1 { [-1.0, -1.0] } else { [1.0, 1.0] }),
            // Drumurile libere au deja ritmurile lor; restul primesc unul propriu pentru fiecare beam.
            Mod::Haotic if matches!(self, Fel::Plimbare | Fel::TotRingul) => (i as f64, faza + DEFAZAJ[j], SENS[j]),
            Mod::Haotic => (i as f64, faza * RITM[j] + DEFAZAJ[j], SENS[j]),
        };
        let u = faza + decalaj * rand;
        let v = match self {
            Fel::Cerc => [s(u), c(u)],
            Fel::Opt => [s(u), s(2.0 * u)],
            Fel::Val => [s(u), s(3.0 * u)],
            Fel::Lateral => [s(u), 0.0],
            Fel::Vertical => [0.0, s(u)],
            Fel::Clepsidra => figura(&CLEPSIDRA, u),
            Fel::Stea => figura(&STEA, u),
            Fel::ZigZag => figura(&ZIGZAG, u),
            _ => {
                // Ritmuri care nu se potrivesc între ele, deci drumul nu pare că se repetă.
                let u = (faza + self.ture_decalaj() * decalaj * rand) / PERIOADA;
                let (a, b) = if self == Fel::TotRingul { (5.0 * u, 3.0 * u) } else { (0.0, 0.0) };
                [
                    0.6 * s(19.0 * u + a) + 0.4 * s(29.0 * u + 0.3 + b),
                    0.6 * s(23.0 * u + 0.1 + b) + 0.4 * s(13.0 * u + 0.6 + a),
                ]
            }
        };
        [0, 1].map(|x| (v[x] * sens[x]).clamp(-1.0, 1.0))
    }
}

/// Figurile cu colțuri, ca puncte prin care trece pe rând.
const CLEPSIDRA: [[f64; 2]; 4] = [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
const STEA: [[f64; 2]; 5] = [[0.0, 1.0], [0.59, -0.81], [-0.95, 0.31], [0.95, 0.31], [-0.59, -0.81]];
const ZIGZAG: [[f64; 2]; 10] = [
    [-1.0, 1.0], [1.0, 0.5], [-1.0, 0.0], [1.0, -0.5], [-1.0, -1.0],
    [1.0, -1.0], [-1.0, -0.5], [1.0, 0.0], [-1.0, 0.5], [1.0, 1.0],
];

fn figura(puncte: &[[f64; 2]], u: f64) -> [f64; 2] {
    let p = drum::egal(puncte);
    drum::pozitie(&p, u.rem_euclid(1.0) * puncte.len() as f64)
}

/// Mișcările clasice, aduse din proiectul LumiDMX al lui Alex și făcute mai line (16 biți, drum lin).
pub fn clasice() -> Vec<Importata> {
    serde_json::from_str(include_str!("../miscari/clasice.json")).expect("mișcările clasice")
}

/// O mișcare adusă dintr-un proiect LumiDMX: drumul fiecărui beam, exact cum era programat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Importata {
    pub nume: String,
    /// Mijlocul figurii, în direcțiile din sală.
    pub centru: [f64; 2],
    /// Jumătatea lățimii și a înălțimii figurii, în grade.
    pub raza: [f64; 2],
    /// Drumul fiecărui beam, față de centru.
    pub drumuri: Vec<Vec<Punct>>,
}

impl Importata {
    pub fn durata(&self) -> f64 {
        self.drumuri.first().map_or(0.0, |d| d.iter().map(|p| p.drum + p.sta).sum())
    }

    /// Beam-ul `i` din `n`. Mișcările sunt făcute pentru 4 beam-uri: până la 4, ca în original;
    /// la mai multe, fiecare ia locul cel mai apropiat dintr-un rând de 4 (marginile ca marginile).
    pub fn forma(&self, faza: f64, i: usize, n: usize) -> [f64; 2] {
        let cate = self.drumuri.len().max(1);
        let loc = if n > 4 { (i as f64 * 3.0 / (n - 1) as f64).round() as usize } else { i };
        let k = loc % cate;
        let Some(d) = self.drumuri.get(k) else { return [0.0; 2] };
        let p = drum::pozitie(d, faza.rem_euclid(1.0) * self.durata());
        [0, 1].map(|x| if self.raza[x] > 0.0 { (p[x] / self.raza[x]).clamp(-1.0, 1.0) } else { 0.0 })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reglaje {
    /// Ture pe minut.
    pub viteza: f64,
    /// În grade; la mișcările importate, în procente din mărimea originală.
    pub marime: f64,
    /// Cât de departe vine fiecare beam în urma celui dinainte: 0 = deloc, 1 = o tură întreagă.
    pub decalaj: f64,
    #[serde(rename = "mod")]
    pub mod_: Mod,
}

impl Default for Reglaje {
    fn default() -> Self {
        Fel::Cerc.initiale()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Miscare {
    pub pornita: bool,
    /// Numele unei mișcări BeamDeck sau `import:` urmat de numele celei importate.
    pub fel: String,
    /// Fiecare mișcare își ține minte reglajele. Ce lipsește primește valorile inițiale.
    pub reglaje: BTreeMap<String, Reglaje>,
}

impl Default for Miscare {
    fn default() -> Self {
        Self { pornita: false, fel: Fel::Cerc.cheie(), reglaje: BTreeMap::new() }.corecteaza(&[])
    }
}

/// Ce desenează o mișcare: una de-a noastră sau una importată.
#[derive(Clone, Copy)]
pub enum Forma<'a> {
    Proprie(Fel),
    Importata(&'a Importata),
}

impl<'a> Forma<'a> {
    pub fn din(cheie: &str, importate: &'a [Importata]) -> Option<Self> {
        match cheie.strip_prefix(IMPORT) {
            Some(nume) => importate.iter().find(|m| m.nume == nume).map(Forma::Importata),
            None => Fel::din(cheie).map(Forma::Proprie),
        }
    }

    fn initiale(self) -> Reglaje {
        match self {
            Forma::Proprie(f) => f.initiale(),
            Forma::Importata(m) => Reglaje {
                viteza: if m.durata() > 0.0 { (60.0 / m.durata()).min(60.0) } else { 1.0 },
                marime: 100.0,
                decalaj: 0.0,
                mod_: Mod::Impreuna,
            },
        }
    }

    /// Cât de departe ajunge, în grade, la mărimea dată.
    pub fn intindere(self, marime: f64) -> [f64; 2] {
        match self {
            Forma::Proprie(f) => f.intindere().map(|x| x * marime),
            Forma::Importata(m) => m.raza.map(|x| x * marime / 100.0),
        }
    }

    pub fn efect_decalaj(self) -> f64 {
        match self {
            Forma::Proprie(f) => f.efect_decalaj(),
            Forma::Importata(_) => 1.0,
        }
    }

    pub fn forma(self, m: Mod, faza: f64, decalaj: f64, i: usize, n: usize) -> [f64; 2] {
        match self {
            Forma::Proprie(f) => f.forma(m, faza, decalaj, i, n),
            Forma::Importata(x) => x.forma(faza, i, n),
        }
    }
}

impl Miscare {
    pub fn corecteaza(mut self, importate: &[Importata]) -> Self {
        if Forma::din(&self.fel, importate).is_none() {
            self.fel = Fel::Cerc.cheie();
        }
        let chei = Fel::TOATE.map(Fel::cheie).into_iter().chain(importate.iter().map(|m| format!("{IMPORT}{}", m.nume)));
        for cheie in chei {
            let implicit = Forma::din(&cheie, importate).map(Forma::initiale).unwrap_or_default();
            // La cele importate, mărimea e în procente din cea originală.
            let max_marime = if cheie.starts_with(IMPORT) { 300.0 } else { 60.0 };
            let r = self.reglaje.entry(cheie).or_insert_with(|| implicit.clone());
            for (v, implicit, max) in [
                (&mut r.viteza, implicit.viteza, 60.0),
                (&mut r.marime, implicit.marime, max_marime),
                (&mut r.decalaj, implicit.decalaj, 1.0),
            ] {
                *v = if v.is_finite() { v.clamp(0.0, max) } else { implicit };
            }
        }
        self
    }

    pub fn acum(&self) -> &Reglaje {
        &self.reglaje[&self.fel]
    }
}
