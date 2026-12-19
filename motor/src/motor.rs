use crate::eveniment::Eveniment;
use crate::jocuri::{Jocuri, PASI};
use crate::miscare::{Fel, Miscare, PERIOADA};
use crate::profil::{intre, mijloc, Profil};
use crate::Cadru;
use serde::{Deserialize, Serialize};

pub const CADRE_PE_SECUNDA: u32 = 40;

/// Cât de repede se deplasează capul spre o poziție nouă (grade pe secundă).
const VITEZA: [f64; 2] = [200.0, 140.0];
/// În cât timp (secunde, aproximativ) intră sau iese o mișcare.
const INTRARE: f64 = 0.6;
/// Cât mai ține stroboscopul sau blitzul dacă fereastra nu mai confirmă că butonul e apăsat.
const TINUT: f64 = 1.5;
/// Cât de repede se schimbă diferența dintre beam-uri (ture pe secundă).
const VITEZA_DECALAJ: f64 = 0.2;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StareAparat {
    /// Adresa DMX de start, de la 1.
    pub adresa: usize,
    /// Indexul din lista de culori a profilului.
    pub culoare: usize,
    /// 0–1
    pub intensitate: f64,
    /// Direcția din sală, în grade (vezi `eveniment.rs`).
    pub lateral: f64,
    pub inaltime: f64,
    /// 0 = fără, apoi numărul din lista profilului, de la 1.
    pub gobo: usize,
    pub tremurat: bool,
    pub prisma: bool,
    /// Rotirea prismei: -1 = rapid spre stânga, 0 = fixă, 1 = rapid spre dreapta.
    pub rotire: f64,
    pub frost: bool,
    /// 0–1
    pub focus: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stare {
    pub aparate: Vec<StareAparat>,
    pub miscare: Miscare,
    pub jocuri: Jocuri,
    pub stins: bool,
    pub eveniment: Eveniment,
}

/// O modificare cerută din interfață; ce lipsește rămâne neschimbat.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Schimbare {
    pub culoare: Option<usize>,
    pub intensitate: Option<f64>,
    pub lateral: Option<f64>,
    pub inaltime: Option<f64>,
    pub gobo: Option<usize>,
    pub tremurat: Option<bool>,
    pub prisma: Option<bool>,
    pub rotire: Option<f64>,
    pub frost: Option<bool>,
    pub focus: Option<f64>,
}

pub struct Motor {
    profil: Profil,
    stare: Stare,
    /// Unde a ajuns fiecare beam, fără mișcarea adăugată: [lateral, înălțime].
    centre: Vec<[f64; 2]>,
    /// Cât de amplă e acum mișcarea fiecăruia, pe cele două direcții.
    raze: Vec<[f64; 2]>,
    /// Beam-urile ținute pe loc într-un punct, cât se reglează limitele sau alinierea.
    arata: Option<(Vec<usize>, [f64; 2])>,
    /// Faza mișcării, în ture. Se adună, deci schimbarea vitezei nu produce salturi.
    faza: f64,
    /// La ce pas au ajuns jocurile de culori și de lumini.
    pas_culori: f64,
    pas_lumini: f64,
    /// Câte secunde mai țin stroboscopul și blitzul.
    strobo: f64,
    blitz: f64,
    /// Alunecă spre decalajul cerut, la fiecare mișcare în parte.
    decalaje: [f64; Fel::TOATE.len()],
    /// Cât contează acum fiecare mișcare, fără și cu oglindă; împreună fac 1.
    /// Așa se trece lin de la una la alta, oricât de des s-ar schimba.
    ponderi: [[f64; 2]; Fel::TOATE.len()],
    /// Aparatul testat și valorile brute ale canalelor lui.
    test: Option<(usize, Vec<u8>)>,
    /// Pentru fiecare aparat: valoarea trimisă lămpii și câte secunde mai rămân.
    lampi: Vec<(u8, f64)>,
}

fn limita(v: f64, min: f64, max: f64) -> f64 {
    if v.is_finite() { v.clamp(min, max) } else { min }
}

/// Așază o mișcare între două limite: dacă nu încape, se mută și, la nevoie, se micșorează.
/// Așa nu se oprește brusc la margine.
fn incape(centru: f64, raza: f64, (min, max): (f64, f64)) -> (f64, f64) {
    let r = raza.min((max - min) / 2.0);
    (limita(centru, min + r, max - r), r)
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
        // Direcția de pornire: spre sală, pe ringul de dans.
        let (lateral, inaltime) = (0.0, 45.0);
        let aparate: Vec<_> = adrese
            .iter()
            .map(|&adresa| StareAparat {
                adresa,
                culoare: 0,
                intensitate: 1.0,
                lateral,
                inaltime,
                gobo: 0,
                tremurat: false,
                prisma: false,
                rotire: 0.0,
                frost: false,
                focus: 0.5,
            })
            .collect();
        let miscare = Miscare::default();
        let mut ponderi = [[0.0; 2]; Fel::TOATE.len()];
        ponderi[miscare.fel as usize][0] = 1.0;
        Ok(Self {
            decalaje: Fel::TOATE.map(|f| miscare.reglaje[&f].decalaj),
            ponderi,
            centre: vec![[lateral, inaltime]; aparate.len()],
            raze: vec![[0.0; 2]; aparate.len()],
            arata: None,
            lampi: vec![(0, 0.0); aparate.len()],
            test: None,
            stare: Stare {
                aparate,
                miscare,
                jocuri: Jocuri::default().corecteaza(profil.culori.len()),
                stins: false,
                eveniment: Eveniment::nou(adrese.len()),
            },
            profil,
            faza: 0.0,
            pas_culori: 0.0,
            pas_lumini: 0.0,
            strobo: 0.0,
            blitz: 0.0,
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
            if let Some(v) = s.lateral {
                a.lateral = limita(v, -180.0, 180.0);
            }
            if let Some(v) = s.inaltime {
                a.inaltime = limita(v, 0.0, 180.0);
            }
            if let Some(g) = s.gobo.filter(|&g| g <= p.gobouri.len()) {
                a.gobo = g;
            }
            if let Some(v) = s.rotire {
                a.rotire = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
            }
            if let Some(v) = s.focus {
                a.focus = limita(v, 0.0, 1.0);
            }
            a.tremurat = s.tremurat.unwrap_or(a.tremurat);
            a.prisma = s.prisma.unwrap_or(a.prisma);
            a.frost = s.frost.unwrap_or(a.frost);
        }
    }

    pub fn misca(&mut self, m: Miscare) {
        self.stare.miscare = m.corecteaza();
    }

    pub fn joaca(&mut self, j: Jocuri) {
        let j = j.corecteaza(self.profil.culori.len());
        // Un joc abia pornit începe cu primul pas.
        if j.culori.pornit && !self.stare.jocuri.culori.pornit {
            self.pas_culori = 0.0;
        }
        if j.lumini.pornit && !self.stare.jocuri.lumini.pornit {
            self.pas_lumini = 0.0;
        }
        self.stare.jocuri = j;
    }

    /// Stroboscopul și blitzul merg doar cât sunt ținute; fereastra confirmă din când în când.
    pub fn tine(&mut self, strobo: bool, blitz: bool) {
        self.strobo = if strobo { TINUT } else { 0.0 };
        self.blitz = if blitz { TINUT } else { 0.0 };
    }

    pub fn pune_eveniment(&mut self, e: Eveniment) {
        self.stare.eveniment = e.corecteaza(self.stare.aparate.len());
    }

    /// Ține câteva beam-uri într-un punct; `None` le dă drumul la loc.
    pub fn arata(&mut self, care: Vec<usize>, punct: Option<[f64; 2]>) {
        self.arata = punct
            .filter(|p| p.iter().all(|v| v.is_finite()))
            .map(|p| (care, p));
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
        let r = m.acum();
        self.faza = (self.faza + r.viteza / 60.0 * dt) % PERIOADA;
        let j = &self.stare.jocuri;
        self.pas_culori = (self.pas_culori + j.culori.viteza / 60.0 * dt) % PASI;
        self.pas_lumini = (self.pas_lumini + j.lumini.viteza / 60.0 * dt) % PASI;
        self.strobo = (self.strobo - dt).max(0.0);
        self.blitz = (self.blitz - dt).max(0.0);
        let k = 1.0 - (-dt / INTRARE).exp();
        for fel in Fel::TOATE {
            let f = fel as usize;
            let pas = VITEZA_DECALAJ / fel.efect_decalaj() * dt;
            self.decalaje[f] = apropie(self.decalaje[f], m.reglaje[&fel].decalaj, pas);
            for oglinda in [false, true] {
                let tinta = if fel == m.fel && oglinda == r.oglinda { 1.0 } else { 0.0 };
                let p = &mut self.ponderi[f][oglinda as usize];
                *p += (tinta - *p) * k;
            }
        }
        let intindere = m.fel.intindere();
        for l in &mut self.lampi {
            l.1 = (l.1 - dt).max(0.0);
        }
        for (i, a) in self.stare.aparate.iter().enumerate() {
            let tinut = self.arata.as_ref().filter(|x| x.0.contains(&i)).map(|x| x.1);
            let tinta = tinut.unwrap_or([a.lateral, a.inaltime]);
            let raza = if m.pornita && tinut.is_none() { r.marime } else { 0.0 };
            let cursa = self.stare.eveniment.montaje[i].cursa(&self.profil);
            for axa in 0..2 {
                let (centru, raza) = incape(tinta[axa], raza * intindere[axa], cursa[axa]);
                self.centre[i][axa] = apropie(self.centre[i][axa], centru, VITEZA[axa] * dt);
                self.raze[i][axa] += (raza - self.raze[i][axa]) * k;
            }
        }
    }

    /// Direcția din sală în care bate acum un beam: (lateral, înălțime).
    pub fn directie(&self, i: usize) -> (f64, f64) {
        let mut forma = [0.0; 2];
        for fel in Fel::TOATE {
            for oglinda in [false, true] {
                let pondere = self.ponderi[fel as usize][oglinda as usize];
                if pondere > 1e-4 {
                    let v = fel.forma(oglinda, self.faza, self.decalaje[fel as usize], i, self.stare.eveniment.active);
                    forma[0] += pondere * v[0];
                    forma[1] += pondere * v[1];
                }
            }
        }
        let cursa = self.stare.eveniment.montaje[i].cursa(&self.profil);
        let pe = |axa: usize, v: f64| {
            // Limitele sunt respectate mereu, și cât mișcarea încă se așază.
            limita(self.centre[i][axa] + self.raze[i][axa] * v, cursa[axa].0, cursa[axa].1)
        };
        (pe(0, forma[0]), pe(1, forma[1]))
    }

    /// Semnalul DMX pentru momentul curent.
    pub fn cadru(&self) -> Cadru {
        let mut c = [0u8; 512];
        let p = &self.profil;
        let h = &p.harta;
        for (i, a) in self.stare.aparate.iter().enumerate() {
            // Beam-urile nefolosite azi rămân cu totul la 0.
            if i >= self.stare.eveniment.active {
                break;
            }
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
            let (lateral, inaltime) = self.directie(i);
            let (pan, tilt) = self.stare.eveniment.montaje[i].fizic(p, lateral, inaltime);
            // Poziția se împarte abia la final în canalul principal și cel fin,
            // ca ambele să facă parte din același număr pe 16 biți.
            let [pan_h, pan_l] = pe_16_biti(pan / p.pan_grade);
            let [tilt_h, tilt_l] = pe_16_biti(tilt / p.tilt_grade);
            pune(h.pan, pan_h);
            pune(h.pan_fin, pan_l);
            pune(h.tilt, tilt_h);
            pune(h.tilt_fin, tilt_l);
            let jocuri = &self.stare.jocuri;
            let culoare = if jocuri.culori.pornit { jocuri.culori.culoare(self.pas_culori, i) } else { a.culoare };
            pune(h.culoare, mijloc(p.culori[culoare].interval));
            pune(h.gobo, match a.gobo.checked_sub(1).and_then(|g| p.gobouri.get(g)) {
                Some(g) => mijloc(if a.tremurat { g.tremurat } else { g.interval }),
                None => mijloc(p.fara_gobo),
            });
            pune(h.prisma, mijloc(if a.prisma { p.prisma.cu } else { p.prisma.fara }));
            pune(h.prisma_rotire, if !a.prisma || a.rotire == 0.0 {
                mijloc(p.prisma.fixa)
            } else if a.rotire < 0.0 {
                intre(p.prisma.spre_stanga, 1.0 + a.rotire)
            } else {
                intre(p.prisma.spre_dreapta, a.rotire)
            });
            pune(h.frost, mijloc(if a.frost { p.frost.cu } else { p.frost.fara }));
            pune(h.focus, (a.focus * 255.0).round() as u8);
            if !self.stare.stins && (self.blitz > 0.0 || self.strobo > 0.0) {
                // Peste orice altceva, la maxim, fără să schimbe nimic din ce era ales.
                pune(h.dimmer, 255);
                pune(h.shutter, if self.blitz > 0.0 { mijloc(p.shutter.deschis) } else { intre(p.shutter.strobo, jocuri.strobo) });
                continue;
            }
            let aprins = !self.stare.stins && a.intensitate > 0.0;
            let parte = if jocuri.lumini.pornit {
                jocuri.lumini.parte(self.pas_lumini, i, self.stare.eveniment.active)
            } else {
                1.0
            };
            pune(h.dimmer, if aprins { (a.intensitate * parte * 255.0).round() as u8 } else { 0 });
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

    fn fa(fel: Fel, pornita: bool, viteza: f64, marime: f64, decalaj: f64, oglinda: bool) -> Miscare {
        let mut m = Miscare { pornita, fel, ..Default::default() };
        m.reglaje.insert(fel, crate::Reglaje { viteza, marime, decalaj, oglinda });
        m
    }
    fn cerc(pornita: bool, viteza: f64, marime: f64, decalaj: f64) -> Miscare {
        fa(Fel::Cerc, pornita, viteza, marime, decalaj, false)
    }

    #[test]
    fn trecerea_intre_miscari_e_lina() {
        let mut m = motor();
        let mut inainte: Vec<_> = (0..4).map(|i| m.directie(i)).collect();
        // Mișcările se schimbă des, și la jumătatea trecerii precedente.
        for k in 0..64 {
            let fel = Fel::TOATE[k * 5 % 8];
            m.misca(fa(fel, true, 8.0, 30.0, (k % 5) as f64 / 4.0, k % 3 == 0));
            for _ in 0..(if k % 2 == 0 { 10 } else { 90 }) {
                m.pas(DT);
                for i in 0..4 {
                    let a = m.directie(i);
                    let d = (a.0 - inainte[i].0).abs().max((a.1 - inainte[i].1).abs());
                    assert!(d < 4.5, "{fel:?}: salt de {d}°");
                    inainte[i] = a;
                }
            }
        }
        let suma: f64 = m.ponderi.iter().flatten().sum();
        assert!((suma - 1.0).abs() < 1e-9);
    }

    #[test]
    fn formele_raman_intre_margini_si_se_inchid() {
        for fel in Fel::TOATE {
            for oglinda in [false, true] {
                for n in 1..=4 {
                    for i in 0..n {
                        for k in 0..3200 {
                            let v = fel.forma(oglinda, k as f64 / 100.0, 0.3, i, n);
                            assert!(v.iter().all(|x| x.abs() <= 1.0 + 1e-9), "{fel:?} {v:?}");
                            if fel.intindere()[1] == 0.0 {
                                assert_eq!(v[1], 0.0);
                            }
                        }
                        let (a, b) = (fel.forma(oglinda, 0.0, 0.3, i, n), fel.forma(oglinda, PERIOADA, 0.3, i, n));
                        assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6, "{fel:?} sare la reluare");
                    }
                }
            }
        }
    }

    #[test]
    fn simetria_fata_de_mijloc() {
        for k in 0..100 {
            let t = k as f64 / 37.0;
            for (fel, oglinda) in Fel::TOATE.iter().filter(|&&f| f != Fel::Foarfeca).map(|&f| (f, true)).chain([(Fel::Evantai, false)]) {
                for (st, dr) in [(0, 3), (1, 2)] {
                    let (a, b) = (fel.forma(oglinda, t, 0.2, st, 4), fel.forma(oglinda, t, 0.2, dr, 4));
                    assert!((a[0] + b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{fel:?}");
                }
            }
            let (a, b) = (Fel::Foarfeca.forma(false, t, 0.0, 0, 2), Fel::Foarfeca.forma(false, t, 0.0, 1, 2));
            assert!((a[0] + b[0]).abs() < 1e-9);
        }
    }

    #[test]
    fn fiecare_miscare_isi_tine_minte_reglajele() {
        let mut m = motor();
        let mut x = fa(Fel::Val, true, 33.0, 12.0, 0.5, true);
        x.fel = Fel::Cerc;
        m.misca(x.clone());
        assert_eq!(m.stare().miscare.reglaje[&Fel::Val].viteza, 33.0);
        // Fără reglaje = înapoi la valorile inițiale; valorile stricate se corectează.
        x.reglaje.remove(&Fel::Val);
        x.reglaje.get_mut(&Fel::Opt).unwrap().viteza = f64::NAN;
        x.reglaje.get_mut(&Fel::Cerc).unwrap().marime = 900.0;
        m.misca(x);
        let r = &m.stare().miscare.reglaje;
        assert_eq!((r[&Fel::Val].viteza, r[&Fel::Opt].viteza, r[&Fel::Cerc].marime), (12.0, 8.0, 60.0));
    }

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
        m.misca(cerc(true, 2.0, 20.0, 0.25));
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
        m.misca(cerc(true, 5.0, 20.0, 0.25));
        for _ in 0..400 {
            m.pas(DT);
        }
        let inainte = m.directie(3);
        m.misca(cerc(true, 40.0, 50.0, 0.0));
        m.pas(DT);
        let acum = m.directie(3);
        assert!((acum.0 - inainte.0).abs() < 8.0 && (acum.1 - inainte.1).abs() < 8.0);
        m.misca(cerc(false, 40.0, 50.0, 0.0));
        for _ in 0..800 {
            m.pas(DT);
        }
        assert!(m.directie(3).0.abs() < 0.01, "se întoarce în poziția aleasă");
    }

    #[test]
    fn jocul_de_culori_schimba_si_apoi_revine() {
        use crate::{FelCulori, JocCulori};
        let mut m = motor();
        m.aplica(&[0, 1, 2, 3], &Schimbare { culoare: Some(4), ..Default::default() });
        let culori = |m: &Motor| [0, 16, 32, 48].map(|b| m.cadru()[b]);
        let joc = |fel| Jocuri {
            culori: JocCulori { pornit: true, fel, culori: vec![1, 5, 2], viteza: 60.0 },
            ..Default::default()
        };
        m.joaca(joc(FelCulori::Alearga));
        assert_eq!(culori(&m), [12, 52, 22, 12]);
        asteapta(&mut m, 1.1);
        assert_eq!(culori(&m), [52, 22, 12, 52]);
        m.joaca(joc(FelCulori::Toate));
        assert_eq!(culori(&m), [52; 4]);
        m.joaca(joc(FelCulori::Alternativ));
        assert_eq!(culori(&m), [52, 22, 52, 22]);
        m.joaca(Jocuri::default());
        assert_eq!(culori(&m), [42; 4]);
    }

    #[test]
    fn jocul_de_lumini_nu_lasa_sala_in_intuneric() {
        use crate::{FelLumini, JocLumini};
        for fel in [FelLumini::PeRand, FelLumini::Alternativ, FelLumini::Aleatoriu] {
            for n in 2..=4 {
                let mut m = cu_montaj(|e| e.active = n);
                m.joaca(Jocuri { lumini: JocLumini { pornit: true, fel, viteza: 300.0, adancime: 1.0 }, ..Default::default() });
                let mut vazute = [false; 4];
                for _ in 0..2000 {
                    m.pas(DT);
                    let c = m.cadru();
                    let aprinse: Vec<_> = (0..n).filter(|i| c[i * 16 + 2] == 255).collect();
                    assert!(!aprinse.is_empty());
                    if fel == FelLumini::PeRand {
                        assert_eq!(aprinse.len(), 1);
                    }
                    aprinse.iter().for_each(|&i| vazute[i] = true);
                }
                assert!(vazute[..n].iter().all(|&v| v), "toate beam-urile participă");
            }
        }
        let mut m = motor();
        m.joaca(Jocuri { lumini: JocLumini { pornit: true, fel: FelLumini::Pulsatie, viteza: 60.0, adancime: 0.5 }, ..Default::default() });
        assert_eq!(m.cadru()[2], 128, "pulsația scade doar cât s-a cerut");
        m.stinge(true);
        assert_eq!(m.cadru()[2], 0);
    }

    #[test]
    fn strobo_si_blitz_tin_cat_sunt_apasate() {
        let mut m = motor();
        m.aplica(&[0, 1, 2, 3], &Schimbare { intensitate: Some(0.2), ..Default::default() });
        let inainte = m.cadru();
        m.tine(true, false);
        assert!((4..=207).contains(&m.cadru()[1]) && m.cadru()[2] == 255);
        m.tine(true, true);
        assert_eq!((m.cadru()[1], m.cadru()[2]), (253, 255));
        m.tine(false, false);
        assert_eq!(m.cadru(), inainte, "revine exact ce era");
        // Fereastra blocată nu lasă stroboscopul pornit.
        m.tine(true, false);
        asteapta(&mut m, 1.6);
        assert_eq!(m.cadru(), inainte);
        m.tine(true, true);
        m.stinge(true);
        assert_eq!((m.cadru()[1], m.cadru()[2]), (0, 0), "Stinge tot e mai tare");
    }

    #[test]
    fn gobo_si_prisma() {
        let mut m = motor();
        m.aplica(&[0], &Schimbare { gobo: Some(2), prisma: Some(true), rotire: Some(-1.0), frost: Some(true), ..Default::default() });
        let c = m.cadru();
        assert_eq!((c[3], c[4], c[5], c[7], c[8]), (12, 191, 128, 191, 128));
        m.aplica(&[0], &Schimbare { tremurat: Some(true), rotire: Some(1.0), gobo: Some(99), ..Default::default() });
        assert_eq!((m.cadru()[3], m.cadru()[5]), (178, 255));
        m.aplica(&[0], &Schimbare { gobo: Some(0), prisma: Some(false), ..Default::default() });
        assert_eq!((m.cadru()[3], m.cadru()[4], m.cadru()[5]), (2, 63, 31));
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
        assert_eq!((c[19], c[30], c[31], c[3]), (37, 0, 0, 2));
        m.stinge(true);
        assert_eq!((m.cadru()[17], m.cadru()[18], m.cadru()[19]), (0, 0, 37));
        m.stinge(false);
        m.opreste_test();
        assert_eq!(m.cadru()[19], 2);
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
        m.aplica(&[0], &Schimbare { culoare: Some(99), intensitate: Some(f64::NAN), lateral: Some(9e9), inaltime: Some(-5.0), ..Default::default() });
        let a = &m.stare().aparate[0];
        assert_eq!((a.culoare, a.intensitate, a.lateral, a.inaltime), (0, 0.0, 180.0, 0.0));
    }

    #[test]
    fn adresele_gresite_sunt_respinse() {
        let p = motor().profil;
        assert!(Motor::nou(p.clone(), &[1, 10]).is_err());
        assert!(Motor::nou(p.clone(), &[0]).is_err());
        assert!(Motor::nou(p.clone(), &[498]).is_err());
        assert!(Motor::nou(p, &[497]).is_ok());
    }

    fn cu_montaj(f: impl Fn(&mut Eveniment)) -> Motor {
        let mut m = motor();
        let mut e = m.stare().eveniment.clone();
        f(&mut e);
        m.pune_eveniment(e);
        m
    }

    fn asteapta(m: &mut Motor, secunde: f64) {
        for _ in 0..(secunde / DT) as usize {
            m.pas(DT);
        }
    }

    /// Încotro bate fizic un beam, ca vector din sală: (dreapta, sus, spre public).
    fn raza(m: &Motor, i: usize) -> [f64; 3] {
        let c = &m.cadru()[i * 16..];
        let c: &Cadru = &{
            let mut x = [0; 512];
            x[..16].copy_from_slice(&c[..16]);
            x
        };
        let pan = (grade(c, 10, 11, 540.0) - 180.0).to_radians();
        let tilt = (grade(c, 12, 13, 270.0) - 135.0).to_radians();
        let v = [tilt.sin() * pan.sin(), -tilt.cos(), tilt.sin() * pan.cos()];
        // Pe case, aparatul e rotit cu 180° în jurul axei spre public.
        if m.stare().eveniment.montaje[i].pe_case { [-v[0], -v[1], v[2]] } else { v }
    }

    #[test]
    fn pe_case_si_pe_schela_bat_in_aceeasi_directie() {
        let mut m = cu_montaj(|e| e.montaje[1].pe_case = true);
        m.misca(cerc(true, 12.0, 25.0, 0.0));
        m.aplica(&[0, 1], &Schimbare { lateral: Some(30.0), inaltime: Some(90.0), ..Default::default() });
        asteapta(&mut m, 4.0);
        for _ in 0..400 {
            m.pas(DT);
            let (a, b) = (raza(&m, 0), raza(&m, 1));
            for k in 0..3 {
                assert!((a[k] - b[k]).abs() < 0.001, "{a:?} / {b:?}");
            }
            assert!(a[0] > 0.0, "bate spre dreapta");
        }
    }

    #[test]
    fn limitele_nu_sunt_depasite_niciodata() {
        use crate::Zona;
        let zona = Zona { stanga: -20.0, dreapta: 35.0, jos: 30.0, sus: 70.0 };
        let mut m = motor();
        m.misca(cerc(true, 30.0, 60.0, 0.25));
        m.aplica(&[0, 1, 2, 3], &Schimbare { lateral: Some(80.0), inaltime: Some(130.0), ..Default::default() });
        asteapta(&mut m, 3.0);
        // Limita apare în plină mișcare și se aplică din prima clipă.
        let mut e = m.stare().eveniment.clone();
        for x in &mut e.montaje {
            x.zona = Some(zona.clone());
        }
        m.pune_eveniment(e);
        let (mut st, mut dr) = (f64::MAX, f64::MIN);
        for k in 0..1200 {
            for i in 0..4 {
                let (l, h) = m.directie(i);
                assert!((-20.0..=35.0).contains(&l) && (30.0..=70.0).contains(&h), "{l} {h}");
                if k > 600 {
                    (st, dr) = (st.min(l), dr.max(l));
                }
            }
            m.pas(DT);
        }
        assert!(st < -19.0 && dr > 34.0, "mișcarea folosește toată zona: {st}..{dr}");
    }

    #[test]
    fn beamurile_nefolosite_raman_stinse() {
        let m = cu_montaj(|e| e.active = 2);
        let c = m.cadru();
        assert!(c[18] == 255 && c[32..].iter().all(|&v| v == 0));
    }

    #[test]
    fn arata_un_punct_si_apoi_continua() {
        let mut m = motor();
        m.misca(cerc(true, 10.0, 20.0, 0.0));
        m.arata(vec![0], Some([-30.0, 60.0]));
        asteapta(&mut m, 8.0);
        let (l, h) = m.directie(0);
        assert!((l + 30.0).abs() < 0.01 && (h - 60.0).abs() < 0.01);
        m.arata(vec![], None);
        asteapta(&mut m, 8.0);
        assert!((m.centre[0][0]).abs() < 0.01 && m.raze[0][0] > 19.9);
    }

    #[test]
    fn evenimentul_stricat_se_corecteaza() {
        use crate::{Montaj, Zona};
        let e = Eveniment {
            active: 9,
            montaje: vec![Montaj {
                corectie: [f64::NAN, 99.0],
                zona: Some(Zona { stanga: 50.0, dreapta: -50.0, jos: 170.0, sus: 10.0 }),
                ..Default::default()
            }],
        }
        .corecteaza(4);
        let z = e.montaje[0].zona.clone().unwrap();
        assert_eq!((e.active, e.montaje.len(), e.montaje[0].corectie), (4, 4, [0.0, 20.0]));
        assert!(z.dreapta > z.stanga && z.sus > z.jos);
    }
}
