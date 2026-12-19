//! Mișcările: fiecare e o formă desenată în jurul direcției alese.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// După atâtea ture, faza o ia de la capăt fără salt, la orice mișcare.
pub const PERIOADA: f64 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fel {
    Cerc,
    Opt,
    Val,
    /// Stânga–dreapta.
    Lateral,
    /// Sus–jos.
    Vertical,
    /// Se deschid din mijloc spre margini și se închid la loc.
    Evantai,
    /// Beam-urile vecine se încrucișează.
    Foarfeca,
    /// Lentă, aparent la întâmplare.
    Plimbare,
}

impl Fel {
    pub const TOATE: [Fel; 8] = [
        Fel::Cerc, Fel::Opt, Fel::Val, Fel::Lateral, Fel::Vertical, Fel::Evantai, Fel::Foarfeca, Fel::Plimbare,
    ];

    fn initiale(self) -> Reglaje {
        let (viteza, marime, decalaj) = match self {
            Fel::Cerc => (10.0, 20.0, 0.25),
            Fel::Opt => (8.0, 30.0, 0.25),
            Fel::Val => (12.0, 20.0, 0.15),
            Fel::Lateral => (8.0, 35.0, 0.0),
            Fel::Vertical => (8.0, 20.0, 0.0),
            Fel::Evantai => (8.0, 30.0, 0.0),
            Fel::Foarfeca => (10.0, 30.0, 0.0),
            Fel::Plimbare => (3.0, 35.0, 0.75),
        };
        Reglaje { viteza, marime, decalaj, oglinda: false }
    }

    /// Cât din mărime folosește pe fiecare direcție: [lateral, înălțime].
    pub fn intindere(self) -> [f64; 2] {
        match self {
            Fel::Cerc => [1.0, 1.0],
            Fel::Opt => [1.0, 0.5],
            Fel::Val => [0.35, 1.0],
            Fel::Vertical => [0.0, 1.0],
            Fel::Lateral | Fel::Evantai | Fel::Foarfeca => [1.0, 0.0],
            Fel::Plimbare => [1.0, 0.6],
        }
    }

    /// Câte ture înseamnă un decalaj de 100%. La plimbare, mai multe, ca beam-urile să nu pară că se urmăresc.
    fn ture_decalaj(self) -> f64 {
        if self == Fel::Plimbare { 4.0 } else { 1.0 }
    }

    /// De câte ori mai repede se mută beam-urile, față de un cerc, când se schimbă decalajul.
    pub fn efect_decalaj(self) -> f64 {
        if self == Fel::Opt { 2.0 } else { self.ture_decalaj() }
    }

    /// Unde e beam-ul `i` din `n` la momentul `faza` (în ture); ambele valori între -1 și 1.
    pub fn forma(self, oglinda: bool, faza: f64, decalaj: f64, i: usize, n: usize) -> [f64; 2] {
        // Locul față de mijlocul rândului: negativ = stânga.
        let loc = i as f64 - (n.max(1) - 1) as f64 / 2.0;
        let pereche = loc.abs().floor();
        let s = |ture: f64| (ture * TAU).sin();
        let c = |ture: f64| (ture * TAU).cos();
        match self {
            Fel::Evantai => {
                let margine = if n < 2 { 1.0 } else { loc / ((n - 1) as f64 / 2.0) };
                return [margine * (1.0 - c(faza + decalaj * pereche)) / 2.0, 0.0];
            }
            Fel::Foarfeca => {
                let sens = if i % 2 == 0 { 1.0 } else { -1.0 };
                return [sens * s(faza + decalaj * (i / 2) as f64), 0.0];
            }
            _ => {}
        }
        // În oglindă, perechile merg la fel, numărate din mijloc spre margini.
        let rand = if oglinda { pereche } else { i as f64 };
        let u = faza + decalaj * rand;
        let [x, y] = match self {
            Fel::Cerc => [s(u), c(u)],
            Fel::Opt => [s(u), s(2.0 * u)],
            Fel::Val => [c(u), s(u)],
            Fel::Lateral => [s(u), 0.0],
            Fel::Vertical => [0.0, s(u)],
            _ => {
                // Ritmuri care nu se potrivesc între ele, deci drumul nu pare că se repetă.
                let u = (faza + self.ture_decalaj() * decalaj * rand) / PERIOADA;
                [0.6 * s(19.0 * u) + 0.4 * s(29.0 * u + 0.3), 0.6 * s(23.0 * u + 0.1) + 0.4 * s(13.0 * u + 0.6)]
            }
        };
        [if oglinda && loc < 0.0 { -x } else { x }, y]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reglaje {
    /// Ture pe minut.
    pub viteza: f64,
    /// Cât de departe ajunge față de direcția aleasă, în grade.
    pub marime: f64,
    /// Întârzierea de la un beam la următorul: 0 = toate la fel, 1 = o tură întreagă.
    pub decalaj: f64,
    /// Beam-urile din stânga fac invers față de cele din dreapta.
    pub oglinda: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Miscare {
    pub pornita: bool,
    pub fel: Fel,
    /// Fiecare mișcare își ține minte reglajele. Ce lipsește primește valorile inițiale.
    pub reglaje: BTreeMap<Fel, Reglaje>,
}

impl Default for Miscare {
    fn default() -> Self {
        Self { pornita: false, fel: Fel::Cerc, reglaje: BTreeMap::new() }.corecteaza()
    }
}

impl Miscare {
    pub fn corecteaza(mut self) -> Self {
        for fel in Fel::TOATE {
            let implicit = fel.initiale();
            let r = self.reglaje.entry(fel).or_insert_with(|| implicit.clone());
            for (v, implicit, max) in [
                (&mut r.viteza, implicit.viteza, 60.0),
                (&mut r.marime, implicit.marime, 60.0),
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
