//! Instalația de azi: grupurile de aparate (câte unul pe configurație), fiecare cu motorul lui,
//! și așezarea lor pe schelă. Combină semnalul grupurilor folosite azi; comenzile comune (blackout,
//! strobo, tap, secvențe) le țin beam-urile, iar wash-urile le urmează prin „ritm”.
//! Primul grup de beam-uri primește comenzile beam-urilor (prin `Deref`), ca restul aplicației să nu se schimbe.

use crate::efecte::{Efect, PasEfect};
use crate::eveniment::Eveniment;
use crate::motor::Motor;
use crate::profil::{Profil, TipAparat};
use crate::wash::{MotorWash, ProfilWash, StareWash};
use crate::Cadru;
use serde::{Deserialize, Serialize};
use std::ops::{Deref, DerefMut, Range};

/// Unde pornesc adresele wash-urilor: după cele 8 beam-uri posibile, ca să nu se suprapună niciodată.
pub const ADRESA_WASH: usize = 129;

/// O configurație citită din fișier, după felul aparatului.
pub enum Configuratie {
    Beam(Profil),
    Wash(ProfilWash),
}

impl Configuratie {
    pub fn din_json(text: &str) -> Result<Self, String> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        match v.get("tip").and_then(|t| t.as_str()).unwrap_or("beam") {
            "beam" => Ok(Self::Beam(Profil::din_json(text)?)),
            "wash" => Ok(Self::Wash(ProfilWash::din_json(text)?)),
            t => Err(format!("Fel de aparat necunoscut: {t}")),
        }
    }

    fn id(&self) -> &str {
        match self {
            Self::Beam(p) => &p.id,
            Self::Wash(p) => &p.id,
        }
    }
}

enum MotorGrup {
    Beam(Motor),
    Wash(MotorWash),
}

struct Grup {
    folosit: bool,
    motor: MotorGrup,
}

impl Grup {
    fn id(&self) -> &str {
        match &self.motor {
            MotorGrup::Beam(m) => &m.profil().id,
            MotorGrup::Wash(m) => &m.profil().id,
        }
    }

    /// Câte aparate din grup sunt folosite azi.
    fn active(&self) -> usize {
        if !self.folosit {
            return 0;
        }
        match &self.motor {
            MotorGrup::Beam(m) => m.stare().eveniment.active,
            MotorGrup::Wash(m) => m.active(),
        }
    }

    fn canale_aparate(&self) -> Vec<Range<usize>> {
        match &self.motor {
            MotorGrup::Beam(m) => m.canale_aparate(),
            MotorGrup::Wash(m) => m.canale_aparate(),
        }
    }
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
    /// Câte canale DMX are fiecare aparat.
    pub canale: usize,
    /// Modul DMX care trebuie ales pe aparat, dacă are mai multe.
    pub mod_dmx: Option<String>,
}

/// Un aparat pe schelă: din ce grup e și al câtelea din grup.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocAparat {
    pub grup: String,
    pub i: usize,
}

/// Ce vede interfața despre instalație, în afară de beam-uri.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StareInstalatie {
    pub grupuri: Vec<DespreGrup>,
    /// Aparatele folosite azi, de la stânga la dreapta, privite din sală.
    pub asezare: Vec<LocAparat>,
    pub wash: Option<StareWash>,
}

pub struct Instalatie {
    grupuri: Vec<Grup>,
    /// Grupul care primește comenzile beam-urilor.
    beamuri: usize,
    asezare: Vec<LocAparat>,
}

impl Instalatie {
    /// Câte un grup pentru fiecare configurație. Trebuie să existe un grup de beam-uri; wash-urile pornesc de la `ADRESA_WASH`.
    pub fn noua(configuratii: Vec<Configuratie>, adrese_beam: &[usize]) -> Result<Self, String> {
        let mut grupuri = Vec::new();
        for c in configuratii {
            if grupuri.iter().any(|g: &Grup| g.id() == c.id()) {
                return Err(format!("Configurația {} apare de două ori", c.id()));
            }
            let motor = match c {
                Configuratie::Beam(p) => MotorGrup::Beam(Motor::nou(p, adrese_beam)?),
                Configuratie::Wash(p) => MotorGrup::Wash(MotorWash::nou(p, ADRESA_WASH)),
            };
            grupuri.push(Grup { folosit: true, motor });
        }
        let beamuri = grupuri.iter().position(|g| matches!(g.motor, MotorGrup::Beam(_))).ok_or("Lipsește configurația de beam-uri")?;
        let mut i = Self { grupuri, beamuri, asezare: Vec::new() };
        i.aseaza();
        Ok(i)
    }

    fn beam(&self) -> &Motor {
        match &self.grupuri[self.beamuri].motor {
            MotorGrup::Beam(m) => m,
            MotorGrup::Wash(_) => unreachable!("grupul de beam-uri"),
        }
    }

    fn beam_mut(&mut self) -> &mut Motor {
        match &mut self.grupuri[self.beamuri].motor {
            MotorGrup::Beam(m) => m,
            MotorGrup::Wash(_) => unreachable!("grupul de beam-uri"),
        }
    }

    fn wash(&self) -> Option<&MotorWash> {
        self.grupuri.iter().find_map(|g| match &g.motor {
            MotorGrup::Wash(m) => Some(m),
            _ => None,
        })
    }

    fn wash_mut(&mut self) -> Option<&mut MotorWash> {
        self.grupuri.iter_mut().find_map(|g| match &mut g.motor {
            MotorGrup::Wash(m) => Some(m),
            _ => None,
        })
    }

    fn index(&self, id: &str) -> Option<usize> {
        self.grupuri.iter().position(|g| g.id() == id)
    }

    pub fn grupuri(&self) -> Vec<DespreGrup> {
        self.grupuri
            .iter()
            .map(|g| match &g.motor {
                MotorGrup::Beam(m) => {
                    let p = m.profil();
                    DespreGrup { id: p.id.clone(), nume: p.nume.clone(), tip: p.tip, pentru: p.pentru.clone(), folosit: g.folosit, canale: p.canale, mod_dmx: None }
                }
                MotorGrup::Wash(m) => {
                    let p = m.profil();
                    DespreGrup { id: p.id.clone(), nume: p.nume.clone(), tip: p.tip, pentru: p.pentru.clone(), folosit: g.folosit, canale: p.canale, mod_dmx: p.mod_.clone() }
                }
            })
            .collect()
    }

    pub fn stare_instalatie(&self) -> StareInstalatie {
        StareInstalatie { grupuri: self.grupuri(), asezare: self.asezare.clone(), wash: self.wash().map(|w| w.stare().clone()) }
    }

    pub fn salvate(&self) -> Vec<GrupSalvat> {
        self.grupuri.iter().map(|g| GrupSalvat { configuratie: g.id().to_string(), folosit: g.folosit }).collect()
    }

    /// Bifa „folosit azi”. Un grup nefolosit nu trimite nimic; la beam-uri se opresc și efectele pornite.
    pub fn foloseste(&mut self, configuratie: &str, da: bool) {
        let Some(k) = self.index(configuratie) else { return };
        self.grupuri[k].folosit = da;
        if let (false, MotorGrup::Beam(m)) = (da, &mut self.grupuri[k].motor) {
            m.opreste_efectele();
            m.opreste_test();
        }
        self.aseaza();
    }

    /// Ce era salvat; configurațiile care nu mai există se ignoră, cele noi rămân folosite.
    pub fn pune_salvate(&mut self, salvate: &[GrupSalvat]) {
        for s in salvate {
            self.foloseste(&s.configuratie, s.folosit);
        }
    }

    pub fn beamuri_folosite(&self) -> bool {
        self.grupuri[self.beamuri].folosit
    }

    // ---------- Așezarea pe schelă ----------

    /// Aparatele folosite azi, de la stânga la dreapta.
    pub fn asezare(&self) -> &[LocAparat] {
        &self.asezare
    }

    /// Ordinea aleasă de om. Se ia doar dacă are exact aparatele folosite azi.
    pub fn pune_asezare(&mut self, asezare: Vec<LocAparat>) {
        let mut a = asezare.clone();
        let mut b = self.asezare.clone();
        a.sort_by(|x, y| (&x.grup, x.i).cmp(&(&y.grup, y.i)));
        b.sort_by(|x, y| (&x.grup, x.i).cmp(&(&y.grup, y.i)));
        if a == b {
            self.asezare = asezare;
            self.aseaza();
        }
    }

    /// Ordinea salvată, la pornire: ce nu se mai potrivește se completează singur.
    pub fn pune_asezare_salvata(&mut self, asezare: Vec<LocAparat>) {
        self.asezare = asezare;
        self.aseaza();
    }

    /// Aduce așezarea la aparatele folosite azi: scoate ce nu mai e, adaugă ce lipsește
    /// (un beam lângă vecinii lui, un wash la mijloc) și spune beam-urilor locul lor în rând.
    fn aseaza(&mut self) {
        let folosite: Vec<LocAparat> = self
            .grupuri
            .iter()
            .flat_map(|g| (0..g.active()).map(|i| LocAparat { grup: g.id().to_string(), i }))
            .collect();
        let mut rand: Vec<LocAparat> = Vec::new();
        for l in &self.asezare {
            if folosite.contains(l) && !rand.contains(l) {
                rand.push(l.clone());
            }
        }
        for l in folosite {
            if rand.contains(&l) {
                continue;
            }
            let e_beam = self.index(&l.grup) == Some(self.beamuri);
            let loc = if e_beam {
                // Lângă beam-ul cu numărul dinaintea lui (Beam 5 după Beam 4), oriunde ar fi acela în rând;
                // altfel înaintea primului din grup; altfel la capăt.
                let grup = rand.iter().enumerate().filter(|(_, x)| x.grup == l.grup);
                grup.clone().filter(|(_, x)| x.i < l.i).max_by_key(|(_, x)| x.i).map(|(k, _)| k + 1)
                    .or_else(|| grup.clone().map(|(k, _)| k).next())
                    .unwrap_or(rand.len())
            } else {
                rand.len() / 2
            };
            rand.insert(loc, l);
        }
        self.asezare = rand;
        // Locul fiecărui beam în rândul beam-urilor; cele nefolosite azi rămân după, în ordine.
        let id = self.grupuri[self.beamuri].id().to_string();
        let total = self.beam().stare().aparate.len();
        let mut ordine: Vec<usize> = self.asezare.iter().filter(|l| l.grup == id).map(|l| l.i).collect();
        let rest: Vec<usize> = (0..total).filter(|i| !ordine.contains(i)).collect();
        ordine.extend(rest);
        let mut locuri = vec![0; total];
        for (loc, &i) in ordine.iter().enumerate() {
            locuri[i] = loc;
        }
        self.beam_mut().pune_locuri(locuri);
    }

    /// Pentru fiecare wash folosit, beam-ul cel mai apropiat de el pe schelă (dintre cele folosite).
    fn vecini_wash(&self) -> Vec<Option<usize>> {
        let Some(w) = self.wash() else { return Vec::new() };
        let id_w = &w.profil().id;
        let id_b = self.grupuri[self.beamuri].id();
        (0..w.active())
            .map(|i| {
                let Some(loc) = self.asezare.iter().position(|l| &l.grup == id_w && l.i == i) else { return None };
                self.asezare
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| l.grup == id_b)
                    .min_by_key(|(k, _)| (k.abs_diff(loc), *k))
                    .map(|(_, l)| l.i)
            })
            .collect()
    }

    // ---------- Wash ----------

    pub fn pune_wash(&mut self, s: StareWash) {
        if let Some(w) = self.wash_mut() {
            w.pune(s);
        }
        self.aseaza();
    }

    pub fn blinder(&mut self, da: bool) {
        if let Some(w) = self.wash_mut() {
            w.tine_blinder(da);
        }
    }

    /// „Găsește-l” pentru un aparat din orice grup: el clipește alb, celelalte se sting.
    pub fn gaseste_in(&mut self, configuratie: &str, care: usize) {
        let Some(k) = self.index(configuratie) else { return };
        for (j, g) in self.grupuri.iter_mut().enumerate() {
            match (&mut g.motor, j == k) {
                (MotorGrup::Beam(m), true) => m.gaseste(care),
                (MotorGrup::Wash(m), true) => m.gaseste(care),
                (MotorGrup::Beam(m), false) => m.intuneca(3.0),
                (MotorGrup::Wash(m), false) => m.intuneca(3.0),
            }
        }
    }

    // ---------- Comenzile care trec de beam-uri ----------

    /// Câte beam-uri, montajul lor: așezarea pe schelă se potrivește după.
    pub fn pune_eveniment(&mut self, e: Eveniment) {
        self.beam_mut().pune_eveniment(e);
        self.aseaza();
    }

    pub fn gaseste(&mut self, care: usize) {
        let id = self.grupuri[self.beamuri].id().to_string();
        self.gaseste_in(&id, care);
    }

    /// Un moment schimbă și culoarea wash-urilor (sau le lasă să urmeze beam-urile).
    pub fn alege_moment(&mut self, i: usize) {
        self.beam_mut().alege_moment(i);
        let culoare = self.beam().stare().momente.get(i).map(|m| m.wash);
        if let (Some(c), Some(w)) = (culoare, self.wash_mut()) {
            let s = StareWash { culoare: c, ..w.stare().clone() };
            w.pune(s);
        }
    }

    /// „Salvează în moment” ia și culoarea wash-urilor.
    pub fn salveaza_moment(&mut self, unde: Option<usize>, din: usize) -> Option<usize> {
        let k = self.beam_mut().salveaza_moment(unde, din)?;
        if let Some(c) = self.wash().map(|w| w.stare().culoare) {
            self.beam_mut().pune_wash_moment(k, c);
        }
        Some(k)
    }

    // ---------- Comenzile comune ----------

    pub fn pas(&mut self, dt: f64) {
        for g in &mut self.grupuri {
            match &mut g.motor {
                MotorGrup::Beam(m) => m.pas(dt),
                MotorGrup::Wash(m) => m.pas(dt),
            }
        }
    }

    /// Semnalul tuturor grupurilor folosite azi, fiecare doar pe canalele lui. Un aparat care calcă
    /// peste canalele unuia dinaintea lui (din orice grup) nu primește nimic, ca să nu le încurce pe amândouă.
    pub fn cadru(&self) -> Cadru {
        let mut c = [0u8; 512];
        let mut dinainte: Vec<Range<usize>> = Vec::new();
        let ritm = self.beam().ritm();
        let culori: Vec<[u8; 3]> = self.vecini_wash().into_iter().map(|b| self.beam().culoare_beam(b.unwrap_or(0))).collect();
        for g in &self.grupuri {
            let n = g.active();
            let canale = g.canale_aparate();
            if n == 0 {
                continue;
            }
            let al_lui = match &g.motor {
                MotorGrup::Beam(m) => m.cadru(),
                MotorGrup::Wash(m) => m.cadru(&ritm, &culori),
            };
            for r in canale.into_iter().take(n) {
                if !dinainte.iter().any(|d| d.start < r.end && r.start < d.end) {
                    c[r.clone()].copy_from_slice(&al_lui[r.clone()]);
                }
                dinainte.push(r);
            }
        }
        c
    }

    /// Ultimul canal folosit de vreun grup: atât trebuie trimis simulatorului.
    pub fn canale_folosite(&self) -> usize {
        self.grupuri.iter().flat_map(|g| g.canale_aparate()).map(|r| r.end).max().unwrap_or(0).max(self.beam().canale_folosite())
    }

    pub fn stinge(&mut self, stins: bool) {
        self.beam_mut().stinge(stins);
    }

    pub fn tine(&mut self, strobo: bool, alb: bool, blitz: bool) {
        self.beam_mut().tine(strobo, alb, blitz);
    }

    pub fn tine_pulsatie(&mut self, da: bool) {
        self.beam_mut().tine_pulsatie(da);
    }

    pub fn fixeaza(&mut self, efect: Option<Efect>) {
        self.beam_mut().fixeaza(efect);
    }

    pub fn porneste_secventa(&mut self, i: usize) {
        self.beam_mut().porneste_secventa(i);
    }

    pub fn opreste_efectele(&mut self) {
        self.beam_mut().opreste_efectele();
    }

    pub fn pune_tempo(&mut self, batai_pe_minut: f64) {
        self.beam_mut().pune_tempo(batai_pe_minut);
    }

    pub fn schimba_tempo(&mut self, batai_pe_minut: f64) {
        self.beam_mut().schimba_tempo(batai_pe_minut);
    }

    pub fn pune_secventa(&mut self, i: usize, pasi: Vec<PasEfect>) {
        self.beam_mut().pune_secventa(i, pasi);
    }
}

/// Comenzile beam-urilor (culoare, mișcare, momente, test...) merg la grupul de beam-uri.
impl Deref for Instalatie {
    type Target = Motor;
    fn deref(&self) -> &Motor {
        self.beam()
    }
}

impl DerefMut for Instalatie {
    fn deref_mut(&mut self) -> &mut Motor {
        self.beam_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motor::{Schimbare, CADRE_PE_SECUNDA};

    const DT: f64 = 1.0 / CADRE_PE_SECUNDA as f64;
    const ADRESE: [usize; 8] = [1, 17, 33, 49, 65, 81, 97, 113];
    const BEAM: &str = "beam-230-7r";
    const WASH: &str = "thunder-wash-600-rgb";

    fn beam() -> Configuratie {
        Configuratie::din_json(include_str!("../../profiluri/beam-230-7r.json")).unwrap()
    }
    fn wash() -> Configuratie {
        Configuratie::din_json(include_str!("../../profiluri/thunder-wash-600-rgb.json")).unwrap()
    }
    fn cu_wash() -> Instalatie {
        Instalatie::noua(vec![beam(), wash()], &ADRESE).unwrap()
    }
    fn asteapta(i: &mut Instalatie, secunde: f64) {
        for _ in 0..(secunde / DT).round() as usize {
            i.pas(DT);
        }
    }
    /// Canalele wash-ului: dimmer, shutter, durată, roșu, verde, albastru.
    fn w(i: &Instalatie) -> [u8; 6] {
        i.cadru()[128..134].try_into().unwrap()
    }
    fn loc(grup: &str, i: usize) -> LocAparat {
        LocAparat { grup: grup.into(), i }
    }

    #[test]
    fn cu_un_singur_grup_semnalul_e_exact_al_motorului() {
        let mut i = Instalatie::noua(vec![beam()], &ADRESE[..4]).unwrap();
        let Configuratie::Beam(p) = beam() else { unreachable!() };
        let mut m = Motor::nou(p, &ADRESE[..4]).unwrap();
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
        let mut i = Instalatie::noua(vec![beam()], &ADRESE[..4]).unwrap();
        i.pas(DT);
        assert!(i.cadru().iter().any(|&v| v > 0));
        i.fixeaza(Some(Efect::Strobo));
        i.foloseste(BEAM, false);
        i.pas(DT);
        assert!(i.cadru().iter().all(|&v| v == 0));
        assert_eq!(i.stare().fixat, None, "efectele lui se opresc");
        assert_eq!(i.salvate(), vec![GrupSalvat { configuratie: BEAM.into(), folosit: false }]);
        let mut j = Instalatie::noua(vec![beam()], &ADRESE[..4]).unwrap();
        j.pune_salvate(&[GrupSalvat { configuratie: "nu-exista".into(), folosit: false }, GrupSalvat { configuratie: BEAM.into(), folosit: false }]);
        assert!(!j.beamuri_folosite());
        assert_eq!(j.grupuri()[0].nume, "Beam 230 7R");
    }

    #[test]
    fn fara_beamuri_sau_cu_dubluri_nu_porneste() {
        assert!(Instalatie::noua(vec![], &ADRESE).is_err());
        assert!(Instalatie::noua(vec![wash()], &ADRESE).is_err());
        assert!(Instalatie::noua(vec![beam(), beam()], &ADRESE).is_err());
    }

    #[test]
    fn washul_e_in_mijloc_si_ia_culoarea_beamului_de_langa_el() {
        let mut i = cu_wash();
        assert_eq!(i.asezare(), [loc(BEAM, 0), loc(BEAM, 1), loc(WASH, 0), loc(BEAM, 2), loc(BEAM, 3)]);
        assert_eq!(i.grupuri()[1].mod_dmx.as_deref(), Some("6 canale 2"));
        // Beam 2 (lângă wash) roșu, restul albastru: wash-ul se face roșu, aprins, cu obturatorul deschis.
        i.aplica(&[0, 2, 3], &Schimbare { culoare: Some(3), ..Default::default() });
        i.aplica(&[1], &Schimbare { culoare: Some(1), ..Default::default() });
        asteapta(&mut i, 0.2);
        let rosu = crate::din_hex(&i.profil().culori[1].hex);
        assert_eq!(w(&i), [255, 2, 0, rosu[0], rosu[1], rosu[2]]);
        // O culoare aleasă trece peste, la intensitatea aleasă.
        let s = i.stare_instalatie().wash.unwrap();
        i.pune_wash(StareWash { culoare: Some([0, 255, 0]), intensitate: 0.5, ..s });
        assert_eq!(w(&i), [128, 2, 0, 0, 255, 0]);
    }

    #[test]
    fn washul_urmeaza_blackoutul_strobo_si_blinderul() {
        let mut i = cu_wash();
        i.stinge(true);
        i.pas(DT);
        assert_eq!(w(&i)[0], 0, "blackout");
        i.stinge(false);
        asteapta(&mut i, 1.0);
        // Strobo rapid: stroboscopul wash-ului, cu clipiri scurte.
        let mut j = i.stare().jocuri.clone();
        j.strobo = 1.0;
        i.joaca(j);
        i.tine(true, false, false);
        i.pas(DT);
        assert_eq!(&w(&i)[..3], &[255, 250, 15]);
        // Strobo alb lent: aplicația aprinde și stinge, în alb.
        let mut j = i.stare().jocuri.clone();
        j.strobo = 0.2;
        i.joaca(j);
        i.tine(false, true, false);
        let (mut aprins, mut stins) = (0, 0);
        for _ in 0..80 {
            i.pas(DT);
            let x = w(&i);
            assert_eq!(&x[3..], &[255, 255, 255]);
            if x[0] == 255 { aprins += 1 } else { stins += 1 }
        }
        assert!(aprins > 5 && stins > 5);
        i.tine(false, false, false);
        // Blinderul: alb plin cât e ținut, peste culoarea aleasă.
        let s = i.stare_instalatie().wash.unwrap();
        i.pune_wash(StareWash { culoare: Some([255, 0, 0]), ..s });
        i.blinder(true);
        i.pas(DT);
        assert_eq!(w(&i), [255, 2, 0, 255, 255, 255]);
        i.blinder(false);
        i.pas(DT);
        assert_eq!(w(&i), [255, 2, 0, 255, 0, 0]);
    }

    #[test]
    fn washul_suprapus_peste_un_beam_nu_primeste_nimic() {
        let mut i = cu_wash();
        let s = i.stare_instalatie().wash.unwrap();
        let mut adrese = s.adrese.clone();
        adrese[0] = 20;
        i.pune_wash(StareWash { adrese, ..s });
        i.pas(DT);
        let simplu = Instalatie::noua(vec![beam()], &ADRESE).unwrap();
        assert_eq!(i.cadru()[..64], simplu.cadru()[..64], "beam-urile merg mai departe");
        assert!(i.cadru()[128..134].iter().all(|&v| v == 0));
    }

    #[test]
    fn asezarea_se_alege_si_se_potriveste_singura() {
        let mut i = cu_wash();
        // Wash-ul la stânga, beam-urile invers: Beam 4 e acum primul din rând.
        i.pune_asezare(vec![loc(WASH, 0), loc(BEAM, 3), loc(BEAM, 2), loc(BEAM, 1), loc(BEAM, 0)]);
        assert_eq!(i.asezare()[0], loc(WASH, 0));
        // Cu alte aparate decât cele folosite, nu se ia.
        i.pune_asezare(vec![loc(BEAM, 0)]);
        assert_eq!(i.asezare().len(), 5);
        // Încă două beam-uri: se pun lângă vecinii lor; wash-ul scos dispare din rând.
        let mut e = i.stare().eveniment.clone();
        e.active = 6;
        i.pune_eveniment(e);
        assert_eq!(i.asezare().len(), 7);
        let k = |l: LocAparat| i.asezare().iter().position(|x| *x == l).unwrap();
        assert_eq!(k(loc(BEAM, 4)), k(loc(BEAM, 3)) + 1);
        i.foloseste(WASH, false);
        assert!(!i.asezare().iter().any(|l| l.grup == WASH));
        assert!(i.cadru()[128..134].iter().all(|&v| v == 0));
    }

    #[test]
    fn momentul_tine_si_culoarea_washului() {
        let mut i = cu_wash();
        let s = i.stare_instalatie().wash.unwrap();
        i.pune_wash(StareWash { culoare: Some([0, 0, 255]), ..s.clone() });
        let k = i.salveaza_moment(Some(2), 0).unwrap();
        assert_eq!(i.stare().momente[k].wash, Some([0, 0, 255]));
        i.pune_wash(StareWash { culoare: None, ..s });
        i.alege_moment(k);
        assert_eq!(i.stare_instalatie().wash.unwrap().culoare, Some([0, 0, 255]));
        // Un moment fără culoare de wash îl lasă să urmeze beam-urile.
        i.alege_moment(0);
        assert_eq!(i.stare_instalatie().wash.unwrap().culoare, None);
    }

    #[test]
    fn gaseste_il_merge_pe_orice_aparat() {
        let mut i = cu_wash();
        i.gaseste_in(WASH, 0);
        let mut aprins = 0;
        for _ in 0..(2.9 / DT) as usize {
            i.pas(DT);
            let c = i.cadru();
            let dimmer = i.profil().harta.dimmer - 1;
            assert!((0..4).all(|b| c[16 * b + dimmer] == 0), "beam-urile stau stinse");
            aprins += (c[128] == 255) as usize;
        }
        assert!(aprins > 30 && aprins < 90);
        asteapta(&mut i, 0.3);
        assert!(i.cadru()[128] > 0, "după 3 secunde, totul revine");
    }
}
