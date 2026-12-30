//! Wash-urile: proiectoare fixe cu amestec de culori (roșu, verde, albastru), strobo și blinder.
//! Nu se mișcă și nu au efecte proprii: la fiecare cadru primesc „ritmul” beam-urilor (blackout, strobo,
//! blitz, bătăile) și, dacă așa sunt lăsate, culoarea beam-ului de lângă ele, ca să meargă împreună.

use crate::efecte::Efect;
use crate::profil::{intre, mijloc, Interval, TipAparat};
use crate::Cadru;
use serde::{Deserialize, Serialize};

/// Câte wash-uri de același fel pot fi folosite deodată.
pub const WASH_MAX: usize = 4;
/// Cât stă aprins blinderul după ultima confirmare a ferestrei (ca la strobo).
const TINUT: f64 = 1.5;
/// Cât clipește un wash la „Găsește-l”.
const GASESTE: f64 = 3.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HartaWash {
    pub dimmer: usize,
    pub shutter: usize,
    /// Cât ține o clipire de strobo.
    pub durata: usize,
    pub rosu: usize,
    pub verde: usize,
    pub albastru: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShutterWash {
    pub deschis: Interval,
    pub inchis: Interval,
    /// De la rar la cel mai rapid.
    pub strobo: Interval,
}

/// Configurația unui wash, din tabelul lui DMX.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProfilWash {
    pub id: String,
    pub nume: String,
    #[serde(default = "tip_wash")]
    pub tip: TipAparat,
    #[serde(default)]
    pub pentru: Option<String>,
    #[serde(default)]
    pub semnatura: Option<String>,
    pub confirmat: bool,
    /// Modul DMX care trebuie ales pe aparat.
    #[serde(rename = "mod", default)]
    pub mod_: Option<String>,
    pub canale: usize,
    pub harta: HartaWash,
    pub shutter: ShutterWash,
    /// Valoarea canalului de durată cât merge stroboscopul (clipiri scurte).
    pub durata_flash: u8,
}

fn tip_wash() -> TipAparat {
    TipAparat::Wash
}

impl ProfilWash {
    pub fn din_json(text: &str) -> Result<Self, String> {
        let p: ProfilWash = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let h = &p.harta;
        let canale = [h.dimmer, h.shutter, h.durata, h.rosu, h.verde, h.albastru];
        for (i, c) in canale.iter().enumerate() {
            if *c == 0 || *c > p.canale {
                return Err(format!("{}: canalul {c} nu există", p.nume));
            }
            if canale[..i].contains(c) {
                return Err(format!("{}: canalul {c} e folosit de două ori", p.nume));
            }
        }
        Ok(p)
    }
}

/// Ce se reglează la wash-uri și se păstrează.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StareWash {
    pub adrese: Vec<usize>,
    /// Câte sunt folosite azi, de la primul.
    pub active: usize,
    /// Culoarea aleasă (roșu, verde, albastru); nimic = urmează beam-ul de lângă el.
    pub culoare: Option<[u8; 3]>,
    /// 0–1
    pub intensitate: f64,
}

impl Default for StareWash {
    fn default() -> Self {
        Self { adrese: Vec::new(), active: 1, culoare: None, intensitate: 1.0 }
    }
}

/// Ce trebuie să știe wash-urile de la beam-uri la fiecare cadru.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ritm {
    pub efect: Option<Efect>,
    /// Blackout sau beam-urile încă în drum spre loc după blackout.
    pub intunecat: bool,
    /// Viteza de strobo aleasă (0–1); sub jumătate, strobo lent făcut de aplicație.
    pub strobo: f64,
    /// La strobo lent: obturatorul e acum deschis.
    pub strobo_deschis: Option<bool>,
    /// La blitz: a câta pereche (cu fracție).
    pub pas_blitz: f64,
    /// Bătăile tap-ului, numărate.
    pub batai: f64,
}

impl Ritm {
    /// La Pulsație: cât din intensitate rămâne acum.
    pub fn puls(&self) -> f64 {
        crate::efecte::puls(self.batai)
    }
}

pub struct MotorWash {
    profil: ProfilWash,
    stare: StareWash,
    blinder: f64,
    gasit: Option<(usize, f64)>,
}

impl MotorWash {
    pub fn nou(profil: ProfilWash, adresa_start: usize) -> Self {
        let adrese = (0..WASH_MAX).map(|i| (adresa_start + i * profil.canale).min(513 - profil.canale)).collect();
        Self { stare: StareWash { adrese, ..StareWash::default() }, profil, blinder: 0.0, gasit: None }
    }

    pub fn profil(&self) -> &ProfilWash {
        &self.profil
    }

    pub fn stare(&self) -> &StareWash {
        &self.stare
    }

    /// Ce s-a salvat sau a venit din interfață, adus în limite.
    pub fn pune(&mut self, s: StareWash) {
        let max = 513 - self.profil.canale;
        for (a, &x) in self.stare.adrese.iter_mut().zip(&s.adrese) {
            *a = x.clamp(1, max);
        }
        self.stare.active = s.active.clamp(1, WASH_MAX);
        self.stare.culoare = s.culoare;
        self.stare.intensitate = if s.intensitate.is_finite() { s.intensitate.clamp(0.0, 1.0) } else { 1.0 };
    }

    pub fn active(&self) -> usize {
        self.stare.active
    }

    /// Canalele fiecărui wash folosit azi, ca [început, sfârșit) din cadru.
    pub fn canale_aparate(&self) -> Vec<std::ops::Range<usize>> {
        self.stare.adrese[..self.stare.active].iter().map(|&a| (a - 1)..(a - 1 + self.profil.canale)).collect()
    }

    /// Blinderul merge doar cât e ținut; fereastra confirmă din când în când.
    pub fn tine_blinder(&mut self, da: bool) {
        self.blinder = if da { TINUT } else { 0.0 };
    }

    pub fn gaseste(&mut self, care: usize) {
        self.gasit = (care < self.stare.active).then_some((care, GASESTE));
    }

    /// Se sting câteva secunde: când „Găsește-l” caută alt aparat.
    pub fn intuneca(&mut self, secunde: f64) {
        self.gasit = Some((usize::MAX, secunde));
    }

    pub fn pas(&mut self, dt: f64) {
        self.blinder = (self.blinder - dt).max(0.0);
        self.gasit = self.gasit.map(|(i, t)| (i, t - dt)).filter(|g| g.1 > 0.0);
    }

    /// Semnalul wash-urilor. `culori`: culoarea beam-ului de lângă fiecare wash.
    pub fn cadru(&self, ritm: &Ritm, culori: &[[u8; 3]]) -> Cadru {
        let mut c = [0u8; 512];
        let p = &self.profil;
        let h = &p.harta;
        const ALB: [u8; 3] = [255; 3];
        for i in 0..self.stare.active {
            let baza = self.stare.adrese[i] - 1;
            let mut pune = |canal: usize, v: u8| c[baza + canal - 1] = v;
            let a_lui = self.stare.culoare.unwrap_or(culori.get(i).copied().unwrap_or(ALB));
            // (culoare, intensitate 0–1, obturator, durata)
            let (rgb, lumina, shutter, durata) = if let Some((g, t)) = self.gasit {
                let aprins = g == i && (t * 4.0) as usize % 2 == 1;
                (ALB, if aprins { 1.0 } else { 0.0 }, mijloc(p.shutter.deschis), 0)
            } else if ritm.intunecat {
                (a_lui, 0.0, p.shutter.inchis[0], 0)
            } else if self.blinder > 0.0 {
                (ALB, 1.0, mijloc(p.shutter.deschis), 0)
            } else {
                match ritm.efect {
                    Some(e @ (Efect::Strobo | Efect::Alb)) => {
                        let rgb = if e == Efect::Alb { ALB } else { a_lui };
                        match ritm.strobo_deschis {
                            Some(deschis) => (rgb, if deschis { 1.0 } else { 0.0 }, mijloc(p.shutter.deschis), 0),
                            None => (rgb, 1.0, intre(p.shutter.strobo, (ritm.strobo - 0.5) * 2.0), p.durata_flash),
                        }
                    }
                    // O clipire scurtă la fiecare pereche de beam-uri.
                    Some(Efect::Blitz) => (a_lui, if ritm.pas_blitz.fract() < 0.35 { 1.0 } else { 0.0 }, mijloc(p.shutter.deschis), 0),
                    // O clipire pe fiecare bătaie.
                    Some(Efect::BlitzTempo) => (a_lui, if ritm.batai.fract() < 0.25 { 1.0 - 2.0 * ritm.batai.fract() } else { 0.0 }, mijloc(p.shutter.deschis), 0),
                    Some(Efect::Pulsatie) => (a_lui, self.stare.intensitate * ritm.puls(), mijloc(p.shutter.deschis), 0),
                    None => (a_lui, self.stare.intensitate, mijloc(p.shutter.deschis), 0),
                }
            };
            pune(h.rosu, rgb[0]);
            pune(h.verde, rgb[1]);
            pune(h.albastru, rgb[2]);
            pune(h.dimmer, (lumina.clamp(0.0, 1.0) * 255.0).round() as u8);
            pune(h.shutter, shutter);
            pune(h.durata, durata);
        }
        c
    }
}

/// „#ff8800” → [255, 136, 0]; ce nu se înțelege devine alb.
pub fn din_hex(hex: &str) -> [u8; 3] {
    let h = hex.trim_start_matches('#');
    let canal = |k: usize| h.get(k..k + 2).and_then(|x| u8::from_str_radix(x, 16).ok());
    match (canal(0), canal(2), canal(4)) {
        (Some(r), Some(g), Some(b)) if h.len() == 6 => [r, g, b],
        _ => [255; 3],
    }
}
