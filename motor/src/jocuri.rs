//! Jocurile de culori și de lumini: merg pe toate beam-urile folosite, peste culoarea și intensitatea alese.

use crate::profil::{intre, mijloc, Profil};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

/// După atâția pași, faza o ia de la capăt fără salt, pentru orice număr de culori și beam-uri.
pub const PASI: f64 = 768.0;
/// Cât stă lumina stinsă, de fiecare parte a schimbării, la trecerea lină (secunde).
const STINS_LA_SCHIMBARE: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FelCulori {
    /// Toate beam-urile au aceeași culoare.
    Toate,
    /// Beam-urile vecine au culori diferite.
    Alternativ,
    /// Culorile trec de la un beam la următorul.
    Alearga,
    /// Roata de culori se rotește continuu; culorile alunecă una în alta.
    Roata,
    /// Ca „Curcubeu” din LumiDMX: roata fiecărui beam se plimbă încet înainte și înapoi prin toate culorile,
    /// decalat de la un beam la altul și în sens opus la vecini, cu jumătățile dintre culori.
    Curcubeu,
}

/// La Curcubeu: câți pași de joc ține o plimbare dus-întors prin roată (la 30 pe minut, cam 32 de secunde).
const TURA_CURCUBEU: f64 = 16.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JocCulori {
    pub pornit: bool,
    pub fel: FelCulori,
    /// 1–4 culori din profil, în ordinea în care apar.
    pub culori: Vec<usize>,
    /// 1–4 poziții cu două culori în același fascicul: `k` = între culoarea `k` și `k + 1` de pe roată.
    pub jumatati: Vec<usize>,
    pub pe_jumatati: bool,
    /// Lumina se stinge lin înainte de schimbare și se aprinde lin după ea.
    pub lin: bool,
    /// Schimbări pe minut.
    pub viteza: f64,
}

impl Default for JocCulori {
    fn default() -> Self {
        Self {
            pornit: false,
            fel: FelCulori::Toate,
            culori: vec![1, 5],
            jumatati: vec![1, 4],
            pe_jumatati: false,
            lin: false,
            viteza: 30.0,
        }
    }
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
#[serde(default)]
pub struct JocLumini {
    pub pornit: bool,
    pub fel: FelLumini,
    /// Pași pe minut.
    pub viteza: f64,
    /// Cât scade lumina: 1 = până la stins.
    pub adancime: f64,
}

impl Default for JocLumini {
    fn default() -> Self {
        Self { pornit: false, fel: FelLumini::PeRand, viteza: 120.0, adancime: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Jocuri {
    pub culori: JocCulori,
    pub lumini: JocLumini,
    /// Viteza stroboscopului, 0–1.
    pub strobo: f64,
    /// Viteza blitzului, 0–1.
    pub blitz: f64,
}

impl Default for Jocuri {
    fn default() -> Self {
        Self { culori: JocCulori::default(), lumini: JocLumini::default(), strobo: 0.7, blitz: 0.6 }
    }
}

fn bun(v: f64, min: f64, max: f64, implicit: f64) -> f64 {
    if v.is_finite() { v.clamp(min, max) } else { implicit }
}

impl Jocuri {
    pub fn corecteaza(mut self, cate_culori: usize) -> Self {
        let initiale = Jocuri::default();
        let c = &mut self.culori;
        let curata = |lista: &mut Vec<usize>, cate: usize, implicit: &[usize]| {
            lista.retain(|&x| x < cate);
            lista.truncate(4);
            if lista.is_empty() {
                *lista = implicit.iter().map(|&x| x.min(cate.saturating_sub(1))).collect();
            }
        };
        curata(&mut c.culori, cate_culori, &initiale.culori.culori);
        curata(&mut c.jumatati, cate_culori.saturating_sub(1).max(1), &initiale.culori.jumatati);
        c.viteza = bun(c.viteza, 1.0, 180.0, initiale.culori.viteza);
        let l = &mut self.lumini;
        l.viteza = bun(l.viteza, 1.0, 300.0, initiale.lumini.viteza);
        l.adancime = bun(l.adancime, 0.0, 1.0, initiale.lumini.adancime);
        self.strobo = bun(self.strobo, 0.0, 1.0, initiale.strobo);
        self.blitz = bun(self.blitz, 0.0, 1.0, initiale.blitz);
        self
    }

    pub fn opreste(mut self) -> Self {
        self.culori.pornit = false;
        self.lumini.pornit = false;
        self
    }
}

impl JocCulori {
    fn lista(&self) -> &[usize] {
        if self.pe_jumatati { &self.jumatati } else { &self.culori }
    }

    /// Valoarea canalului de culoare pentru beam-ul `i` la pasul dat.
    pub fn valoare(&self, p: &Profil, faza: f64, i: usize) -> u8 {
        if self.fel == FelCulori::Roata {
            return intre(p.roata, self.viteza.max(1.0).ln() / 180f64.ln());
        }
        if self.fel == FelCulori::Curcubeu {
            let (jos, sus) = (p.culori[1.min(p.culori.len() - 1)].interval[0] as f64, p.culori[p.culori.len() - 1].interval[1] as f64);
            let t = (faza / TURA_CURCUBEU + i as f64 * 0.3).fract();
            let dus = if t < 0.5 { 2.0 * t } else { 2.0 - 2.0 * t };
            let x = if i % 2 == 1 { 1.0 - dus } else { dus };
            return (jos + (sus - jos) * x).round() as u8;
        }
        let decalaj = match self.fel {
            FelCulori::Alternativ => i % 2,
            FelCulori::Alearga => i,
            _ => 0,
        };
        let lista = self.lista();
        let k = lista[(faza as usize + decalaj) % lista.len()];
        if self.pe_jumatati {
            jumatate(p, k)
        } else {
            mijloc(p.culori[k.min(p.culori.len() - 1)].interval)
        }
    }

    /// Cât din lumină rămâne acum: la trecerea lină, se stinge în jurul fiecărei schimbări.
    pub fn lumina(&self, faza: f64) -> f64 {
        if !self.lin || matches!(self.fel, FelCulori::Roata | FelCulori::Curcubeu) || self.lista().len() < 2 {
            return 1.0;
        }
        let f = faza.fract();
        let pana_la_schimbare = f.min(1.0 - f);
        let x = (pana_la_schimbare / self.fereastra()).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }
}

impl JocCulori {
    /// La trecerea lină: cât din pas, de fiecare parte a schimbării, ține trecerea.
    pub fn fereastra(&self) -> f64 {
        (STINS_LA_SCHIMBARE * self.viteza / 60.0).min(0.4)
    }
}

/// Roata oprită între două culori vecine: fasciculul are câte o jumătate din fiecare.
pub fn jumatate(p: &Profil, k: usize) -> u8 {
    let k = k.min(p.culori.len().saturating_sub(2));
    let (a, b) = (p.culori[k].interval[1] as u16, p.culori[(k + 1).min(p.culori.len() - 1)].interval[0] as u16);
    ((a + b + 1) / 2) as u8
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curcubeul_plimba_roata_lin_si_decalat() {
        let p = Profil::din_json(include_str!("../../profiluri/beam-230-7r.json")).unwrap();
        let j = JocCulori { pornit: true, fel: FelCulori::Curcubeu, ..Default::default() };
        let mut vazute = std::collections::BTreeSet::new();
        let mut inainte = j.valoare(&p, 0.0, 0);
        for k in 1..=1600 {
            let v = j.valoare(&p, k as f64 * 0.01, 0);
            assert!((v as i16 - inainte as i16).abs() <= 2, "trece lin prin roată");
            assert!((10..=144).contains(&v), "doar culori, fără rotirea roții");
            vazute.insert(v / 10);
            inainte = v;
        }
        assert!(vazute.len() >= 13, "trece prin toate culorile");
        assert_ne!(j.valoare(&p, 3.0, 0), j.valoare(&p, 3.0, 1), "beam-urile vecine sunt decalate");
        assert_eq!(j.lumina(3.5), 1.0);
    }
}
