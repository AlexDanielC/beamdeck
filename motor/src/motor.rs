use crate::efecte::{self, Efect, PasEfect, Rulare, Secventa, TEMPO_IMPLICIT};
use crate::eveniment::Eveniment;
use crate::jocuri::{FelCulori, Jocuri, PASI};
use crate::miscare::{clasice, Forma, Importata, Miscare, Mod, PERIOADA};
use crate::momente::{self, Moment, MOMENTE_MAX};
use std::collections::BTreeMap;
use crate::profil::{intre, mijloc, Culoare, Profil};
use crate::wash::{din_hex, Ritm};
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
/// Poziția de pornire și cea în care aduce „Resetează pozițiile”: drept înainte, jos pe ring.
const POZITIE_DE_PORNIRE: [f64; 2] = [0.0, 45.0];
/// Cât de repede se rotește un beam, aproximativ (grade pe secundă): după blackout,
/// lumina se aprinde abia când au ajuns la loc.
const VITEZA_APARAT: f64 = 250.0;
/// După câte secunde fără nicio atingere luminile încep să varieze singure.
pub const LASAT_SINGUR: f64 = 600.0;
/// Pozițiile fixe, luate din proiectul LumiDMX al lui Toni Cluj: [lateral, înălțime] pentru beam-urile 1–4.
/// Cu mai puține beam-uri, fiecare ia poziția de pe locul lui din rând (se interpolează).
pub const POZITII_FIXE: [(&str, [[f64; 2]; 4]); 8] = [
    ("Focus", [[10.1, 79.1], [3.7, 78.6], [-3.4, 78.5], [-10.1, 78.6]]),
    ("Sus", [[0.6, 123.5]; 4]),
    ("Față", [[0.1, 97.2]; 4]),
    ("Jos", [[0.3, 67.6]; 4]),
    ("Sus în X", [[53.8, 117.4], [21.6, 115.3], [-20.4, 115.5], [-54.9, 117.4]]),
    ("Față în X", [[28.9, 97.3], [9.0, 97.3], [-9.5, 97.3], [-28.8, 97.3]]),
    ("Jos în X", [[37.0, 73.0], [14.9, 75.4], [-14.3, 75.3], [-37.0, 73.3]]),
    ("Lumina pe ring", [[-0.7, 73.8]; 4]),
];

/// Cât clipește un beam la „Găsește-l”, în secunde.
const GASESTE: f64 = 3.0;

/// Cât stă pe o variantă când e lăsat singur.
const VARIANTA: f64 = 240.0;

/// O mișcare importată, așa cum o vede interfața.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DespreImport {
    pub nume: String,
    /// Secunde pe tură, ca în original.
    pub durata: f64,
}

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
    pub importate: Vec<DespreImport>,
    pub momente: Vec<Moment>,
    /// Momentul pornit ultima dată.
    pub moment: Option<usize>,
    /// Lista e a utilizatorului (a adăugat, a șters sau a mutat momente): nu se mai ia din versiunea nouă.
    pub momente_proprii: bool,
    /// Efectul pornit cu clic pe buton: merge până la al doilea clic.
    pub fixat: Option<Efect>,
    pub secvente: Vec<Secventa>,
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
    /// Culorile din manual, ca să se poată reveni la ele după calibrare.
    culori_manual: Vec<Culoare>,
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
    /// Câte secunde mai țin stroboscopul, stroboscopul alb și blitzul.
    strobo: f64,
    alb: f64,
    blitz: f64,
    /// Pulsația ținută (tasta Alt).
    pulsatie: f64,
    /// Efectul de acum și de cât timp merge (blitzul pulsează de la pornirea lui).
    efect: Option<Efect>,
    efect_timp: f64,
    /// Faza stroboscopului lent făcut de aplicație (clipiri numărate).
    faza_strobo: f64,
    /// La „Toate culorile, lent”: cât din tura prin culori a făcut wash-ul (0–1).
    faza_roata: f64,
    /// Bătăile piesei, numărate continuu după tempo; bătaia tap-ului cade pe un număr întreg.
    batai: f64,
    tempo: f64,
    tapat: bool,
    /// Secvența care merge și bătaia la care a pornit.
    secventa: Option<(usize, f64)>,
    /// După blackout: câte secunde mai stau stinse, cât se întorc la loc.
    pana_aprinde: f64,
    /// De câte secunde nu a atins nimeni nimic.
    atins: f64,
    /// De câte secunde merge varianta de acum, când e lăsat singur.
    variat: f64,
    varianta: usize,
    /// Alunecă spre decalajul cerut, la fiecare mișcare în parte.
    decalaje: BTreeMap<String, f64>,
    /// Cât contează acum fiecare mișcare, cu felul ei de a merge; împreună fac 1.
    /// Așa se trece lin de la una la alta, oricât de des s-ar schimba.
    ponderi: Vec<(String, Mod, f64)>,
    importate: Vec<Importata>,
    /// Aparatul testat și valorile brute ale canalelor lui.
    test: Option<(usize, Vec<u8>)>,
    /// Pentru fiecare aparat: valoarea trimisă lămpii și câte secunde mai rămân.
    lampi: Vec<(u8, f64)>,
    /// „Găsește-l”: beam-ul acesta clipește alb, celelalte stau stinse, cât mai sunt secunde.
    gasit: Option<(usize, f64)>,
    /// Locul real al fiecărui beam în rând, de la stânga (privit din sală), după așezarea pe schelă.
    /// Mișcările, pozițiile fixe, jocurile și blitzul pe perechi îl folosesc în locul numărului beam-ului.
    locuri: Vec<usize>,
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
        let [lateral, inaltime] = POZITIE_DE_PORNIRE;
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
        let mut m = Self {
            decalaje: miscare.reglaje.iter().map(|(k, r)| (k.clone(), r.decalaj)).collect(),
            ponderi: vec![(miscare.fel.clone(), miscare.acum().mod_, 1.0)],
            importate: Vec::new(),
            centre: vec![[lateral, inaltime]; aparate.len()],
            raze: vec![[0.0; 2]; aparate.len()],
            arata: None,
            lampi: vec![(0, 0.0); aparate.len()],
            test: None,
            gasit: None,
            locuri: (0..adrese.len()).collect(),
            stare: Stare {
                aparate,
                miscare,
                jocuri: Jocuri::default().corecteaza(profil.culori.len()),
                stins: false,
                // Pornește cu 4 beam-uri folosite; restul se aleg din Setup eveniment.
                eveniment: Eveniment { active: adrese.len().clamp(1, 4), ..Eveniment::nou(adrese.len()) },
                importate: Vec::new(),
                momente: Vec::new(),
                moment: None,
                momente_proprii: false,
                fixat: None,
                secvente: efecte::initiale(),
            },
            culori_manual: profil.culori.clone(),
            profil,
            faza: 0.0,
            pas_culori: 0.0,
            pas_lumini: 0.0,
            strobo: 0.0,
            alb: 0.0,
            blitz: 0.0,
            pulsatie: 0.0,
            efect: None,
            efect_timp: 0.0,
            faza_strobo: 0.0,
            faza_roata: 0.0,
            batai: 0.0,
            tempo: TEMPO_IMPLICIT,
            tapat: false,
            secventa: None,
            pana_aprinde: 0.0,
            atins: 0.0,
            variat: 0.0,
            varianta: 0,
        };
        m.pune_importate(clasice());
        m.stare.momente = momente::initiale(&m.profil, &m.importate);
        Ok(m)
    }

    pub fn profil(&self) -> &Profil {
        &self.profil
    }

    // ---------- Calibrarea culorilor ----------

    /// Culorile găsite pe beam-ul real: pentru fiecare culoare de acum (în ordinea de acum), valoarea DMX la care
    /// se vede curat, sau nimic dacă roata nu o are. Culorile se reașază în ordinea de pe roată, iar tot ce
    /// le folosește (beam-uri, jocuri, momente) le urmează după nume.
    pub fn calibreaza_culori(&mut self, valori: &[Option<u8>]) -> Result<(), String> {
        // Valorile vin în ordinea manualului, chiar dacă o calibrare de dinainte a scos culori.
        let vechi = self.culori_manual.clone();
        let mut gasite: Vec<(usize, u8)> = valori.iter().enumerate().take(vechi.len()).filter_map(|(i, v)| Some((i, (*v)?))).collect();
        gasite.sort_by_key(|x| x.1);
        if gasite.is_empty() {
            return Err("Nicio culoare găsită".into());
        }
        let roata = self.profil.roata[0];
        if gasite.windows(2).any(|w| w[1].1 - w[0].1 < 2) || gasite.last().is_some_and(|x| x.1 >= roata) {
            return Err("Două culori au aceeași valoare, sau una e peste rotirea roții".into());
        }
        let n = gasite.len();
        let noi: Vec<Culoare> = (0..n)
            .map(|k| {
                let v = gasite[k].1;
                // Interval în jurul valorii găsite, ca mijlocul lui să fie exact ea, fără să atingă vecinii.
                let spre = |alta: Option<u8>| alta.map_or(4, |a: u8| (a.abs_diff(v) as u16 / 2).saturating_sub(1).min(4) as u8);
                let w = spre(k.checked_sub(1).map(|j| gasite[j].1)).min(spre(gasite.get(k + 1).map(|x| x.1))).min(v).min(roata - 1 - v);
                Culoare { interval: [v - w, v + w], ..vechi[gasite[k].0].clone() }
            })
            .collect();
        self.pune_culori(noi);
        Ok(())
    }

    /// Culorile din tabelul manualului, toate, chiar și cele care nu există pe roată.
    pub fn culori_manual(&self) -> &[Culoare] {
        &self.culori_manual
    }

    /// Înapoi la tabelul din manual.
    pub fn culori_din_manual(&mut self) {
        self.pune_culori(self.culori_manual.clone());
    }

    /// Culorile salvate după o calibrare (la pornire) sau cele noi: tot ce folosea o culoare o păstrează după nume.
    pub fn pune_culori(&mut self, noi: Vec<Culoare>) {
        if noi.is_empty() {
            return;
        }
        let vechi = std::mem::replace(&mut self.profil.culori, noi);
        let alb = self.profil.culori.iter().position(|c| c.nume == "Alb").unwrap_or(0);
        let harta = |i: usize| vechi.get(i).and_then(|c| self.profil.culori.iter().position(|x| x.nume == c.nume)).unwrap_or(alb);
        for a in &mut self.stare.aparate {
            a.culoare = harta(a.culoare);
        }
        let remapeaza = |j: &mut crate::JocCulori| {
            j.culori = j.culori.iter().map(|&i| harta(i)).collect();
            j.jumatati.clear();
        };
        remapeaza(&mut self.stare.jocuri.culori);
        self.stare.jocuri = self.stare.jocuri.clone().corecteaza(self.profil.culori.len());
        let mut momente = std::mem::take(&mut self.stare.momente);
        for m in &mut momente {
            remapeaza(&mut m.culori);
            m.culori = Jocuri { culori: m.culori.clone(), ..Jocuri::default() }.corecteaza(self.profil.culori.len()).culori;
            m.culoare = harta(m.culoare);
        }
        // Cele neatinse se refac din numele culorilor, cu ordinea nouă.
        self.pune_momente(momente, self.stare.moment, self.stare.momente_proprii);
        let cate = self.profil.culori.len();
        for m in &mut self.stare.momente {
            m.culori = Jocuri { culori: m.culori.clone(), ..Jocuri::default() }.corecteaza(cate).culori;
            m.culoare = m.culoare.min(cate - 1);
        }
    }

    pub fn stare(&self) -> &Stare {
        &self.stare
    }

    /// Adresele DMX ale beam-urilor, în ordine. Fiecare e adusă în cele 512 canale; suprapunerile sunt permise,
    /// dar un beam care calcă peste canalele unuia dinaintea lui nu primește nimic până se corectează.
    pub fn pune_adresele(&mut self, adrese: &[usize]) {
        let max = 513usize.saturating_sub(self.profil.canale).max(1);
        for (a, &x) in self.stare.aparate.iter_mut().zip(adrese) {
            a.adresa = x.clamp(1, max);
        }
        if let Some((care, _)) = &self.test {
            // Testul ținea valorile de la vechea adresă; pornește din nou de la cea nouă.
            let care = *care;
            self.porneste_test(care);
        }
    }

    /// Beam-ul folosește canale pe care le are deja unul dinaintea lui (dintre cele folosite azi).
    pub fn suprapus(&self, i: usize) -> bool {
        let a = &self.stare.aparate;
        let n = self.stare.eveniment.active.min(a.len());
        i < n && a[..i].iter().any(|b| b.adresa.abs_diff(a[i].adresa) < self.profil.canale)
    }

    /// Ce trebuie să știe wash-urile ca să meargă împreună cu beam-urile: blackout, efectul de acum, bătăile.
    pub fn ritm(&self) -> Ritm {
        let intunecat = self.intunecat();
        let j = &self.stare.jocuri;
        Ritm {
            efect: if intunecat { None } else { self.efect_acum() },
            intunecat,
            strobo: j.strobo,
            strobo_deschis: strobo_lent(j.strobo).map(|_| self.faza_strobo.fract() < 0.3),
            pas_blitz: self.efect_timp / 0.08f64.powf(j.blitz),
            batai: self.batai,
        }
    }

    /// Culoarea pe care o arată acum un beam (roșu, verde, albastru), cu jocul de culori cu tot,
    /// pentru wash-ul de lângă el. Wash-ul are LED-uri, așa că trece lin acolo unde roata beam-ului sare.
    pub fn culoare_beam(&self, i: usize) -> [u8; 3] {
        let p = &self.profil;
        let Some(a) = self.stare.aparate.get(i) else { return [255; 3] };
        if self.efect_acum() == Some(Efect::Alb) {
            return din_hex(&p.culori[0].hex);
        }
        let j = &self.stare.jocuri.culori;
        if !j.pornit {
            return din_hex(&p.culori[a.culoare.min(p.culori.len() - 1)].hex);
        }
        match j.fel {
            FelCulori::Roata => {
                // Nu se știe unde e roata beam-ului: wash-ul trece lin prin aceleași culori, în ritmul lui.
                let mut lista: Vec<[u8; 3]> = Vec::new();
                for c in &p.culori {
                    let c = din_hex(&c.hex);
                    if !lista.contains(&c) {
                        lista.push(c);
                    }
                }
                let x = self.faza_roata * lista.len() as f64;
                let k = x as usize % lista.len();
                amesteca(lista[k], lista[(k + 1) % lista.len()], x.fract())
            }
            // Curcubeul plimbă roata lin: wash-ul arată exact amestecul de acolo.
            FelCulori::Curcubeu => pe_roata(p, j.valoare(p, self.pas_culori, self.loc(i))),
            _ => {
                let la = |faza: f64| pe_roata(p, j.valoare(p, faza.rem_euclid(PASI), self.loc(i)));
                let (faza, f, w) = (self.pas_culori, self.pas_culori.fract(), j.fereastra());
                // Trecerea lină: beam-ul se stinge scurt la schimbare, wash-ul trece direct în culoarea următoare.
                if !j.lin || w <= 0.0 {
                    la(faza)
                } else if f > 1.0 - w {
                    amesteca(la(faza), la(faza + 1.0), (f - (1.0 - w)) / (2.0 * w))
                } else if f < w {
                    amesteca(la(faza - 1.0), la(faza), 0.5 + f / (2.0 * w))
                } else {
                    la(faza)
                }
            }
        }
    }

    /// Canalele fiecărui beam folosit azi (și ale celor suprapuse), ca [început, sfârșit) din cadru.
    pub fn canale_aparate(&self) -> Vec<std::ops::Range<usize>> {
        self.stare.aparate[..self.stare.eveniment.active.min(self.stare.aparate.len())]
            .iter()
            .map(|a| (a.adresa - 1)..(a.adresa - 1 + self.profil.canale).min(512))
            .collect()
    }

    /// Culoarea wash-urilor salvată într-un moment.
    pub fn pune_wash_moment(&mut self, i: usize, culoare: Option<[u8; 3]>) {
        if let Some(m) = self.stare.momente.get_mut(i) {
            if m.wash != culoare {
                m.wash = culoare;
                m.modificat = true;
            }
        }
    }

    /// Locul din rând al fiecărui beam (o permutare a numerelor lor); altceva se ignoră.
    pub fn pune_locuri(&mut self, locuri: Vec<usize>) {
        let mut vazute = vec![false; self.stare.aparate.len()];
        if locuri.len() == vazute.len() && locuri.iter().all(|&l| l < vazute.len() && !std::mem::replace(&mut vazute[l], true)) {
            self.locuri = locuri;
        }
    }

    fn loc(&self, i: usize) -> usize {
        self.locuri.get(i).copied().unwrap_or(i)
    }

    /// Toate beam-urile se sting câteva secunde, fără să se miște: când „Găsește-l” caută alt aparat.
    pub fn intuneca(&mut self, secunde: f64) {
        self.gasit = Some((usize::MAX, secunde));
    }

    /// „Găsește-l”: 3 secunde, doar beam-ul acesta clipește alb, ca să se vadă care e la montaj.
    pub fn gaseste(&mut self, care: usize) {
        self.gasit = (care < self.stare.eveniment.active).then_some((care, GASESTE));
    }

    /// Canalele pe care scrie azi grupul, ca [început, sfârșit) din cadru: beam-urile folosite, fără cele suprapuse.
    pub fn canale_proprii(&self) -> Vec<std::ops::Range<usize>> {
        (0..self.stare.eveniment.active.min(self.stare.aparate.len()))
            .filter(|&i| !self.suprapus(i))
            .map(|i| {
                let a = self.stare.aparate[i].adresa - 1;
                a..(a + self.profil.canale).min(512)
            })
            .collect()
    }

    /// Ultimul canal folosit: atât trebuie trimis simulatorului.
    pub fn canale_folosite(&self) -> usize {
        self.stare.aparate.iter().map(|a| a.adresa + self.profil.canale - 1).max().unwrap_or(0)
    }

    pub fn aplica(&mut self, care: &[usize], s: &Schimbare) {
        self.atins = 0.0;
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
        self.atins = 0.0;
        // Ca toate celelalte, și mișcările clasice se fac în jurul locului unde stau beam-urile.
        self.stare.miscare = m.corecteaza(&self.importate);
    }

    /// Pune mișcările clasice (sau altele, în teste), în locul celor de dinainte.
    pub fn pune_importate(&mut self, miscari: Vec<Importata>) {
        self.stare.importate = miscari.iter().map(|m| DespreImport { nume: m.nume.clone(), durata: m.durata() }).collect();
        self.importate = miscari;
        self.stare.miscare = self.stare.miscare.clone().corecteaza(&self.importate);
    }

    /// Oprește mișcarea și aduce toate beam-urile în poziția de pornire. Nu trimite comanda de reset a aparatelor.
    pub fn reseteaza_pozitiile(&mut self) {
        self.atins = 0.0;
        self.stare.miscare.pornita = false;
        self.arata = None;
        for a in &mut self.stare.aparate {
            [a.lateral, a.inaltime] = POZITIE_DE_PORNIRE;
        }
    }

    /// O poziție fixă: mișcarea se oprește și beam-urile stau acolo. „Lumina pe ring” pornește și difuzul.
    pub fn pozitie_fixa(&mut self, care: usize) {
        let Some((nume, loc)) = POZITII_FIXE.get(care) else { return };
        self.atins = 0.0;
        self.stare.miscare.pornita = false;
        self.arata = None;
        let n = self.stare.eveniment.active;
        let locuri: Vec<usize> = (0..n).map(|i| self.loc(i)).collect();
        for (a, &l) in self.stare.aparate.iter_mut().take(n).zip(&locuri) {
            // Locul beam-ului în rând, de la 0 (primul) la 3 (ultimul), ca la 4 beam-uri.
            let t = if n > 1 { l as f64 * 3.0 / (n - 1) as f64 } else { 1.5 };
            let (k, f) = ((t.floor() as usize).min(2), t - (t.floor().min(2.0)));
            [a.lateral, a.inaltime] = [0, 1].map(|x| loc[k][x] + (loc[k + 1][x] - loc[k][x]) * f);
            if *nume == "Lumina pe ring" {
                a.frost = true;
            }
        }
    }

    pub fn joaca(&mut self, j: Jocuri) {
        self.atins = 0.0;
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
    pub fn tine(&mut self, strobo: bool, alb: bool, blitz: bool) {
        if strobo || alb || blitz {
            self.atins = 0.0;
        }
        self.strobo = if strobo { TINUT } else { 0.0 };
        self.alb = if alb { TINUT } else { 0.0 };
        self.blitz = if blitz { TINUT } else { 0.0 };
    }

    /// Pulsația merge doar cât e ținută, ca strobo; fereastra confirmă din când în când.
    pub fn tine_pulsatie(&mut self, da: bool) {
        if da {
            self.atins = 0.0;
        }
        self.pulsatie = if da { TINUT } else { 0.0 };
    }

    // ---------- Efecte pornite cu clic și secvențe ----------

    /// Pornește sau oprește un efect cu clic; înlocuiește orice alt efect sau secvență.
    pub fn fixeaza(&mut self, efect: Option<Efect>) {
        self.atins = 0.0;
        self.secventa = None;
        self.stare.fixat = efect;
    }

    /// A doua apăsare pe aceeași secvență o oprește; alta o înlocuiește.
    pub fn porneste_secventa(&mut self, i: usize) {
        self.atins = 0.0;
        self.stare.fixat = None;
        if self.secventa.is_some_and(|(c, _)| c == i) || self.stare.secvente.get(i).is_none_or(|s| s.pasi.is_empty()) {
            self.secventa = None;
            return;
        }
        // După tap, secvența se socotește de la cea mai apropiată bătaie: efectul pornește imediat,
        // iar schimbările cad pe muzică.
        let b = self.batai;
        let inceput = if !self.tapat { b } else if b.fract() < 0.5 { b.floor() } else { b.ceil() };
        self.secventa = Some((i, inceput));
    }

    pub fn opreste_efectele(&mut self) {
        self.stare.fixat = None;
        self.secventa = None;
    }

    /// Tempoul bătut cu tap; ultima apăsare a fost chiar acum, deci acum e o bătaie.
    pub fn pune_tempo(&mut self, batai_pe_minut: f64) {
        if !(40.0..=250.0).contains(&batai_pe_minut) {
            return;
        }
        self.tempo = batai_pe_minut;
        self.batai = self.batai.round();
        self.tapat = true;
    }

    /// BPM-ul scris de mână: schimbă doar viteza, bătaia rămâne unde era (nu sare nimic).
    pub fn schimba_tempo(&mut self, batai_pe_minut: f64) {
        if (40.0..=250.0).contains(&batai_pe_minut) {
            self.tempo = batai_pe_minut;
        }
    }

    pub fn rulare(&self) -> Option<Rulare> {
        let (care, inceput) = self.secventa?;
        let s = self.stare.secvente.get(care)?;
        let trecut = self.batai - inceput;
        Some(Rulare { care, pas: s.pas_la(trecut).unwrap_or(s.pasi.len() - 1), progres: (trecut / s.batai()).clamp(0.0, 1.0) })
    }

    /// Pașii noi ai unei secvențe, din Editare. Una fără niciun pas nu se poate.
    pub fn pune_secventa(&mut self, i: usize, pasi: Vec<PasEfect>) {
        let pasi = efecte::curata(pasi);
        if pasi.is_empty() {
            return;
        }
        if let Some(s) = self.stare.secvente.get_mut(i) {
            s.pasi = pasi;
            s.modificata = true;
            if self.secventa.is_some_and(|(c, _)| c == i) {
                self.secventa = None;
            }
        }
    }

    /// Secvențele salvate: ce n-a schimbat utilizatorul vine din versiunea de acum.
    pub fn pune_secvente(&mut self, salvate: Vec<Secventa>) {
        for s in &mut self.stare.secvente {
            if let Some(x) = salvate.iter().find(|x| x.nume == s.nume && x.modificata) {
                let pasi = efecte::curata(x.pasi.clone());
                if !pasi.is_empty() {
                    *s = Secventa { pasi, ..x.clone() };
                }
            }
        }
    }

    /// Ce efect se vede acum: tasta ținută are întâietate, apoi efectul pornit cu clic, apoi secvența.
    fn efect_acum(&self) -> Option<Efect> {
        if self.blitz > 0.0 {
            Some(Efect::Blitz)
        } else if self.alb > 0.0 {
            Some(Efect::Alb)
        } else if self.strobo > 0.0 {
            Some(Efect::Strobo)
        } else if self.pulsatie > 0.0 {
            Some(Efect::Pulsatie)
        } else if self.stare.fixat.is_some() {
            self.stare.fixat
        } else {
            let (care, inceput) = self.secventa?;
            let s = self.stare.secvente.get(care)?;
            s.pas_la(self.batai - inceput).map(|p| s.pasi[p].efect)
        }
    }

    pub fn pune_eveniment(&mut self, e: Eveniment) {
        let inainte = self.stare.eveniment.active;
        self.stare.eveniment = e.corecteaza(self.stare.aparate.len());
        // Beam-urile adăugate fac ce face primul: culoare, gobo, prismă, difuz, focus, direcție.
        // Altfel ar porni cu ce aveau de la început (sau de când au fost scoase ultima dată).
        for i in inainte..self.stare.eveniment.active {
            let adresa = self.stare.aparate[i].adresa;
            self.stare.aparate[i] = StareAparat { adresa, ..self.stare.aparate[0].clone() };
            self.centre[i] = self.centre[0];
            self.raze[i] = self.raze[0];
        }
    }

    // ---------- Momente ----------

    /// Pornește un moment: doar mișcarea și culorile. Prisma, gobo-ul, intensitatea, jocul de lumini rămân cum sunt.
    pub fn alege_moment(&mut self, i: usize) {
        let Some(m) = self.stare.momente.get(i).cloned() else { return };
        self.stare.moment = Some(i);
        self.varianta = 0;
        self.variat = 0.0;
        let mut miscare = self.stare.miscare.clone();
        match &m.miscare {
            Some(fel) => {
                miscare.pornita = true;
                miscare.fel = fel.clone();
                if let Some(r) = &m.reglaje {
                    miscare.reglaje.insert(fel.clone(), r.clone());
                }
            }
            None => miscare.pornita = false,
        }
        self.misca(miscare);
        self.joaca(Jocuri { culori: m.culori.clone(), ..self.stare.jocuri.clone() });
        let toate: Vec<usize> = (0..self.stare.eveniment.active).collect();
        self.aplica(&toate, &Schimbare { culoare: Some(m.culoare), ..Default::default() });
    }

    /// Pune mișcarea și culorile de acum într-un moment (`None` = unul nou). Culoarea simplă e a beam-ului `din`.
    /// Întoarce locul momentului.
    pub fn salveaza_moment(&mut self, unde: Option<usize>, din: usize) -> Option<usize> {
        self.atins = 0.0;
        let s = &self.stare;
        let fel = s.miscare.pornita.then(|| s.miscare.fel.clone());
        let culoare = s.aparate.get(din).or(s.aparate.first()).map_or(0, |a| a.culoare);
        let nou = Moment {
            reglaje: fel.as_ref().and_then(|f| s.miscare.reglaje.get(f).cloned()),
            culori: s.jocuri.culori.clone(),
            culoare,
            modificat: true,
            ..Moment::default()
        };
        let i = match unde.filter(|&i| i < s.momente.len()) {
            Some(i) => {
                let vechi = &s.momente[i];
                // Variantele rămân, cu mișcarea nouă în frunte.
                let mut variante: Vec<String> = fel.iter().cloned().collect();
                variante.extend(vechi.variante.iter().filter(|v| Some(*v) != fel.as_ref()).cloned());
                if fel.is_none() {
                    variante.clear();
                }
                self.stare.momente[i] = Moment { nume: vechi.nume.clone(), miscare: fel, variante, ..nou };
                i
            }
            None if s.momente.len() < MOMENTE_MAX => {
                let nume = format!("Moment {}", s.momente.len() + 1);
                self.stare.momente.push(Moment { nume, variante: fel.iter().cloned().collect(), miscare: fel, ..nou });
                self.stare.momente_proprii = true;
                self.stare.momente.len() - 1
            }
            None => return None,
        };
        self.stare.moment = Some(i);
        Some(i)
    }

    pub fn redenumeste_moment(&mut self, i: usize, nume: &str) {
        let nume: String = nume.trim().chars().take(30).collect();
        if let (Some(m), false) = (self.stare.momente.get_mut(i), nume.is_empty()) {
            m.nume = nume;
            m.modificat = true;
        }
    }

    /// Momentele salvate pe calculator, cu cel pornit ultima dată.
    pub fn pune_momente(&mut self, momente: Vec<Moment>, moment: Option<usize>, proprii: bool) {
        let activ = moment.and_then(|i| momente.get(i)).map(|m| m.nume.clone());
        let initiale = momente::initiale(&self.profil, &self.importate);
        self.stare.momente_proprii = proprii && !momente.is_empty();
        if !momente.is_empty() && !proprii && momente.iter().all(|m| !m.modificat) {
            // Neatinse deloc: toate din versiunea de acum, cu ordinea ei.
            self.stare.momente = initiale;
        } else if !momente.is_empty() {
            // Ce n-a schimbat utilizatorul vine din versiunea de acum, cu toate corecturile ei.
            self.stare.momente = momente
                .into_iter()
                .take(MOMENTE_MAX)
                .map(|m| if m.modificat { m } else { initiale.iter().find(|x| x.nume == m.nume).cloned().unwrap_or(m) })
                .collect();
        }
        self.stare.moment = activ.and_then(|n| self.stare.momente.iter().position(|m| m.nume == n));
    }

    /// Scoate un moment; îl întoarce, ca fereastra să-l poată pune la loc („Anulează”).
    pub fn sterge_moment(&mut self, i: usize) -> Option<Moment> {
        if i >= self.stare.momente.len() {
            return None;
        }
        self.atins = 0.0;
        let m = self.stare.momente.remove(i);
        self.stare.moment = match self.stare.moment {
            Some(k) if k == i => None,
            Some(k) if k > i => Some(k - 1),
            k => k,
        };
        self.stare.momente_proprii = true;
        Some(m)
    }

    /// Pune un moment înapoi pe locul lui (după „Anulează”).
    pub fn insereaza_moment(&mut self, i: usize, m: Moment) {
        if self.stare.momente.len() >= MOMENTE_MAX {
            return;
        }
        let i = i.min(self.stare.momente.len());
        self.stare.momente.insert(i, m);
        if let Some(k) = self.stare.moment.filter(|&k| k >= i) {
            self.stare.moment = Some(k + 1);
        }
        self.stare.momente_proprii = true;
    }

    /// Mută un moment în alt loc; tastele 1–9 urmează noua ordine.
    pub fn muta_moment(&mut self, din: usize, la: usize) {
        let n = self.stare.momente.len();
        if din >= n || la >= n || din == la {
            return;
        }
        self.atins = 0.0;
        let activ = self.stare.moment.map(|k| k == din);
        let m = self.stare.momente.remove(din);
        self.stare.momente.insert(la, m);
        self.stare.moment = match (self.stare.moment, activ) {
            (_, Some(true)) => Some(la),
            (Some(k), _) if din < k && k <= la => Some(k - 1),
            (Some(k), _) if la <= k && k < din => Some(k + 1),
            (k, _) => k,
        };
        self.stare.momente_proprii = true;
    }

    /// Mișcările prin care trece momentul când e lăsat singur; prima e mișcarea momentului.
    /// Dacă mișcarea momentului a fost scoasă, o ia pe următoarea, la aceeași mărime și viteză față de original.
    pub fn pune_variante(&mut self, i: usize, variante: Vec<String>) {
        let importate = &self.importate;
        let Some(m) = self.stare.momente.get_mut(i) else { return };
        let mut lista: Vec<String> = Vec::new();
        for v in variante {
            if !lista.contains(&v) && Forma::din(&v, importate).is_some() {
                lista.push(v);
            }
        }
        // Un moment are mereu o mișcare: ultima nu se poate scoate.
        let Some(prima) = lista.first().cloned() else { return };
        let schimbata = m.miscare.as_ref().is_some_and(|x| !lista.contains(x));
        if schimbata {
            let durata = |cheie: &str| cheie.strip_prefix(crate::IMPORT).and_then(|n| importate.iter().find(|x| x.nume == n)).map(|x| x.durata());
            let vechi = m.miscare.as_deref().and_then(durata);
            m.reglaje = match (m.reglaje.take(), vechi, durata(&prima)) {
                // Între două clasice: același procent din original.
                (Some(r), Some(v), Some(n)) if v > 0.0 && n > 0.0 => Some(crate::Reglaje { viteza: (r.viteza * v / n).min(60.0), ..r }),
                _ => None,
            };
            m.miscare = Some(prima);
        } else if let Some(x) = &m.miscare {
            lista.retain(|v| v != x);
            lista.insert(0, x.clone());
        }
        m.variante = lista;
        m.modificat = true;
        if schimbata && self.stare.moment == Some(i) {
            self.alege_moment(i);
        }
    }

    /// Culorile unui moment: jocul de culori și culoarea simplă (când jocul e oprit).
    /// Dacă momentul merge acum, se văd pe loc; mișcarea nu se atinge.
    pub fn pune_culori_moment(&mut self, i: usize, culori: crate::JocCulori, culoare: usize) {
        let Some(m) = self.stare.momente.get_mut(i) else { return };
        m.culori = culori.clone();
        m.culoare = culoare;
        m.modificat = true;
        if self.stare.moment == Some(i) {
            self.joaca(Jocuri { culori, ..self.stare.jocuri.clone() });
            let toate: Vec<usize> = (0..self.stare.eveniment.active).collect();
            self.aplica(&toate, &Schimbare { culoare: Some(culoare), ..Default::default() });
        }
    }

    /// Lăsat singur, trece rar la următoarea variantă a momentului.
    fn variaza(&mut self, dt: f64) {
        self.atins += dt;
        let Some(m) = self.stare.moment.and_then(|i| self.stare.momente.get(i)) else { return };
        if self.atins < LASAT_SINGUR || !self.stare.miscare.pornita || self.stare.stins || m.variante.len() < 2 {
            self.variat = 0.0;
            return;
        }
        self.variat += dt;
        if self.variat < VARIANTA {
            return;
        }
        self.variat = 0.0;
        self.varianta = (self.varianta + 1) % m.variante.len();
        let fel = m.variante[self.varianta].clone();
        if Forma::din(&fel, &self.importate).is_some() {
            let miscare = Miscare { fel, ..self.stare.miscare.clone() };
            self.stare.miscare = miscare.corecteaza(&self.importate);
        }
    }

    /// Ține câteva beam-uri într-un punct; `None` le dă drumul la loc.
    pub fn arata(&mut self, care: Vec<usize>, punct: Option<[f64; 2]>) {
        self.arata = punct
            .filter(|p| p.iter().all(|v| v.is_finite()))
            .map(|p| (care, p));
    }

    /// Blackout: întuneric, totul pe pauză, beam-urile drepte (în jos pe schelă, în sus pe case).
    /// La aprindere se întorc unde erau și lumina vine abia când au ajuns.
    pub fn stinge(&mut self, stins: bool) {
        self.atins = 0.0;
        if self.stare.stins && !stins {
            let drum = (0..self.stare.eveniment.active)
                .map(|i| {
                    let (l, h) = self.directie(i);
                    let [pl, ph] = self.parcat(i);
                    (l - pl).abs().max((h - ph).abs())
                })
                .fold(0.0, f64::max);
            self.pana_aprinde = (drum / VITEZA_APARAT + 0.1).min(0.9);
        }
        if stins {
            self.pana_aprinde = 0.0;
            self.opreste_efectele();
        }
        self.stare.stins = stins;
    }

    /// Unde stă un beam pe timpul blackout-ului.
    fn parcat(&self, i: usize) -> [f64; 2] {
        [0.0, if self.stare.eveniment.montaje[i].pe_case { 180.0 } else { 0.0 }]
    }

    /// Stinse de tot: blackout sau încă în drum spre locul lor după blackout.
    fn intunecat(&self) -> bool {
        self.stare.stins || self.pana_aprinde > 0.0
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
        self.pana_aprinde = (self.pana_aprinde - dt).max(0.0);
        self.gasit = self.gasit.map(|(i, t)| (i, t - dt)).filter(|g| g.1 > 0.0);
        self.variaza(dt);
        // Pe blackout, mișcarea și jocurile stau pe loc și continuă de unde au rămas.
        let merge = if self.stare.stins { 0.0 } else { dt };
        let m = &self.stare.miscare;
        let r = m.acum();
        self.faza = (self.faza + r.viteza / 60.0 * merge) % PERIOADA;
        let j = &self.stare.jocuri;
        self.pas_culori = (self.pas_culori + j.culori.viteza / 60.0 * merge) % PASI;
        self.pas_lumini = (self.pas_lumini + j.lumini.viteza / 60.0 * merge) % PASI;
        if j.culori.pornit && j.culori.fel == FelCulori::Roata {
            self.faza_roata = (self.faza_roata + merge / tura_roata(j.culori.viteza)).fract();
        }
        self.strobo = (self.strobo - dt).max(0.0);
        self.alb = (self.alb - dt).max(0.0);
        self.blitz = (self.blitz - dt).max(0.0);
        self.pulsatie = (self.pulsatie - dt).max(0.0);
        self.batai += self.tempo / 60.0 * dt;
        if let Some((care, inceput)) = self.secventa {
            if self.stare.secvente.get(care).is_none_or(|s| self.batai - inceput >= s.batai()) {
                self.secventa = None;
            }
        }
        let efect = self.efect_acum();
        self.efect_timp = if efect.is_some() && efect == self.efect { self.efect_timp + dt } else { 0.0 };
        self.efect = efect;
        self.faza_strobo = (self.faza_strobo + strobo_lent(self.stare.jocuri.strobo).unwrap_or(0.0) * dt) % 1000.0;
        let k = 1.0 - (-dt / INTRARE).exp();
        for (cheie, x) in &m.reglaje {
            let efect = Forma::din(cheie, &self.importate).map_or(1.0, |f| f.efect_decalaj());
            let d = self.decalaje.entry(cheie.clone()).or_insert(x.decalaj);
            *d = apropie(*d, x.decalaj, VITEZA_DECALAJ / efect * dt);
        }
        let tinta = (m.fel.clone(), r.mod_);
        if !self.ponderi.iter().any(|p| (&p.0, p.1) == (&tinta.0, tinta.1)) {
            self.ponderi.push((tinta.0.clone(), tinta.1, 0.0));
        }
        for p in &mut self.ponderi {
            let da = (&p.0, p.1) == (&tinta.0, tinta.1);
            p.2 += (if da { 1.0 } else { 0.0 } - p.2) * k;
        }
        // Ce nu mai contează se scoate, iar ce rămâne face mereu 1 împreună.
        self.ponderi.retain(|p| p.2 > 1e-4 || (&p.0, p.1) == (&tinta.0, tinta.1));
        let suma: f64 = self.ponderi.iter().map(|p| p.2).sum();
        self.ponderi.iter_mut().for_each(|p| p.2 /= suma);
        let intindere = Forma::din(&m.fel, &self.importate).map_or([0.0; 2], |f| f.intindere(r.marime));
        for l in &mut self.lampi {
            l.1 = (l.1 - dt).max(0.0);
        }
        for (i, a) in self.stare.aparate.iter().enumerate() {
            let tinut = self.arata.as_ref().filter(|x| x.0.contains(&i)).map(|x| x.1);
            let tinta = tinut.unwrap_or([a.lateral, a.inaltime]);
            let misca = m.pornita && tinut.is_none();
            let cursa = self.stare.eveniment.montaje[i].cursa(&self.profil);
            for axa in 0..2 {
                let (centru, raza) = incape(tinta[axa], if misca { intindere[axa] } else { 0.0 }, cursa[axa]);
                self.centre[i][axa] = apropie(self.centre[i][axa], centru, VITEZA[axa] * dt);
                self.raze[i][axa] += (raza - self.raze[i][axa]) * k;
            }
        }
    }

    /// Direcția din sală în care bate acum un beam: (lateral, înălțime).
    pub fn directie(&self, i: usize) -> (f64, f64) {
        let mut forma = [0.0; 2];
        for (cheie, m, pondere) in &self.ponderi {
            let Some(f) = Forma::din(cheie, &self.importate) else { continue };
            let decalaj = self.decalaje.get(cheie).copied().unwrap_or(0.0);
            let v = f.forma(*m, self.faza, decalaj, self.loc(i), self.stare.eveniment.active);
            forma[0] += pondere * v[0];
            forma[1] += pondere * v[1];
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
            if self.suprapus(i) {
                continue;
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
            let (lateral, inaltime) = if self.stare.stins {
                let [l, h] = self.parcat(i);
                (l, h)
            } else {
                self.directie(i)
            };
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
            pune(h.culoare, if jocuri.culori.pornit {
                jocuri.culori.valoare(p, self.pas_culori, self.loc(i))
            } else {
                mijloc(p.culori[a.culoare].interval)
            });
            pune(h.gobo, match a.gobo.checked_sub(1).and_then(|g| p.gobouri.get(g)) {
                Some(g) => mijloc(if a.tremurat { g.tremurat } else { g.interval }),
                None => mijloc(p.fara_gobo),
            });
            // „Oprit” se trimite ca cea mai mică valoare a intervalului (0), ca în LumiDMX: la mijlocul lui (63),
            // pe beam-urile reale difuzul era deja pornit puțin și focusul nu mai avea niciun efect.
            pune(h.prisma, if a.prisma { mijloc(p.prisma.cu) } else { p.prisma.fara[0] });
            pune(h.prisma_rotire, if !a.prisma || a.rotire == 0.0 {
                p.prisma.fixa[0]
            } else if a.rotire < 0.0 {
                intre(p.prisma.spre_stanga, 1.0 + a.rotire)
            } else {
                intre(p.prisma.spre_dreapta, a.rotire)
            });
            pune(h.frost, if a.frost { mijloc(p.frost.cu) } else { p.frost.fara[0] });
            pune(h.focus, (a.focus * 255.0).round() as u8);
            if let Some((g, t)) = self.gasit {
                // De două ori pe secundă, alb, doar beam-ul căutat; restul stau stinse.
                let aprins = g == i && (t * 4.0) as usize % 2 == 1;
                if g == i {
                    pune(h.culoare, mijloc(p.culori[0].interval));
                }
                pune(h.dimmer, if aprins { 255 } else { 0 });
                pune(h.shutter, if aprins { mijloc(p.shutter.deschis) } else { p.shutter.inchis[0] });
                continue;
            }
            // Strobo și blitz: peste orice altceva, fără să schimbe nimic din ce era ales.
            let efect = if self.intunecat() { None } else { self.efect_acum() };
            let o_pereche = |pas: f64| if self.stare.eveniment.active == 1 { pas as usize % 2 == 0 } else { self.loc(i) % 2 == pas as usize % 2 };
            match efect {
                Some(Efect::Blitz) => {
                    // Câte o pereche pe rând (1 și 3, apoi 2 și 4), cu strobo rapid și o pulsație care se stinge.
                    // De la o pereche pe secundă (0%) la una la 0,08 s (100%), în proporții egale.
                    let jumatate = 1.0 * 0.08f64.powf(jocuri.blitz);
                    let pas = self.efect_timp / jumatate;
                    let aprins = o_pereche(pas);
                    pune(h.dimmer, if aprins { (255.0 * (1.0 - 0.6 * pas.fract())).round() as u8 } else { 0 });
                    pune(h.shutter, if aprins { intre(p.shutter.strobo, 0.92) } else { p.shutter.inchis[0] });
                    continue;
                }
                Some(Efect::BlitzTempo) => {
                    // Pe fiecare bătaie, altă pereche: aprinsă în prima jumătate a bătăii, apoi stinsă.
                    let aprins = o_pereche(self.batai) && self.batai.fract() < 0.5;
                    pune(h.dimmer, if aprins { (255.0 * (1.0 - self.batai.fract())).round() as u8 } else { 0 });
                    pune(h.shutter, if aprins { intre(p.shutter.strobo, 0.92) } else { p.shutter.inchis[0] });
                    continue;
                }
                Some(e @ (Efect::Strobo | Efect::Alb)) => {
                    if e == Efect::Alb {
                        pune(h.culoare, mijloc(p.culori[0].interval));
                    }
                    pune(h.dimmer, 255);
                    pune(h.shutter, match strobo_lent(jocuri.strobo) {
                        // Strobo lent: aplicația deschide și închide obturatorul, cam o treime din fiecare clipire aprins.
                        Some(_) => if self.faza_strobo.fract() < 0.3 { mijloc(p.shutter.deschis) } else { p.shutter.inchis[0] },
                        None => intre(p.shutter.strobo, (jocuri.strobo - 0.5) * 2.0),
                    });
                    continue;
                }
                Some(Efect::Pulsatie) | None => {}
            }
            let intensitate = a.intensitate;
            let aprins = !self.intunecat() && intensitate > 0.0;
            // Pulsația ține locul jocului de lumini cât merge.
            let mut parte = if efect == Some(Efect::Pulsatie) {
                efecte::puls(self.batai)
            } else if jocuri.lumini.pornit {
                jocuri.lumini.parte(self.pas_lumini, self.loc(i), self.stare.eveniment.active)
            } else {
                1.0
            };
            if jocuri.culori.pornit {
                parte *= jocuri.culori.lumina(self.pas_culori);
            }
            pune(h.dimmer, if aprins { (intensitate * parte * 255.0).round() as u8 } else { 0 });
            // Când e stins, închidem și obturatorul: întuneric real, nu intensitate minimă.
            pune(h.shutter, if aprins { mijloc(p.shutter.deschis) } else { p.shutter.inchis[0] });
        }
        c
    }
}

/// La „Toate culorile, lent”: în câte secunde trece wash-ul prin toate culorile. Cursorul de viteză
/// (1–180) o duce de la 90 de secunde la 6; un singur număr de potrivit după probă, fără cronometru.
pub fn tura_roata(viteza: f64) -> f64 {
    const LENT: f64 = 90.0;
    const REPEDE: f64 = 6.0;
    let x = viteza.clamp(1.0, 180.0).ln() / 180f64.ln();
    LENT * (REPEDE / LENT).powf(x)
}

/// Între două culori: `t` = 0 e prima, 1 e a doua.
fn amesteca(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|k| (a[k] as f64 + (b[k] as f64 - a[k] as f64) * t).round() as u8)
}

/// Culoarea de pe roata beam-ului la o valoare a canalului: întreagă în mijlocul unei culori,
/// amestecată lin între două culori vecine.
fn pe_roata(p: &Profil, v: u8) -> [u8; 3] {
    let mut centre: Vec<(f64, [u8; 3])> = p.culori.iter().map(|c| (mijloc(c.interval) as f64, din_hex(&c.hex))).collect();
    centre.sort_by(|a, b| a.0.total_cmp(&b.0));
    let v = v as f64;
    let Some(k) = centre.iter().rposition(|c| c.0 <= v) else { return centre[0].1 };
    match centre.get(k + 1) {
        Some(urm) if urm.0 > centre[k].0 => amesteca(centre[k].1, urm.1, (v - centre[k].0) / (urm.0 - centre[k].0)),
        _ => centre[k].1,
    }
}

/// Prima jumătate a cursorului de strobo e făcută de aplicație: 1–8 clipiri pe secundă, mai încet decât poate beam-ul.
/// A doua jumătate trece pe stroboscopul beam-ului, de la cel mai lent al lui la cel mai rapid.
pub fn strobo_lent(viteza: f64) -> Option<f64> {
    (viteza < 0.5).then(|| 8f64.powf(viteza / 0.5))
}

fn pe_16_biti(fractie: f64) -> [u8; 2] {
    ((fractie.clamp(0.0, 1.0) * 65535.0).round() as u16).to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / CADRE_PE_SECUNDA as f64;

    use crate::{Fel, Punct, IMPORT};

    fn fa(fel: Fel, pornita: bool, viteza: f64, marime: f64, decalaj: f64, mod_: Mod) -> Miscare {
        let mut m = Miscare { pornita, fel: fel.cheie(), ..Default::default() };
        m.reglaje.insert(fel.cheie(), crate::Reglaje { viteza, marime, decalaj, mod_ });
        m
    }
    fn cerc(pornita: bool, viteza: f64, marime: f64, decalaj: f64) -> Miscare {
        fa(Fel::Cerc, pornita, viteza, marime, decalaj, Mod::Impreuna)
    }

    #[test]
    fn trecerea_intre_miscari_e_lina() {
        let mut m = motor();
        let mut inainte: Vec<_> = (0..4).map(|i| m.directie(i)).collect();
        // Mișcările se schimbă des, și la jumătatea trecerii precedente.
        for k in 0..80 {
            let fel = Fel::TOATE[k * 5 % Fel::TOATE.len()];
            m.misca(fa(fel, true, 2.0, 30.0, (k % 5) as f64 / 4.0, Mod::TOATE[k % 4]));
            for _ in 0..(if k % 2 == 0 { 10 } else { 90 }) {
                m.pas(DT);
                for i in 0..4 {
                    let a = m.directie(i);
                    let d = (a.0 - inainte[i].0).abs().max((a.1 - inainte[i].1).abs());
                    // Sub 240°/s: un beam 7R ajunge cam la 300°/s, deci aparatul poate urma.
                    assert!(d < 6.0, "{fel:?}: salt de {d}°");
                    inainte[i] = a;
                }
            }
        }
        let suma: f64 = m.ponderi.iter().map(|p| p.2).sum();
        assert!((suma - 1.0).abs() < 1e-9 && m.ponderi.len() < 10);
    }

    #[test]
    fn formele_raman_intre_margini_si_se_inchid() {
        for fel in Fel::TOATE {
            for mod_ in Mod::TOATE {
                for n in 1..=4 {
                    for i in 0..n {
                        for k in 0..3200 {
                            let v = fel.forma(mod_, k as f64 / 100.0, 0.3, i, n);
                            assert!(v.iter().all(|x| x.abs() <= 1.0 + 1e-9), "{fel:?} {v:?}");
                            if fel.intindere()[1] == 0.0 {
                                assert_eq!(v[1].abs(), 0.0);
                            }
                        }
                        let (a, b) = (fel.forma(mod_, 0.0, 0.3, i, n), fel.forma(mod_, PERIOADA, 0.3, i, n));
                        assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6, "{fel:?} {mod_:?} sare la reluare");
                    }
                }
            }
        }
    }

    #[test]
    fn felurile_de_a_merge_impreuna() {
        for k in 0..100 {
            let t = k as f64 / 37.0;
            for fel in Fel::TOATE.into_iter().filter(|f| f.are_mod()) {
                // În oglindă: stânga face invers față de dreapta.
                for (st, dr) in [(0, 3), (1, 2)] {
                    let (a, b) = (fel.forma(Mod::Oglinda, t, 0.2, st, 4), fel.forma(Mod::Oglinda, t, 0.2, dr, 4));
                    assert!((a[0] + b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{fel:?}");
                }
                // Alternativ: 1 și 2 în sensuri opuse.
                let (a, b) = (fel.forma(Mod::Alternativ, t, 0.2, 0, 4), fel.forma(Mod::Alternativ, t, 0.2, 1, 4));
                assert!((a[0] + b[0]).abs() < 1e-9 && (a[1] + b[1]).abs() < 1e-9, "{fel:?}");
                // Împreună, fără decalaj: toate la fel.
                assert_eq!(fel.forma(Mod::Impreuna, t, 0.0, 0, 4), fel.forma(Mod::Impreuna, t, 0.0, 3, 4));
            }
            let (a, b) = (Fel::Foarfeca.forma(Mod::Impreuna, t, 0.0, 0, 2), Fel::Foarfeca.forma(Mod::Impreuna, t, 0.0, 1, 2));
            assert!((a[0] + b[0]).abs() < 1e-9);
        }
        // Spre centru: cei din margini bat spre mijloc și nu se mișcă.
        let st = Fel::SpreCentru.forma(Mod::Impreuna, 0.3, 0.0, 0, 4);
        assert_eq!((st, Fel::SpreCentru.forma(Mod::Impreuna, 7.9, 0.0, 0, 4)), ([1.0, 0.0], [1.0, 0.0]));
        assert_eq!(Fel::SpreCentru.forma(Mod::Impreuna, 0.3, 0.0, 3, 4), [-1.0, 0.0]);
    }

    #[test]
    fn fiecare_miscare_isi_tine_minte_reglajele() {
        let mut m = motor();
        let (val, opt, cerc) = (Fel::Val.cheie(), Fel::Opt.cheie(), Fel::Cerc.cheie());
        let mut x = fa(Fel::Val, true, 33.0, 12.0, 0.5, Mod::Haotic);
        x.fel = cerc.clone();
        m.misca(x.clone());
        assert_eq!((m.stare().miscare.reglaje[&val].viteza, m.stare().miscare.reglaje[&val].mod_), (33.0, Mod::Haotic));
        // Fără reglaje = înapoi la valorile inițiale; valorile stricate se corectează.
        x.reglaje.remove(&val);
        x.reglaje.get_mut(&opt).unwrap().viteza = f64::NAN;
        x.reglaje.get_mut(&cerc).unwrap().marime = 900.0;
        x.fel = "nu-exista".into();
        m.misca(x);
        let s = &m.stare().miscare;
        assert_eq!((s.reglaje[&val].viteza, s.reglaje[&opt].viteza, s.reglaje[&cerc].marime, s.fel.as_str()), (2.5, 3.5, 60.0, "cerc"));
    }

    fn importata() -> Importata {
        let drum = |d: f64| vec![
            Punct { loc: [-20.0 + d, 0.0], drum: 1.0, sta: 0.0 },
            Punct { loc: [20.0 + d, 0.0], drum: 1.0, sta: 1.0 },
        ];
        Importata { nume: "Proba".into(), centru: [10.0, 100.0], raza: [25.0, 10.0], drumuri: vec![drum(0.0), drum(5.0)] }
    }

    #[test]
    fn miscarea_importata_merge_exact_pe_drumul_ei() {
        let mut m = motor();
        m.pune_importate(vec![importata()]);
        assert_eq!(m.stare().importate[0].durata, 3.0);
        let cheie = format!("{IMPORT}Proba");
        let r = m.stare().miscare.reglaje[&cheie].clone();
        assert!((r.viteza - 20.0).abs() < 1e-9 && r.marime == 100.0, "o tură în 3 secunde, la mărimea originală");
        m.aplica(&[0, 1, 2, 3], &Schimbare { lateral: Some(10.0), inaltime: Some(100.0), ..Default::default() });
        m.misca(Miscare { pornita: true, fel: cheie, ..m.stare().miscare.clone() });
        asteapta(&mut m, 9.0);
        // Faza e în ture; o tură = 3 secunde. Ajunge în al doilea punct la 2 secunde și stă acolo o secundă.
        m.faza = 2.0 / 3.0 + 0.1;
        let (l0, h0) = m.directie(0);
        let (l1, _) = m.directie(1);
        assert!((l0 - 30.0).abs() < 1e-3 && (h0 - 100.0).abs() < 1e-3 && (l1 - 35.0).abs() < 1e-3, "{l0} {h0} {l1}");
        // Al treilea beam folosește iar drumul primului.
        assert!((m.directie(2).0 - 30.0).abs() < 1e-3);
        // Un import nou le înlocuiește; mișcarea dispărută se oprește pe un cerc.
        m.pune_importate(vec![]);
        assert_eq!(m.stare().miscare.fel, "cerc");
    }

    #[test]
    fn miscarile_clasice_sunt_in_program_si_pornesc_de_pe_ring() {
        let mut m = motor();
        assert_eq!(m.stare().importate.len(), 21);
        // Fiecare se face în jurul locului unde stau beam-urile: implicit, jos pe ring.
        for x in clasice() {
            assert!(x.drumuri.len() == 4 && x.durata() > 1.0, "{}", x.nume);
            m.misca(Miscare { pornita: true, fel: format!("{IMPORT}{}", x.nume), ..m.stare().miscare.clone() });
            asteapta(&mut m, 6.0);
            // Mijlocul figurii rămâne jos, iar beam-urile nu urcă peste orizontală.
            assert!((0..4).all(|i| (m.centre[i][1] - 45.0).abs() < 1.0), "{}: {:?}", x.nume, m.centre);
            assert!((0..4).all(|i| m.directie(i).1 < 95.0), "{}", x.nume);
            assert_eq!((m.stare().aparate[0].lateral, m.stare().aparate[0].inaltime), (0.0, 45.0));
        }
    }

    #[test]
    fn resetarea_aduce_toate_beamurile_la_pornire() {
        let mut m = motor();
        m.misca(cerc(true, 10.0, 30.0, 0.25));
        m.aplica(&[0], &Schimbare { lateral: Some(-70.0), inaltime: Some(120.0), ..Default::default() });
        m.aplica(&[3], &Schimbare { lateral: Some(50.0), ..Default::default() });
        asteapta(&mut m, 2.0);
        m.reseteaza_pozitiile();
        asteapta(&mut m, 8.0);
        assert!(!m.stare().miscare.pornita);
        for i in 0..4 {
            let (l, h) = m.directie(i);
            assert!(l.abs() < 0.01 && (h - 45.0).abs() < 0.01, "{i}: {l} {h}");
        }
    }

    #[test]
    fn momentele_initiale_pornesc_tot() {
        let mut m = motor();
        let nume: Vec<_> = m.stare().momente.iter().map(|x| x.nume.clone()).collect();
        assert_eq!(nume, ["Primul dans", "Intrarea mirilor", "Dans lent / Blues", "Club", "Manele", "Hora / Populară", "Disco / Retro", "Rock", "Masă", "Ursitoare", "Tort"]);
        // Ce nu ține de moment rămâne cum l-a lăsat omul.
        let fascicul = Schimbare { intensitate: Some(0.6), gobo: Some(3), prisma: Some(true), frost: Some(true), focus: Some(0.2), ..Default::default() };
        m.aplica(&[0, 1, 2, 3], &fascicul);
        let lumini = crate::JocLumini { pornit: true, ..Default::default() };
        m.joaca(Jocuri { lumini: lumini.clone(), ..m.stare().jocuri.clone() });
        for i in 0..nume.len() {
            let x = m.stare().momente[i].clone();
            m.alege_moment(i);
            let s = m.stare();
            assert_eq!(s.moment, Some(i));
            assert!(s.miscare.pornita && Some(&s.miscare.fel) == x.miscare.as_ref(), "{}", x.nume);
            assert!(Forma::din(&s.miscare.fel, &m.importate).is_some(), "{}: mișcarea există", x.nume);
            assert!(x.variante.iter().all(|v| Forma::din(v, &m.importate).is_some()), "{}: variantele există", x.nume);
            assert_eq!(s.jocuri.culori.culori, x.culori.culori, "{}", x.nume);
            assert!(s.aparate.iter().all(|a| (a.intensitate, a.gobo, a.prisma, a.frost, a.focus) == (0.6, 3, true, true, 0.2)), "{}", x.nume);
            assert_eq!(s.jocuri.lumini, lumini, "{}", x.nume);
            if !x.culori.pornit {
                assert!(s.aparate.iter().all(|a| a.culoare == x.culoare), "{}", x.nume);
            }
        }
        // Primul dans e mereu alb și aproape de mijloc; la blues, roz și crem.
        let x = &m.stare().momente;
        assert!(!x[0].culori.pornit && x[0].culoare == 0 && x[0].variante.len() == 1);
        assert_eq!(x[0].reglaje.as_ref().map(|r| r.marime), Some(50.0));
        assert_eq!(x[0].miscare.as_deref(), Some("import:Ring lent"));
        assert_eq!(x[2].culori.culori, [14, 8]);
    }

    #[test]
    fn momentele_neschimbate_se_iau_din_versiunea_noua() {
        let mut m = motor();
        // Neatinse deloc: noua ordine, iar momentul pornit rămâne același, oriunde ar fi ajuns.
        let mut inversate = m.stare().momente.clone();
        inversate.reverse();
        m.pune_momente(inversate, Some(0), false);
        assert_eq!((m.stare().momente[0].nume.as_str(), m.stare().moment), ("Primul dans", Some(10)));
        let mut vechi = m.stare().momente.clone();
        vechi[0].culori.pornit = true;
        vechi[1].culori.culori = vec![5, 3];
        vechi[1].modificat = true;
        m.pune_momente(vechi, Some(1), false);
        let x = &m.stare().momente;
        assert!(!x[0].culori.pornit, "cel neschimbat e corectat");
        assert_eq!(x[1].culori.culori, [5, 3], "cel salvat de utilizator rămâne");
        assert_eq!(m.stare().moment, Some(1));
        m.redenumeste_moment(2, "Disco");
        assert!(m.stare().momente[2].modificat);
    }

    #[test]
    fn momentul_se_salveaza_si_se_redenumeste() {
        let mut m = motor();
        m.misca(fa(Fel::Stea, true, 9.0, 33.0, 0.1, Mod::Oglinda));
        m.aplica(&[1], &Schimbare { culoare: Some(3), gobo: Some(4), ..Default::default() });
        assert_eq!(m.salveaza_moment(Some(3), 1), Some(3));
        let x = &m.stare().momente[3];
        assert_eq!((x.nume.as_str(), x.miscare.as_deref(), x.culoare), ("Club", Some("stea"), 3));
        assert_eq!(x.variante[0], "stea", "mișcarea nouă e prima variantă");
        assert_eq!(x.reglaje.as_ref().map(|r| (r.viteza, r.mod_)), Some((9.0, Mod::Oglinda)));
        // Unul nou se adaugă la sfârșit.
        assert_eq!(m.salveaza_moment(None, 0), Some(11));
        m.redenumeste_moment(11, "  Botez  ");
        m.redenumeste_moment(11, "   ");
        assert_eq!(m.stare().momente[11].nume, "Botez");
        assert!(m.stare().momente_proprii);
        // Pornit din nou, face exact ce s-a salvat.
        m.misca(cerc(true, 2.0, 10.0, 0.0));
        m.alege_moment(3);
        assert_eq!(m.stare().miscare.reglaje["stea"].viteza, 9.0);
        // Gobo-ul nu ține de moment: rămâne cel de acum.
        assert_eq!((m.stare().aparate[1].gobo, m.stare().aparate[3].gobo), (4, 0));
    }

    #[test]
    fn momentele_se_sterg_se_muta_si_isi_aleg_variantele() {
        let mut m = motor();
        m.alege_moment(3); // Club
        // Ștergerea și „Anulează”.
        let tort = m.sterge_moment(10).unwrap();
        assert_eq!((tort.nume.as_str(), m.stare().momente.len(), m.stare().moment), ("Tort", 10, Some(3)));
        let blues = m.sterge_moment(2).unwrap();
        assert_eq!(m.stare().moment, Some(2), "Club a urcat un loc");
        m.insereaza_moment(2, blues);
        assert_eq!((m.stare().momente[2].nume.as_str(), m.stare().moment), ("Dans lent / Blues", Some(3)));
        // Mutarea: momentul pornit merge cu el, celelalte se dau un loc.
        m.muta_moment(3, 0);
        assert_eq!((m.stare().momente[0].nume.as_str(), m.stare().moment), ("Club", Some(0)));
        m.muta_moment(1, 4);
        assert_eq!(m.stare().momente[4].nume, "Primul dans");
        assert_eq!(m.stare().moment, Some(0));
        // Variantele: cea a momentului rămâne prima; ce nu există se ignoră.
        m.pune_variante(0, vec!["stea".into(), "nu-exista".into(), "tot_ringul".into(), "cerc".into()]);
        assert_eq!(m.stare().momente[0].variante, ["tot_ringul", "stea", "cerc"]);
        assert!(m.stare().momente[0].modificat);
        // Scoasă, mișcarea momentului e înlocuită de următoarea; ultima nu se poate scoate.
        m.pune_variante(0, vec!["stea".into(), "cerc".into()]);
        assert_eq!((m.stare().momente[0].miscare.as_deref(), m.stare().momente[0].variante.len()), (Some("stea"), 2));
        assert_eq!(m.stare().miscare.fel, "stea", "momentul pornit trece pe loc pe noua mișcare");
        m.pune_variante(0, vec![]);
        assert_eq!(m.stare().momente[0].miscare.as_deref(), Some("stea"));
        // Culorile momentului pornit se schimbă și pe lumini, fără să umble la mișcare.
        let joc = crate::JocCulori { pornit: true, culori: vec![1, 3], ..Default::default() };
        m.pune_culori_moment(0, joc.clone(), 2);
        assert_eq!((m.stare().momente[0].culori.culori.clone(), m.stare().momente[0].culoare), (vec![1, 3], 2));
        assert_eq!((m.stare().jocuri.culori.culori.clone(), m.stare().miscare.fel.as_str()), (vec![1, 3], "stea"));
        m.pune_culori_moment(1, crate::JocCulori::default(), 5);
        assert_eq!((m.stare().momente[1].culoare, m.stare().jocuri.culori.culori.clone()), (5, vec![1, 3]), "alt moment nu atinge luminile");
        // După repornire rămâne lista utilizatorului, cu ordinea ei, chiar dacă momentele nu au fost schimbate.
        let (lista, activ) = (m.stare().momente.clone(), m.stare().moment);
        let mut alt = motor();
        alt.pune_momente(lista.clone(), activ, true);
        assert_eq!(alt.stare().momente.iter().map(|x| &x.nume).collect::<Vec<_>>(), lista.iter().map(|x| &x.nume).collect::<Vec<_>>());
    }

    #[test]
    fn lasat_singur_variaza_rar() {
        let mut m = motor();
        m.alege_moment(2);
        let variante = m.stare().momente[2].variante.clone();
        asteapta(&mut m, LASAT_SINGUR + VARIANTA - 5.0);
        assert_eq!(m.stare().miscare.fel, variante[0], "nu schimbă cât e cineva în preajmă");
        asteapta(&mut m, 10.0);
        assert_eq!(m.stare().miscare.fel, variante[1]);
        // O atingere oprește variația.
        m.joaca(m.stare().jocuri.clone());
        asteapta(&mut m, VARIANTA + 10.0);
        assert_eq!(m.stare().miscare.fel, variante[1]);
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
            culori: JocCulori { pornit: true, fel, culori: vec![1, 5, 2], viteza: 60.0, ..Default::default() },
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
    fn calibrarea_reaseaza_culorile_si_le_pastreaza_dupa_nume() {
        let mut m = motor();
        let nume = |m: &Motor, i: usize| m.profil().culori[i].nume.clone();
        let rosu = m.profil().culori.iter().position(|c| c.nume == "Roșu").unwrap();
        m.aplica(&[0], &Schimbare { culoare: Some(rosu), ..Default::default() });
        // Pe roata reală: Alb la 1, Roșu la 50, Galben la 20; restul lipsesc.
        let mut v = vec![None; m.profil().culori.len()];
        v[0] = Some(1);
        v[rosu] = Some(50);
        v[2] = Some(20);
        m.calibreaza_culori(&v).unwrap();
        assert_eq!((nume(&m, 0), nume(&m, 1), nume(&m, 2)), ("Alb".into(), "Galben".into(), "Roșu".into()));
        assert_eq!(m.profil().culori.len(), 3);
        assert_eq!(nume(&m, m.stare().aparate[0].culoare), "Roșu", "beam-ul rămâne pe roșu");
        m.pas(DT);
        assert_eq!(m.cadru()[0], 50, "se trimite exact valoarea găsită");
        assert_eq!(mijloc(m.profil().culori[0].interval), 1);
        for x in &m.stare().momente { assert!(x.culoare < 3 && x.culori.culori.iter().all(|&c| c < 3), "{} {} {:?}", x.nume, x.culoare, x.culori.culori); }
        assert!(m.calibreaza_culori(&[Some(10), Some(11)]).is_err(), "valori prea apropiate");
        m.culori_din_manual();
        assert_eq!(m.profil().culori.len(), 15);
        assert_eq!(nume(&m, m.stare().aparate[0].culoare), "Roșu");
    }

    #[test]
    fn strobo_lent_e_facut_de_aplicatie() {
        let mut m = motor();
        let mut j = m.stare().jocuri.clone();
        j.strobo = 0.0;
        m.joaca(j.clone());
        m.fixeaza(Some(Efect::Strobo));
        // O clipire pe secundă: aprins cam 0,3 s, apoi stins.
        let mut aprins = 0;
        for _ in 0..40 {
            m.pas(DT);
            if m.cadru()[1] >= 252 {
                aprins += 1;
            }
        }
        assert!((10..=14).contains(&aprins), "{aprins} cadre aprinse din 40");
        j.strobo = 0.75;
        m.joaca(j);
        m.pas(DT);
        assert_eq!(m.cadru()[1], intre(m.profil().shutter.strobo, 0.5), "a doua jumătate: stroboscopul beam-ului");
    }

    #[test]
    fn pozitiile_fixe_opresc_miscarea() {
        let mut m = motor();
        m.misca(cerc(true, 20.0, 30.0, 0.0));
        m.pozitie_fixa(4);
        assert!(!m.stare().miscare.pornita);
        let a = &m.stare().aparate;
        assert_eq!((a[0].lateral, a[0].inaltime, a[3].lateral), (53.8, 117.4, -54.9));
        assert!(!a[0].frost);
        m.pozitie_fixa(7);
        assert!(m.stare().aparate.iter().all(|a| a.frost && a.inaltime == 73.8), "lumina pe ring, cu difuz");
        // Cu două beam-uri: primul și ultimul loc din rând.
        let mut e = m.stare().eveniment.clone();
        e.active = 2;
        m.pune_eveniment(e);
        m.pozitie_fixa(0);
        let a = &m.stare().aparate;
        assert_eq!((a[0].lateral, a[1].lateral), (10.1, -10.1));
        m.pozitie_fixa(99);
    }

    #[test]
    fn efect_pornit_cu_clic_ramane_si_tasta_trece_peste_el() {
        let mut m = motor();
        m.aplica(&[0, 1, 2, 3], &Schimbare { culoare: Some(3), ..Default::default() });
        let inainte = m.cadru();
        m.fixeaza(Some(Efect::Alb));
        asteapta(&mut m, 5.0);
        assert_eq!((m.cadru()[0], m.cadru()[2]), (2, 255), "strobo alb, fără să mai confirme fereastra");
        // Tasta ținută trece peste; când îi dai drumul, revine efectul pornit cu clic.
        m.tine(true, false, false);
        assert_eq!(m.cadru()[0], 32);
        m.tine(false, false, false);
        assert_eq!(m.cadru()[0], 2);
        // Alt efect îl înlocuiește; al doilea clic (None) îl oprește.
        m.fixeaza(Some(Efect::Strobo));
        assert_eq!(m.cadru()[0], 32);
        assert!((4..=207).contains(&m.cadru()[1]));
        m.fixeaza(None);
        assert_eq!(m.cadru(), inainte);
        m.fixeaza(Some(Efect::Blitz));
        m.stinge(true);
        m.stinge(false);
        assert_eq!(m.stare().fixat, None, "blackout oprește efectele");
    }

    #[test]
    fn secventa_merge_singura_pe_tempo_si_se_opreste() {
        let mut m = motor();
        m.aplica(&[0, 1, 2, 3], &Schimbare { culoare: Some(3), ..Default::default() });
        let inainte = m.cadru();
        m.pune_tempo(120.0);
        // „Refren”: Blitz 4 măsuri, Strobo alb 8, Strobo 4 = 64 de bătăi = 32 de secunde la 120.
        m.porneste_secventa(0);
        m.pas(DT);
        assert_eq!(m.rulare().map(|r| r.pas), Some(0));
        assert_eq!(m.cadru()[1 + 16], 0, "blitz: a doua pereche stinsă la început");
        asteapta(&mut m, 9.0);
        assert_eq!(m.rulare().map(|r| r.pas), Some(1));
        assert_eq!(m.cadru()[0], 2, "strobo alb");
        asteapta(&mut m, 16.0);
        assert_eq!(m.rulare().map(|r| r.pas), Some(2));
        assert_eq!(m.cadru()[0], 32, "strobo clasic, culoarea rămâne");
        asteapta(&mut m, 7.5);
        assert_eq!(m.rulare(), None, "s-a terminat singură");
        assert_eq!(m.cadru(), inainte);
        // A doua apăsare o oprește; un clic pe un efect o înlocuiește.
        m.porneste_secventa(2);
        assert!(m.rulare().is_some());
        m.porneste_secventa(2);
        assert_eq!(m.rulare(), None);
        m.porneste_secventa(1);
        m.fixeaza(Some(Efect::Strobo));
        assert_eq!(m.rulare(), None);
    }

    #[test]
    fn blitz_pe_tempo_schimba_perechea_pe_fiecare_bataie() {
        let mut m = motor();
        m.pune_tempo(120.0);
        m.fixeaza(Some(Efect::BlitzTempo));
        let aprinse = |m: &Motor| [0, 16, 32, 48].map(|b| m.cadru()[b + 2] > 0);
        m.pas(0.05);
        assert_eq!(aprinse(&m), [true, false, true, false]);
        asteapta(&mut m, 0.3);
        assert_eq!(aprinse(&m), [false; 4], "stinse în a doua jumătate a bătăii");
        asteapta(&mut m, 0.25);
        assert_eq!(aprinse(&m), [false, true, false, true]);
    }

    #[test]
    fn secventele_se_editeaza_si_se_pastreaza() {
        let mut m = motor();
        m.pune_secventa(1, vec![PasEfect { efect: Efect::Strobo, masuri: 3 }, PasEfect { efect: Efect::Blitz, masuri: 99 }]);
        assert_eq!(m.stare().secvente[1].pasi.iter().map(|p| p.masuri).collect::<Vec<_>>(), [2, 16]);
        m.pune_secventa(1, vec![]);
        assert_eq!(m.stare().secvente[1].pasi.len(), 2, "o secvență fără pași nu se poate");
        let salvate = m.stare().secvente.clone();
        let mut n = motor();
        n.pune_secvente(salvate);
        assert_eq!(n.stare().secvente, m.stare().secvente);
        assert_eq!(n.stare().secvente[0], efecte::initiale()[0], "cea neatinsă vine din versiunea nouă");
    }

    #[test]
    fn strobo_si_blitz_tin_cat_sunt_apasate() {
        let mut m = motor();
        m.aplica(&[0, 1, 2, 3], &Schimbare { intensitate: Some(0.2), ..Default::default() });
        m.aplica(&[0, 1, 2, 3], &Schimbare { culoare: Some(3), ..Default::default() });
        let inainte = m.cadru();
        let lumini = |m: &Motor| [0, 16, 32, 48].map(|b| (m.cadru()[b + 1], m.cadru()[b + 2]));
        m.tine(true, false, false);
        assert!(lumini(&m).iter().all(|&(s, d)| (4..=207).contains(&s) && d == 255), "strobo pe toate odată");
        assert_eq!(m.cadru()[0], 32, "culoarea rămâne");
        m.tine(false, true, false);
        assert_eq!(m.cadru()[0], 2, "strobo alb");
        m.tine(false, false, false);
        assert_eq!(m.cadru(), inainte, "revine exact ce era");
        // Blitzul: câte o pereche pe rând, cu strobo rapid.
        m.tine(true, false, true);
        let a = lumini(&m);
        assert!(a[0].1 == 255 && a[2].1 == 255 && a[1].1 == 0 && a[3].1 == 0, "{a:?}");
        assert!((180..=207).contains(&a[0].0));
        let mut vazut = false;
        for _ in 0..12 {
            m.pas(DT);
            m.tine(true, false, true);
            let b = lumini(&m);
            if b[1].1 > 0 {
                assert!(b[0].1 == 0 && b[2].1 == 0 && b[3].1 > 0);
                vazut = true;
            }
        }
        assert!(vazut, "a doua pereche se aprinde și ea");
        m.tine(false, false, false);
        assert_eq!(m.cadru(), inainte);
        // Fereastra blocată nu lasă stroboscopul pornit.
        m.tine(true, true, true);
        asteapta(&mut m, 1.6);
        assert_eq!(m.cadru(), inainte);
        m.tine(true, false, true);
        m.stinge(true);
        assert!(lumini(&m).iter().all(|&x| x == (0, 0)), "Stinge tot e mai tare");
    }

    #[test]
    fn culori_pe_jumatate_roata_si_trecere_lina() {
        use crate::{FelCulori, JocCulori};
        let mut m = motor();
        let mut joc = JocCulori { pornit: true, pe_jumatati: true, jumatati: vec![0, 4], viteza: 60.0, ..Default::default() };
        m.joaca(Jocuri { culori: joc.clone(), ..Default::default() });
        assert_eq!(m.cadru()[0], 7, "între alb (0–4) și roșu (10–14)");
        joc.fel = FelCulori::Roata;
        m.joaca(Jocuri { culori: joc.clone(), ..Default::default() });
        assert!((200..=255).contains(&m.cadru()[0]));
        // Trecerea lină: întuneric în clipa schimbării, lumină plină la mijlocul pasului.
        joc = JocCulori { pornit: true, lin: true, viteza: 30.0, ..Default::default() };
        m.joaca(Jocuri { culori: joc, ..Default::default() });
        assert_eq!(m.cadru()[2], 0);
        asteapta(&mut m, 1.0);
        assert_eq!(m.cadru()[2], 255);
        asteapta(&mut m, 0.99);
        assert!(m.cadru()[2] < 30);
    }

    #[test]
    fn gobo_si_prisma() {
        let mut m = motor();
        m.aplica(&[0], &Schimbare { gobo: Some(2), prisma: Some(true), rotire: Some(-1.0), frost: Some(true), ..Default::default() });
        let c = m.cadru();
        assert_eq!((c[3], c[4], c[5], c[7], c[8]), (12, 191, 128, 191, 128));
        m.aplica(&[0], &Schimbare { tremurat: Some(true), rotire: Some(1.0), gobo: Some(99), ..Default::default() });
        assert_eq!((m.cadru()[3], m.cadru()[5]), (178, 255));
        m.aplica(&[0], &Schimbare { gobo: Some(0), prisma: Some(false), frost: Some(false), ..Default::default() });
        assert_eq!((m.cadru()[3], m.cadru()[4], m.cadru()[5], m.cadru()[7]), (2, 0, 0, 0));
        // Focusul ajunge pe canalul 9 pe toată plaja, de la 0 la 255.
        for (f, v) in [(0.0, 0), (0.37, 94), (1.0, 255)] {
            m.aplica(&[0], &Schimbare { focus: Some(f), ..Default::default() });
            assert_eq!(m.cadru()[8], v);
        }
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
        // Beam-urile se întorc întâi la loc, abia apoi se aprind.
        m.pas(1.0);
        assert_eq!((m.cadru()[1], m.cadru()[2]), (253, 255));
    }

    #[test]
    fn blackoutul_pune_totul_pe_pauza() {
        let mut m = motor();
        m.misca(cerc(true, 6.0, 30.0, 0.1));
        for _ in 0..200 {
            m.pas(1.0 / 40.0);
        }
        let inainte = m.directie(1);
        m.stinge(true);
        // Beam-ul stă drept în jos, iar mișcarea nu merge mai departe.
        let parcat = m.stare().eveniment.montaje[1].fizic(&m.profil, 0.0, 0.0);
        let h = m.profil.harta.clone();
        let pan = |c: &Cadru| (c[16 + h.pan - 1] as f64 * 256.0 + c[16 + h.pan_fin - 1] as f64) / 65535.0 * m.profil.pan_grade;
        let c = m.cadru();
        assert!((pan(&c) - parcat.0).abs() < 0.1);
        for _ in 0..80 {
            m.pas(1.0 / 40.0);
        }
        m.stinge(false);
        let acum = m.directie(1);
        assert!((acum.0 - inainte.0).abs() < 0.05 && (acum.1 - inainte.1).abs() < 0.05, "continuă de unde a rămas");
        assert_eq!(m.cadru()[16 + h.dimmer - 1], 0, "încă stins cât se întoarce");
        for _ in 0..40 {
            m.pas(1.0 / 40.0);
        }
        assert!(m.cadru()[16 + h.dimmer - 1] > 0, "aprins după ce a ajuns");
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

    #[test]
    fn opt_beamuri_cu_adrese_alese_din_aplicatie() {
        let adrese: Vec<usize> = (0..8).map(|i| 1 + 16 * i).collect();
        let mut m = Motor::nou(motor().profil, &adrese).unwrap();
        // Pornește cu 4 folosite; beam-urile 5–8 nu primesc nimic.
        assert_eq!((m.stare().aparate.len(), m.stare().eveniment.active), (8, 4));
        let dimmer = m.profil.harta.dimmer;
        assert!(m.cadru()[64 + dimmer - 1] == 0);
        let mut e = m.stare().eveniment.clone();
        e.active = 6;
        m.pune_eveniment(e);
        m.pas(DT);
        assert!(m.cadru()[64 + dimmer - 1] > 0, "beam-ul 5 e folosit acum");

        // Beam 2 mutat pe 10: calcă peste beam 1, deci nu primește nimic; beam 1 merge mai departe.
        let mut noi = adrese.clone();
        noi[1] = 10;
        m.pune_adresele(&noi);
        assert!(m.suprapus(1) && !m.suprapus(0) && !m.suprapus(2));
        let c = m.cadru();
        assert!(c[dimmer - 1] > 0);
        assert!(c[16..25].iter().all(|&v| v == 0), "canalele lui beam 2 de după beam 1 rămân goale");
        // Pe 200 e liber: primește din nou.
        noi[1] = 200;
        m.pune_adresele(&noi);
        assert!(!m.suprapus(1) && m.cadru()[199 + dimmer - 1] > 0);
        // O adresă prea mare se aduce în cele 512 canale.
        noi[7] = 600;
        m.pune_adresele(&noi);
        assert_eq!(m.stare().aparate[7].adresa, 513 - m.profil.canale);
    }

    #[test]
    fn beamurile_adaugate_fac_ce_fac_celelalte() {
        let adrese: Vec<usize> = (0..8).map(|i| 1 + 16 * i).collect();
        let mut m = Motor::nou(motor().profil, &adrese).unwrap();
        let toate: Vec<usize> = (0..4).collect();
        m.aplica(&toate, &Schimbare { culoare: Some(3), gobo: Some(5), prisma: Some(true), rotire: Some(0.4), frost: Some(true), focus: Some(0.8), lateral: Some(20.0), ..Default::default() });
        let mut e = m.stare().eveniment.clone();
        e.active = 6;
        m.pune_eveniment(e);
        let a = &m.stare().aparate;
        for i in 4..6 {
            assert_eq!(StareAparat { adresa: a[0].adresa, ..a[i].clone() }, a[0], "beam {}", i + 1);
            assert_eq!((a[i].adresa, m.centre[i]), (adrese[i], m.centre[0]));
        }
        // Cele încă nefolosite nu se ating.
        assert!(!a[6].prisma);
    }

    #[test]
    fn locul_din_rand_conteaza_nu_numarul_beamului() {
        // Beam-urile 1 și 4 schimbate între ele pe schelă: fiecare face ce făcea celălalt.
        let mut a = motor();
        let mut b = motor();
        b.pune_locuri(vec![3, 1, 2, 0]);
        a.misca(fa(Fel::Cerc, true, 6.0, 30.0, 0.25, Mod::Alternativ));
        b.misca(fa(Fel::Cerc, true, 6.0, 30.0, 0.25, Mod::Alternativ));
        asteapta(&mut a, 3.0);
        asteapta(&mut b, 3.0);
        let (x, y) = (a.directie(0), b.directie(3));
        assert!((x.0 - y.0).abs() < 1e-6 && (x.1 - y.1).abs() < 1e-6, "{x:?} {y:?}");
        b.pozitie_fixa(4);
        assert_eq!((b.stare().aparate[3].lateral, b.stare().aparate[0].lateral), (POZITII_FIXE[4].1[0][0], POZITII_FIXE[4].1[3][0]));
        // Ce nu e o permutare se ignoră.
        b.pune_locuri(vec![0, 0, 1, 2]);
        assert_eq!(b.locuri, vec![3, 1, 2, 0]);
    }

    #[test]
    fn gaseste_il_clipeste_doar_beamul_cautat() {
        let mut m = motor();
        let (d, c) = (m.profil.harta.dimmer - 1, m.profil.harta.culoare - 1);
        m.aplica(&[2], &Schimbare { culoare: Some(3), ..Default::default() });
        m.gaseste(2);
        let mut aprins = 0;
        for _ in 0..(2.9 / DT) as usize {
            m.pas(DT);
            let x = m.cadru();
            assert!([0, 1, 3].iter().all(|&i| x[16 * i + d] == 0), "celelalte stau stinse");
            assert_eq!(x[32 + c], mijloc(m.profil.culori[0].interval), "alb");
            aprins += (x[32 + d] == 255) as usize;
        }
        assert!(aprins > 30 && aprins < 90, "clipește, nu stă aprins: {aprins}");
        for _ in 0..10 {
            m.pas(DT);
        }
        let x = m.cadru();
        assert!(x[d] > 0 && x[32 + d] > 0, "după 3 secunde, totul revine");
        assert_eq!(x[32 + c], mijloc(m.profil.culori[3].interval));
        m.gaseste(6);
        assert!(m.gasit.is_none(), "doar beam-urile folosite azi");
    }

    #[test]
    fn miscarile_clasice_pe_sase_beamuri_merg_dupa_locul_din_rand() {
        let drum = |x: f64| vec![Punct { loc: [x, 0.0], drum: 1.0, sta: 0.0 }, Punct { loc: [-x, 0.0], drum: 1.0, sta: 0.0 }];
        let x = Importata { nume: "P".into(), centru: [0.0, 90.0], raza: [10.0, 10.0], drumuri: (1..=4).map(|k| drum(k as f64)).collect() };
        // Până la 4, fiecare are drumul lui, ca în original.
        assert_eq!(x.forma(0.1, 1, 4), x.forma(0.1, 1, 2));
        // La 6: marginile ca marginile, cele din mijloc ca mijlocul.
        let la6: Vec<_> = (0..6).map(|i| x.forma(0.1, i, 6)).collect();
        let la4: Vec<_> = (0..4).map(|i| x.forma(0.1, i, 4)).collect();
        assert_eq!([la6[0], la6[1], la6[2], la6[3], la6[4], la6[5]], [la4[0], la4[1], la4[1], la4[2], la4[2], la4[3]]);
    }

    fn cu_montaj(f: impl Fn(&mut Eveniment)) -> Motor {
        let mut m = motor();
        let mut e = m.stare().eveniment.clone();
        f(&mut e);
        m.pune_eveniment(e);
        m
    }

    #[test]
    fn washul_trece_lin_prin_culorile_beamurilor() {
        use crate::jocuri::JocCulori;
        let mut m = motor();
        let p = m.profil.clone();
        let culoare = |k: usize| din_hex(&p.culori[k].hex);
        // Curcubeu: între două culori ale roții, wash-ul arată amestecul lor, nu sare.
        let (a, b) = (mijloc(p.culori[1].interval), mijloc(p.culori[2].interval));
        let la_mijloc = pe_roata(&p, ((a as u16 + b as u16) / 2) as u8);
        assert!(la_mijloc != culoare(1) && la_mijloc != culoare(2), "{la_mijloc:?}");
        assert_eq!(pe_roata(&p, a), culoare(1));
        // Toate culorile, lent: culoarea se schimbă puțin câte puțin, iar la viteza mică o tură e lungă.
        assert!((tura_roata(1.0) - 90.0).abs() < 1e-9 && (tura_roata(180.0) - 6.0).abs() < 1e-9);
        let mut j = m.stare().jocuri.clone();
        j.culori = JocCulori { pornit: true, fel: FelCulori::Roata, viteza: 1.0, ..Default::default() };
        m.joaca(j.clone());
        asteapta(&mut m, 4.0);
        let inainte = m.culoare_beam(0);
        m.pas(DT);
        let dupa = m.culoare_beam(0);
        let salt = inainte.iter().zip(&dupa).map(|(x, y)| x.abs_diff(*y)).max().unwrap();
        assert!(salt <= 3, "{inainte:?} {dupa:?}");
        asteapta(&mut m, 10.0);
        assert_ne!(m.culoare_beam(0), inainte);
        // Trecere lină: chiar la schimbare, wash-ul e între cele două culori, nu stins.
        j.culori = JocCulori { pornit: true, fel: FelCulori::Toate, culori: vec![1, 5], lin: true, viteza: 30.0, ..Default::default() };
        m.joaca(j);
        m.pas_culori = 1.0 - 1e-6;
        let schimbare = m.culoare_beam(0);
        assert!(schimbare != culoare(1) && schimbare != culoare(5), "{schimbare:?}");
        m.pas_culori = 0.5;
        // La mijlocul pasului, culoarea e întreagă.
        assert_eq!(m.culoare_beam(0), culoare(1));
    }

    #[test]
    fn bpm_scris_de_mana_schimba_viteza_fara_sa_mute_bataia() {
        let mut m = motor();
        asteapta(&mut m, 0.3);
        let inainte = m.batai;
        m.schimba_tempo(100.0);
        assert_eq!((m.tempo, m.batai), (100.0, inainte));
        asteapta(&mut m, 1.2);
        assert!((m.batai - inainte - 2.0).abs() < 0.05, "{}", m.batai - inainte);
        m.schimba_tempo(900.0);
        assert_eq!(m.tempo, 100.0);
    }

    #[test]
    fn pulsatia_tinuta_pulseaza_pe_batai_si_se_opreste_singura() {
        let mut m = motor();
        let d = m.profil.harta.dimmer - 1;
        m.tine_pulsatie(true);
        let mut valori = Vec::new();
        // O bătaie la tempoul implicit, cu fereastra confirmând.
        for _ in 0..(60.0 / TEMPO_IMPLICIT / DT) as usize {
            m.pas(DT);
            valori.push(m.cadru()[d]);
        }
        let (min, max) = (*valori.iter().min().unwrap(), *valori.iter().max().unwrap());
        assert!(max >= 240 && min <= 40 && min >= 15, "{min} {max}");
        // Fără confirmare, se oprește singură; apoi lumina e plină din nou.
        asteapta(&mut m, 2.0);
        assert_eq!(m.cadru()[d], 255);
        // Pornită cu clic, merge până la al doilea clic.
        m.fixeaza(Some(Efect::Pulsatie));
        asteapta(&mut m, 3.0);
        assert_eq!(m.efect_acum(), Some(Efect::Pulsatie));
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
