use crate::profil::{mijloc, Profil};
use crate::Cadru;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

pub const CADRE_PE_SECUNDA: u32 = 40;

/// Cât de repede se deplasează capul spre o poziție nouă (grade pe secundă).
const VITEZA_PAN: f64 = 200.0;
const VITEZA_TILT: f64 = 140.0;
/// În cât timp (secunde, aproximativ) intră sau iese o mișcare.
const INTRARE: f64 = 0.6;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StareAparat {
    /// Adresa DMX de start, de la 1.
    pub adresa: usize,
    /// Indexul din lista de culori a profilului.
    pub culoare: usize,
    /// 0–1
    pub intensitate: f64,
    /// Grade, din capătul cursei.
    pub pan: f64,
    pub tilt: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Miscare {
    pub pornita: bool,
    /// Ture pe minut.
    pub viteza: f64,
    /// Raza cercului, în grade.
    pub marime: f64,
    /// Întârzierea de la un beam la următorul: 0 = toate la fel, 1 = o tură întreagă.
    pub decalaj: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stare {
    pub aparate: Vec<StareAparat>,
    pub miscare: Miscare,
    pub stins: bool,
}

/// O modificare cerută din interfață; ce lipsește rămâne neschimbat.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Schimbare {
    pub culoare: Option<usize>,
    pub intensitate: Option<f64>,
    pub pan: Option<f64>,
    pub tilt: Option<f64>,
}

pub struct Motor {
    profil: Profil,
    stare: Stare,
    /// Unde a ajuns fiecare cap, fără mișcarea adăugată.
    pozitii: Vec<(f64, f64)>,
    /// Faza mișcării, în ture. Se adună, deci schimbarea vitezei nu produce salturi.
    faza: f64,
    /// Valorile curente, care alunecă spre cele cerute.
    marime: f64,
    decalaj: f64,
    /// Aparatul testat și valorile brute ale canalelor lui.
    test: Option<(usize, Vec<u8>)>,
    /// Pentru fiecare aparat: valoarea trimisă lămpii și câte secunde mai rămân.
    lampi: Vec<(u8, f64)>,
}

fn limita(v: f64, min: f64, max: f64) -> f64 {
    if v.is_finite() { v.clamp(min, max) } else { min }
}

fn apropie(acum: f64, tinta: f64, pas: f64) -> f64 {
    acum + (tinta - acum).clamp(-pas, pas)
}

impl Motor {
    pub fn nou(profil: Profil, adrese: &[usize]) -> Result<Self, String> {
        for (i, &a) in adrese.iter().enumerate() {
            if a == 0 || a + profil.canale - 1 > 512 {
                return Err(format!("Adresa {a} nu încape în cele 512 canale"));
            }
            if adrese[..i].iter().any(|&b| a.abs_diff(b) < profil.canale) {
                return Err(format!("Adresa {a} se suprapune cu alt aparat"));
            }
        }
        // Poziția de pornire: capul spre sală, ușor în jos.
        let (pan, tilt) = (profil.pan_grade / 3.0, profil.tilt_grade / 2.0 + 45.0);
        let aparate: Vec<_> = adrese
            .iter()
            .map(|&adresa| StareAparat { adresa, culoare: 0, intensitate: 1.0, pan, tilt })
            .collect();
        Ok(Self {
            pozitii: vec![(pan, tilt); aparate.len()],
            lampi: vec![(0, 0.0); aparate.len()],
            test: None,
            stare: Stare {
                aparate,
                miscare: Miscare { pornita: false, viteza: 10.0, marime: 20.0, decalaj: 0.25 },
                stins: false,
            },
            profil,
            faza: 0.0,
            marime: 0.0,
            decalaj: 0.25,
        })
    }

    pub fn profil(&self) -> &Profil {
        &self.profil
    }

    pub fn stare(&self) -> &Stare {
        &self.stare
    }

    /// Ultimul canal folosit: atât trebuie trimis simulatorului.
    pub fn canale_folosite(&self) -> usize {
        self.stare.aparate.iter().map(|a| a.adresa + self.profil.canale - 1).max().unwrap_or(0)
    }

    pub fn aplica(&mut self, care: &[usize], s: &Schimbare) {
        let p = &self.profil;
        for &i in care {
            let Some(a) = self.stare.aparate.get_mut(i) else { continue };
            if let Some(c) = s.culoare.filter(|&c| c < p.culori.len()) {
                a.culoare = c;
            }
            if let Some(v) = s.intensitate {
                a.intensitate = limita(v, 0.0, 1.0);
            }
            if let Some(v) = s.pan {
                a.pan = limita(v, 0.0, p.pan_grade);
            }
            if let Some(v) = s.tilt {
                a.tilt = limita(v, 0.0, p.tilt_grade);
            }
        }
    }

    pub fn misca(&mut self, m: Miscare) {
        self.stare.miscare = Miscare {
            pornita: m.pornita,
            viteza: limita(m.viteza, 0.0, 60.0),
            marime: limita(m.marime, 0.0, 60.0),
            decalaj: limita(m.decalaj, 0.0, 1.0),
        };
    }

    pub fn stinge(&mut self, stins: bool) {
        self.stare.stins = stins;
    }

    /// Pornește testul unui aparat, de la valorile pe care le are acum.
    /// Întoarce valorile tuturor canalelor lui.
    pub fn porneste_test(&mut self, care: usize) -> Option<Vec<u8>> {
        self.test = None;
        let baza = self.stare.aparate.get(care)?.adresa - 1;
        let valori = self.cadru()[baza..baza + self.profil.canale].to_vec();
        self.test = Some((care, valori.clone()));
        Some(valori)
    }

    /// Schimbă un canal al aparatului testat. Lampa și resetul nu se pot atinge de aici.
    pub fn canal_test(&mut self, canal: usize, valoare: u8) {
        if !self.profil.functii.iter().any(|f| f.canal == canal) {
            return;
        }
        if let Some((_, v)) = &mut self.test {
            v[canal - 1] = valoare;
        }
    }

    pub fn opreste_test(&mut self) {
        self.test = None;
    }

    pub fn lampa(&mut self, care: &[usize], aprinde: bool) {
        let l = &self.profil.lampa;
        for &i in care {
            if let Some(x) = self.lampi.get_mut(i) {
                *x = (if aprinde { l.aprinde } else { l.stinge }, l.secunde);
            }
        }
    }

    /// Avansează timpul cu `dt` secunde.
    pub fn pas(&mut self, dt: f64) {
        let m = &self.stare.miscare;
        self.faza = (self.faza + m.viteza / 60.0 * dt).fract();
        let k = 1.0 - (-dt / INTRARE).exp();
        let tinta = if m.pornita { m.marime } else { 0.0 };
        self.marime += (tinta - self.marime) * k;
        self.decalaj += (m.decalaj - self.decalaj) * k;
        for l in &mut self.lampi {
            l.1 = (l.1 - dt).max(0.0);
        }
        for (poz, a) in self.pozitii.iter_mut().zip(&self.stare.aparate) {
            poz.0 = apropie(poz.0, a.pan, VITEZA_PAN * dt);
            poz.1 = apropie(poz.1, a.tilt, VITEZA_TILT * dt);
        }
    }

    /// Poziția finală a unui aparat, în grade.
    pub fn pozitie(&self, i: usize) -> (f64, f64) {
        let (pan, tilt) = self.pozitii[i];
        let unghi = (self.faza + self.decalaj * i as f64) * TAU;
        (
            limita(pan + self.marime * unghi.sin(), 0.0, self.profil.pan_grade),
            limita(tilt + self.marime * unghi.cos(), 0.0, self.profil.tilt_grade),
        )
    }

    /// Semnalul DMX pentru momentul curent.
    pub fn cadru(&self) -> Cadru {
        let mut c = [0u8; 512];
        let p = &self.profil;
        let h = &p.harta;
        for (i, a) in self.stare.aparate.iter().enumerate() {
            let baza = a.adresa - 1;
            let test = self.test.as_ref().filter(|t| t.0 == i);
            if let Some((_, valori)) = test {
                c[baza..baza + p.canale].copy_from_slice(valori);
            }
            let mut pune = |canal: usize, v: u8| c[baza + canal - 1] = v;
            if self.lampi[i].1 > 0.0 {
                pune(p.lampa.canal, self.lampi[i].0);
            }
            if test.is_some() {
                // „Stinge tot” are prioritate și în timpul testului.
                if self.stare.stins {
                    pune(h.dimmer, 0);
                    pune(h.shutter, p.shutter.inchis[0]);
                }
                continue;
            }
            let (pan, tilt) = self.pozitie(i);
            // Poziția se împarte abia la final în canalul principal și cel fin,
            // ca ambele să facă parte din același număr pe 16 biți.
            let [pan_h, pan_l] = pe_16_biti(pan / p.pan_grade);
            let [tilt_h, tilt_l] = pe_16_biti(tilt / p.tilt_grade);
            pune(h.pan, pan_h);
            pune(h.pan_fin, pan_l);
            pune(h.tilt, tilt_h);
            pune(h.tilt_fin, tilt_l);
            pune(h.culoare, mijloc(p.culori[a.culoare].interval));
            let aprins = !self.stare.stins && a.intensitate > 0.0;
            pune(h.dimmer, if aprins { (a.intensitate * 255.0).round() as u8 } else { 0 });
            // Când e stins, închidem și obturatorul: întuneric real, nu intensitate minimă.
            pune(h.shutter, if aprins { mijloc(p.shutter.deschis) } else { p.shutter.inchis[0] });
        }
        c
    }
}

fn pe_16_biti(fractie: f64) -> [u8; 2] {
    ((fractie.clamp(0.0, 1.0) * 65535.0).round() as u16).to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / CADRE_PE_SECUNDA as f64;

    fn motor() -> Motor {
        let p = Profil::din_json(include_str!("../../profiluri/beam-230-7r.json")).unwrap();
        Motor::nou(p, &[1, 17, 33, 49]).unwrap()
    }

    fn grade(c: &Cadru, h: usize, l: usize, total: f64) -> f64 {
        u16::from_be_bytes([c[h - 1], c[l - 1]]) as f64 / 65535.0 * total
    }

    #[test]
    fn miscarea_lenta_e_lina() {
        let mut m = motor();
        m.misca(Miscare { pornita: true, viteza: 2.0, marime: 20.0, decalaj: 0.25 });
        for _ in 0..400 {
            m.pas(DT);
        }
        // Viteza maximă pe cerc: 2π · 20° · 2/60 ≈ 4,2°/s, deci ~0,105° pe cadru.
        let mut inainte = m.cadru();
        for _ in 0..2400 {
            m.pas(DT);
            let acum = m.cadru();
            for (h, l, total) in [(10, 11, 540.0), (12, 13, 270.0)] {
                let d = (grade(&acum, h, l, total) - grade(&inainte, h, l, total)).abs();
                assert!(d < 0.12, "salt de {d}°");
            }
            inainte = acum;
        }
    }

    #[test]
    fn schimbarile_nu_produc_salturi() {
        let mut m = motor();
        m.misca(Miscare { pornita: true, viteza: 5.0, marime: 20.0, decalaj: 0.25 });
        for _ in 0..400 {
            m.pas(DT);
        }
        let inainte = m.pozitie(3);
        m.misca(Miscare { pornita: true, viteza: 40.0, marime: 50.0, decalaj: 0.0 });
        m.pas(DT);
        let acum = m.pozitie(3);
        assert!((acum.0 - inainte.0).abs() < 8.0 && (acum.1 - inainte.1).abs() < 8.0);
        m.misca(Miscare { pornita: false, viteza: 40.0, marime: 50.0, decalaj: 0.0 });
        for _ in 0..800 {
            m.pas(DT);
        }
        assert!((m.pozitie(3).0 - 180.0).abs() < 0.01, "se întoarce în poziția aleasă");
    }

    #[test]
    fn stins_inseamna_stins() {
        let mut m = motor();
        m.stinge(true);
        let c = m.cadru();
        for baza in [0, 16, 32, 48] {
            assert_eq!((c[baza + 1], c[baza + 2]), (0, 0));
        }
        m.stinge(false);
        assert_eq!((m.cadru()[1], m.cadru()[2]), (253, 255));
    }

    #[test]
    fn schimba_doar_ce_e_selectat() {
        let mut m = motor();
        m.aplica(&[1, 99], &Schimbare { culoare: Some(1), intensitate: Some(0.5), ..Default::default() });
        let c = m.cadru();
        assert_eq!((c[16], c[18]), (12, 128));
        assert_eq!((c[0], c[2]), (2, 255));
        assert!(c[64..].iter().all(|&v| v == 0), "nimic în afara beam-urilor");
    }

    #[test]
    fn testul_schimba_doar_aparatul_lui() {
        let mut m = motor();
        let valori = m.porneste_test(1).unwrap();
        assert_eq!((valori.len(), valori[2]), (16, 255));
        m.canal_test(4, 37);
        m.canal_test(16, 200); // lampa
        m.canal_test(15, 200); // resetul
        m.canal_test(99, 1);
        let c = m.cadru();
        assert_eq!((c[19], c[30], c[31], c[3]), (37, 0, 0, 0));
        m.stinge(true);
        assert_eq!((m.cadru()[17], m.cadru()[18], m.cadru()[19]), (0, 0, 37));
        m.stinge(false);
        m.opreste_test();
        assert_eq!(m.cadru()[19], 0);
        assert!(m.porneste_test(9).is_none());
    }

    #[test]
    fn lampa_primeste_comanda_doar_cateva_secunde() {
        let mut m = motor();
        assert_eq!(m.cadru()[15], 0);
        m.lampa(&[0], true);
        assert_eq!((m.cadru()[15], m.cadru()[31]), (200, 0));
        for _ in 0..(6.5 / DT) as usize {
            m.pas(DT);
        }
        assert_eq!(m.cadru()[15], 0);
    }

    #[test]
    fn valorile_imposibile_sunt_oprite() {
        let mut m = motor();
        m.aplica(&[0], &Schimbare { culoare: Some(99), intensitate: Some(f64::NAN), pan: Some(9e9), tilt: Some(-5.0) });
        let a = &m.stare().aparate[0];
        assert_eq!((a.culoare, a.intensitate, a.pan, a.tilt), (0, 0.0, 540.0, 0.0));
    }

    #[test]
    fn adresele_gresite_sunt_respinse() {
        let p = motor().profil;
        assert!(Motor::nou(p.clone(), &[1, 10]).is_err());
        assert!(Motor::nou(p.clone(), &[0]).is_err());
        assert!(Motor::nou(p.clone(), &[498]).is_err());
        assert!(Motor::nou(p, &[497]).is_ok());
    }
}
