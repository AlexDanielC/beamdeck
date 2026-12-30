//! Instalația de azi: grupurile de aparate (câte unul pe configurație), fiecare cu motorul lui.
//! Combină semnalul grupurilor folosite azi și trimite comenzile comune (blackout, strobo, tap,
//! secvențe) la toate. Deocamdată singurul fel de grup e cel de beam-uri; primul grup de beam-uri
//! primește comenzile beam-urilor (prin `Deref`), ca restul aplicației să nu se schimbe.

use crate::efecte::{Efect, PasEfect};
use crate::motor::Motor;
use crate::profil::{Profil, TipAparat};
use crate::Cadru;
use serde::{Deserialize, Serialize};
use std::ops::{Deref, DerefMut};

pub struct Grup {
    pub folosit: bool,
    pub motor: Motor,
}

/// Ce se salvează despre un grup: configurația și dacă e folosit azi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GrupSalvat {
    pub configuratie: String,
    pub folosit: bool,
}

/// Ce vede interfața despre un grup.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DespreGrup {
    pub id: String,
    pub nume: String,
    pub tip: TipAparat,
    pub pentru: Option<String>,
    pub folosit: bool,
}

pub struct Instalatie {
    grupuri: Vec<Grup>,
    /// Grupul care primește comenzile beam-urilor.
    beamuri: usize,
}

impl Instalatie {
    /// Câte un grup pentru fiecare configurație, cu aparatele pe adresele date. Trebuie să existe un grup de beam-uri.
    pub fn noua(configuratii: Vec<Profil>, adrese: &[usize]) -> Result<Self, String> {
        let mut grupuri = Vec::new();
        for p in configuratii {
            if grupuri.iter().any(|g: &Grup| g.motor.profil().id == p.id) {
                return Err(format!("Configurația {} apare de două ori", p.id));
            }
            grupuri.push(Grup { folosit: true, motor: Motor::nou(p, adrese)? });
        }
        let beamuri = grupuri.iter().position(|g| g.motor.profil().tip == TipAparat::Beam).ok_or("Lipsește configurația de beam-uri")?;
        Ok(Self { grupuri, beamuri })
    }

    pub fn grupuri(&self) -> Vec<DespreGrup> {
        self.grupuri
            .iter()
            .map(|g| {
                let p = g.motor.profil();
                DespreGrup { id: p.id.clone(), nume: p.nume.clone(), tip: p.tip, pentru: p.pentru.clone(), folosit: g.folosit }
            })
            .collect()
    }

    pub fn salvate(&self) -> Vec<GrupSalvat> {
        self.grupuri.iter().map(|g| GrupSalvat { configuratie: g.motor.profil().id.clone(), folosit: g.folosit }).collect()
    }

    /// Bifa „folosit azi”. Un grup nefolosit nu trimite nimic, iar efectele lui pornite se opresc.
    pub fn foloseste(&mut self, configuratie: &str, da: bool) {
        if let Some(g) = self.grupuri.iter_mut().find(|g| g.motor.profil().id == configuratie) {
            g.folosit = da;
            if !da {
                g.motor.opreste_efectele();
                g.motor.opreste_test();
            }
        }
    }

    /// Ce era salvat; configurațiile care nu mai există se ignoră, cele noi rămân folosite.
    pub fn pune_salvate(&mut self, salvate: &[GrupSalvat]) {
        for s in salvate {
            self.foloseste(&s.configuratie, s.folosit);
        }
    }

    pub fn grup_mut(&mut self, configuratie: &str) -> Option<&mut Motor> {
        self.grupuri.iter_mut().find(|g| g.motor.profil().id == configuratie).map(|g| &mut g.motor)
    }

    pub fn beamuri_folosite(&self) -> bool {
        self.grupuri[self.beamuri].folosit
    }

    // ---------- Comenzile comune: ajung la toate grupurile ----------

    pub fn pas(&mut self, dt: f64) {
        for g in &mut self.grupuri {
            g.motor.pas(dt);
        }
    }

    /// Semnalul tuturor grupurilor folosite azi, fiecare doar pe canalele lui.
    pub fn cadru(&self) -> Cadru {
        let mut c = [0u8; 512];
        for g in self.grupuri.iter().filter(|g| g.folosit) {
            let al_lui = g.motor.cadru();
            for r in g.motor.canale_proprii() {
                c[r.clone()].copy_from_slice(&al_lui[r]);
            }
        }
        c
    }

    /// Ultimul canal folosit de vreun grup: atât trebuie trimis simulatorului.
    pub fn canale_folosite(&self) -> usize {
        self.grupuri.iter().map(|g| g.motor.canale_folosite()).max().unwrap_or(0)
    }

    pub fn stinge(&mut self, stins: bool) {
        for g in &mut self.grupuri {
            g.motor.stinge(stins);
        }
    }

    pub fn tine(&mut self, strobo: bool, alb: bool, blitz: bool) {
        for g in &mut self.grupuri {
            g.motor.tine(strobo, alb, blitz);
        }
    }

    pub fn fixeaza(&mut self, efect: Option<Efect>) {
        for g in &mut self.grupuri {
            g.motor.fixeaza(efect);
        }
    }

    pub fn porneste_secventa(&mut self, i: usize) {
        for g in &mut self.grupuri {
            g.motor.porneste_secventa(i);
        }
    }

    pub fn opreste_efectele(&mut self) {
        for g in &mut self.grupuri {
            g.motor.opreste_efectele();
        }
    }

    pub fn pune_tempo(&mut self, batai_pe_minut: f64) {
        for g in &mut self.grupuri {
            g.motor.pune_tempo(batai_pe_minut);
        }
    }

    pub fn pune_secventa(&mut self, i: usize, pasi: Vec<PasEfect>) {
        for g in &mut self.grupuri {
            g.motor.pune_secventa(i, pasi.clone());
        }
    }
}

/// Comenzile beam-urilor (culoare, mișcare, momente, test...) merg la grupul de beam-uri.
impl Deref for Instalatie {
    type Target = Motor;
    fn deref(&self) -> &Motor {
        &self.grupuri[self.beamuri].motor
    }
}

impl DerefMut for Instalatie {
    fn deref_mut(&mut self) -> &mut Motor {
        &mut self.grupuri[self.beamuri].motor
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motor::CADRE_PE_SECUNDA;

    const DT: f64 = 1.0 / CADRE_PE_SECUNDA as f64;
    const ADRESE: [usize; 4] = [1, 17, 33, 49];

    fn profil() -> Profil {
        Profil::din_json(include_str!("../../profiluri/beam-230-7r.json")).unwrap()
    }

    #[test]
    fn cu_un_singur_grup_semnalul_e_exact_al_motorului() {
        let mut i = Instalatie::noua(vec![profil()], &ADRESE).unwrap();
        let mut m = Motor::nou(profil(), &ADRESE).unwrap();
        for _ in 0..80 {
            i.pas(DT);
            m.pas(DT);
            assert_eq!(i.cadru(), m.cadru());
        }
        i.tine(true, false, false);
        m.tine(true, false, false);
        for _ in 0..20 {
            i.pas(DT);
            m.pas(DT);
            assert_eq!(i.cadru(), m.cadru());
        }
    }

    #[test]
    fn grupul_nefolosit_azi_nu_trimite_nimic() {
        let mut i = Instalatie::noua(vec![profil()], &ADRESE).unwrap();
        i.pas(DT);
        assert!(i.cadru().iter().any(|&v| v > 0));
        assert!(i.beamuri_folosite());
        i.fixeaza(Some(Efect::Strobo));
        i.foloseste("beam-230-7r", false);
        i.pas(DT);
        assert!(i.cadru().iter().all(|&v| v == 0));
        assert_eq!(i.stare().fixat, None, "efectele lui se opresc");
        assert_eq!(i.salvate(), vec![GrupSalvat { configuratie: "beam-230-7r".into(), folosit: false }]);
        // Ce era salvat revine; o configurație care nu mai există se ignoră.
        let mut j = Instalatie::noua(vec![profil()], &ADRESE).unwrap();
        j.pune_salvate(&[GrupSalvat { configuratie: "nu-exista".into(), folosit: false }, GrupSalvat { configuratie: "beam-230-7r".into(), folosit: false }]);
        assert!(!j.beamuri_folosite());
        assert_eq!(j.grupuri()[0].nume, "Beam 230 7R");
    }

    #[test]
    fn fara_beamuri_sau_cu_dubluri_nu_porneste() {
        assert!(Instalatie::noua(vec![], &ADRESE).is_err());
        assert!(Instalatie::noua(vec![profil(), profil()], &ADRESE).is_err());
    }
}
