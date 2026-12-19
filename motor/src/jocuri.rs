//! Jocurile de culori și de lumini: merg pe toate beam-urile folosite, peste culoarea și intensitatea alese.

use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

/// După atâția pași, faza o ia de la capăt fără salt, pentru orice număr de culori și beam-uri.
pub const PASI: f64 = 768.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FelCulori {
    /// Toate beam-urile au aceeași culoare.
    Toate,
    /// Beam-urile vecine au culori diferite.
    Alternativ,
    /// Culorile trec de la un beam la următorul.
    Alearga,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JocCulori {
    pub pornit: bool,
    pub fel: FelCulori,
    /// 2–4 culori din profil, în ordinea în care apar.
    pub culori: Vec<usize>,
    /// Schimbări pe minut.
    pub viteza: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FelLumini {
    PeRand,
    Alternativ,
    Pulsatie,
    Aleatoriu,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JocLumini {
    pub pornit: bool,
    pub fel: FelLumini,
    /// Pași pe minut.
    pub viteza: f64,
    /// Cât scade lumina: 1 = până la stins.
    pub adancime: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Jocuri {
    pub culori: JocCulori,
    pub lumini: JocLumini,
    /// Viteza stroboscopului, 0–1.
    pub strobo: f64,
}

impl Default for Jocuri {
    fn default() -> Self {
        Self {
            culori: JocCulori { pornit: false, fel: FelCulori::Toate, culori: vec![1, 5], viteza: 30.0 },
            lumini: JocLumini { pornit: false, fel: FelLumini::PeRand, viteza: 120.0, adancime: 1.0 },
            strobo: 0.7,
        }
    }
}

impl Jocuri {
    pub fn corecteaza(mut self, cate_culori: usize) -> Self {
        let initiale = Jocuri::default();
        let bun = |v: f64, min: f64, max: f64, implicit: f64| if v.is_finite() { v.clamp(min, max) } else { implicit };
        let c = &mut self.culori;
        c.culori.retain(|&x| x < cate_culori);
        c.culori.truncate(4);
        if c.culori.len() < 2 {
            c.culori = initiale.culori.culori.iter().map(|&x| x.min(cate_culori.saturating_sub(1))).collect();
        }
        c.viteza = bun(c.viteza, 1.0, 180.0, initiale.culori.viteza);
        let l = &mut self.lumini;
        l.viteza = bun(l.viteza, 1.0, 300.0, initiale.lumini.viteza);
        l.adancime = bun(l.adancime, 0.0, 1.0, initiale.lumini.adancime);
        self.strobo = bun(self.strobo, 0.0, 1.0, initiale.strobo);
        self
    }

    pub fn opreste(mut self) -> Self {
        self.culori.pornit = false;
        self.lumini.pornit = false;
        self
    }
}

impl JocCulori {
    /// Culoarea beam-ului `i` la pasul dat.
    pub fn culoare(&self, faza: f64, i: usize) -> usize {
        let decalaj = match self.fel {
            FelCulori::Toate => 0,
            FelCulori::Alternativ => i % 2,
            FelCulori::Alearga => i,
        };
        self.culori[(faza as usize + decalaj) % self.culori.len()]
    }
}

impl JocLumini {
    /// Cât din intensitatea aleasă rămâne la beam-ul `i` din `n`, între 0 și 1.
    pub fn parte(&self, faza: f64, i: usize, n: usize) -> f64 {
        let pas = faza as usize;
        let n = n.max(1);
        let da = |x: bool| if x { 1.0 } else { 0.0 };
        let aprins = match self.fel {
            FelLumini::Pulsatie => 0.5 - 0.5 * (faza * TAU).cos(),
            FelLumini::Alternativ => da((i + pas) % 2 == 0),
            FelLumini::PeRand => da(pas % n.max(2) == i),
            // Mereu rămâne cel puțin unul aprins; un beam singur clipește și el.
            FelLumini::Aleatoriu if n == 1 => da(zar(pas, 0) % 2 == 0),
            FelLumini::Aleatoriu => da(zar(pas, 99) % n == i || zar(pas, i) % 3 == 0),
        };
        1.0 - self.adancime * (1.0 - aprins)
    }
}

/// Un număr care pare la întâmplare, dar e mereu același pentru același pas.
fn zar(pas: usize, i: usize) -> usize {
    let mut x = (pas as u32).wrapping_mul(0x9E37_79B9) ^ (i as u32 + 1).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0xC2B2_AE35);
    (x ^ (x >> 13)) as usize
}
