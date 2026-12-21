//! Momentele: butoane care schimbă tot deodată (Primul dans, Club, Manele...).
//! Un moment ține minte mișcarea, jocurile de culori și de lumini și cum arată fasciculul,
//! dar nu și locul în care bat beam-urile: acela depinde de sală.

use crate::jocuri::{FelCulori, FelLumini, JocCulori, JocLumini};
use crate::miscare::{Fel, Importata, Mod, Reglaje, IMPORT};
use crate::motor::{Schimbare, StareAparat};
use crate::profil::Profil;
use serde::{Deserialize, Serialize};

/// Câte momente încap în panou.
pub const MOMENTE_MAX: usize = 12;

/// Cum arată fasciculul într-un moment; se pune pe toate beam-urile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aspect {
    pub culoare: usize,
    pub intensitate: f64,
    pub gobo: usize,
    pub tremurat: bool,
    pub prisma: bool,
    pub rotire: f64,
    pub frost: bool,
    pub focus: f64,
}

impl Default for Aspect {
    fn default() -> Self {
        Self { culoare: 0, intensitate: 1.0, gobo: 0, tremurat: false, prisma: false, rotire: 0.0, frost: false, focus: 0.5 }
    }
}

impl Aspect {
    pub fn din(a: &StareAparat) -> Self {
        Self {
            culoare: a.culoare, intensitate: a.intensitate, gobo: a.gobo, tremurat: a.tremurat, prisma: a.prisma,
            rotire: a.rotire, frost: a.frost, focus: a.focus,
        }
    }

    pub fn schimbare(&self) -> Schimbare {
        Schimbare {
            culoare: Some(self.culoare), intensitate: Some(self.intensitate), gobo: Some(self.gobo),
            tremurat: Some(self.tremurat), prisma: Some(self.prisma), rotire: Some(self.rotire),
            frost: Some(self.frost), focus: Some(self.focus), lateral: None, inaltime: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Moment {
    pub nume: String,
    /// Mișcarea; nimic = beam-urile stau pe loc.
    pub miscare: Option<String>,
    /// Reglajele mișcării în momentul acesta; nimic = cele pe care le are mișcarea acum.
    pub reglaje: Option<Reglaje>,
    pub culori: JocCulori,
    pub lumini: JocLumini,
    pub aspect: Aspect,
    /// Mișcările prin care trece singur, rar, când nimeni nu atinge laptopul. Prima e a momentului.
    pub variante: Vec<String>,
    /// Schimbat de utilizator. Momentele neschimbate se iau mereu din versiunea curentă a aplicației.
    pub modificat: bool,
}

impl Default for Moment {
    fn default() -> Self {
        Self {
            nume: "Moment".into(), miscare: None, reglaje: None, culori: JocCulori::default(), lumini: JocLumini::default(),
            aspect: Aspect::default(), variante: Vec::new(), modificat: false,
        }
    }
}

/// Momentele cu care pornește BeamDeck. Se pot schimba oricând cu „Salvează în moment”.
pub fn initiale(p: &Profil, clasice: &[Importata]) -> Vec<Moment> {
    let c = |nume: &str| p.culori.iter().position(|x| x.nume == nume).unwrap_or(0);
    let clasica = |nume: &str| format!("{IMPORT}{nume}");
    // O mișcare clasică la o parte din viteza ei originală.
    let ritm = |nume: &str, cat: f64| {
        let durata = clasice.iter().find(|x| x.nume == nume).map_or(30.0, |x| x.durata());
        Reglaje { viteza: (60.0 / durata * cat).min(60.0), marime: 100.0, decalaj: 0.0, mod_: Mod::Impreuna }
    };
    let proprie = |f: Fel| f.cheie();
    let joc = |fel: FelCulori, culori: &[&str], viteza: f64, lin: bool| JocCulori {
        pornit: true, fel, culori: culori.iter().map(|x| c(x)).collect(), viteza, lin, ..JocCulori::default()
    };
    vec![
        Moment {
            nume: "Primul dans".into(),
            // Mereu alb, aproape de mijlocul ringului (jumătate din mărimea originală) și fără variante.
            miscare: Some(clasica("Dansul mirilor")),
            reglaje: Some(Reglaje { marime: 50.0, ..ritm("Dansul mirilor", 1.0) }),
            aspect: Aspect { culoare: c("Alb"), intensitate: 0.75, ..Aspect::default() },
            variante: vec![clasica("Dansul mirilor")],
            ..Moment::default()
        },
        Moment {
            nume: "Dans lent / Blues".into(),
            miscare: Some(clasica("Blues 8 ring")),
            reglaje: Some(ritm("Blues 8 ring", 1.0)),
            culori: joc(FelCulori::Alternativ, &["Roz", "Alb cald"], 6.0, true),
            aspect: Aspect { intensitate: 0.85, ..Aspect::default() },
            variante: vec![clasica("Blues 8 ring"), clasica("Blues 2 cercuri"), clasica("Special lent"), clasica("Blues translation")],
            ..Moment::default()
        },
        Moment {
            nume: "Club".into(),
            miscare: Some(proprie(Fel::TotRingul)),
            reglaje: Some(Reglaje { viteza: 8.0, marime: 55.0, decalaj: 0.25, mod_: Mod::Haotic }),
            culori: joc(FelCulori::Alearga, &["Roșu", "Albastru", "Verde", "Magenta"], 60.0, false),
            aspect: Aspect { prisma: true, rotire: 0.5, ..Aspect::default() },
            variante: vec![proprie(Fel::TotRingul), clasica("Caracatiță"), clasica("Full zig-zag"), proprie(Fel::Stea), proprie(Fel::Foarfeca)],
            ..Moment::default()
        },
        Moment {
            nume: "Manele".into(),
            miscare: Some(clasica("Valul șarpe")),
            reglaje: Some(ritm("Valul șarpe", 1.3)),
            culori: joc(FelCulori::Alearga, &["Roșu", "Portocaliu", "Magenta", "Galben"], 40.0, false),
            lumini: JocLumini { pornit: true, fel: FelLumini::Pulsatie, viteza: 60.0, adancime: 0.5 },
            variante: vec![clasica("Valul șarpe"), clasica("Infinit 8"), clasica("Stea 8 ring"), clasica("Cerc larg"), proprie(Fel::Opt)],
            ..Moment::default()
        },
        Moment {
            nume: "Tort".into(),
            miscare: Some(proprie(Fel::SpreCentru)),
            reglaje: Some(Reglaje { viteza: 1.0, marime: 12.0, decalaj: 0.0, mod_: Mod::Impreuna }),
            ..Moment::default()
        },
        Moment {
            nume: "Intrarea mirilor".into(),
            miscare: Some(proprie(Fel::Lateral)),
            reglaje: Some(Reglaje { viteza: 12.0, marime: 45.0, decalaj: 0.1, mod_: Mod::Alternativ }),
            variante: vec![proprie(Fel::Lateral), proprie(Fel::Foarfeca), proprie(Fel::Evantai)],
            ..Moment::default()
        },
        Moment {
            nume: "Masă".into(),
            miscare: Some(proprie(Fel::Plimbare)),
            reglaje: Some(Reglaje { viteza: 1.2, marime: 35.0, decalaj: 0.75, mod_: Mod::Impreuna }),
            culori: joc(FelCulori::Toate, &["Lavandă", "Albastru", "Alb cald"], 2.0, true),
            aspect: Aspect { intensitate: 0.45, ..Aspect::default() },
            variante: vec![proprie(Fel::Plimbare), clasica("Slow Move"), clasica("Special lent"), clasica("Ring lent")],
            ..Moment::default()
        },
    ]
}
