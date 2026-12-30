//! Momentele: butoane care schimbă deodată mișcarea și culorile (Primul dans, Club, Manele...).
//! Un moment nu atinge nimic altceva: prisma, gobo-ul, intensitatea, lumina difuză, claritatea
//! și jocul de lumini rămân cum le-a lăsat omul. Nici locul în care bat beam-urile: acela depinde de sală.

use crate::jocuri::{FelCulori, JocCulori};
use crate::miscare::{Fel, Importata, Mod, Reglaje, IMPORT};
use crate::profil::Profil;
use serde::{Deserialize, Serialize};

/// Câte momente încap în panou.
pub const MOMENTE_MAX: usize = 15;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Moment {
    pub nume: String,
    /// Mișcarea; nimic = beam-urile stau pe loc.
    pub miscare: Option<String>,
    /// Reglajele mișcării în momentul acesta; nimic = cele pe care le are mișcarea acum.
    pub reglaje: Option<Reglaje>,
    /// Jocul de culori; când e oprit, toate beam-urile primesc culoarea de mai jos.
    pub culori: JocCulori,
    pub culoare: usize,
    /// Mișcările prin care trece singur, rar, când nimeni nu atinge laptopul. Prima e a momentului.
    pub variante: Vec<String>,
    /// Schimbat de utilizator. Momentele neschimbate se iau mereu din versiunea curentă a aplicației.
    pub modificat: bool,
    /// Culoarea wash-urilor în momentul acesta (roșu, verde, albastru); nimic = urmează beam-urile.
    pub wash: Option<[u8; 3]>,
}

impl Default for Moment {
    fn default() -> Self {
        Self {
            nume: "Moment".into(), miscare: None, reglaje: None, culori: JocCulori::default(), culoare: 0,
            variante: Vec::new(), modificat: false, wash: None,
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
            // Mereu alb, „Ring lent” aproape de mijlocul ringului (jumătate din mărimea originală), fără variante.
            miscare: Some(clasica("Ring lent")),
            reglaje: Some(Reglaje { marime: 50.0, ..ritm("Ring lent", 1.0) }),
            culoare: c("Alb"),
            variante: vec![clasica("Ring lent")],
            ..Moment::default()
        },
        Moment {
            nume: "Intrarea mirilor".into(),
            miscare: Some(proprie(Fel::Lateral)),
            reglaje: Some(Reglaje { viteza: 12.0, marime: 45.0, decalaj: 0.1, mod_: Mod::Alternativ }),
            culoare: c("Alb"),
            variante: vec![proprie(Fel::Lateral), proprie(Fel::Foarfeca), proprie(Fel::Evantai)],
            ..Moment::default()
        },
        Moment {
            nume: "Dans lent / Blues".into(),
            miscare: Some(clasica("Blues 8 ring")),
            reglaje: Some(ritm("Blues 8 ring", 1.0)),
            culori: joc(FelCulori::Alternativ, &["Roz", "Alb cald"], 6.0, true),
            variante: vec![clasica("Blues 8 ring"), clasica("Blues 2 cercuri"), clasica("Special lent"), clasica("Blues translation")],
            ..Moment::default()
        },
        Moment {
            nume: "Club".into(),
            miscare: Some(proprie(Fel::TotRingul)),
            reglaje: Some(Reglaje { viteza: 8.0, marime: 55.0, decalaj: 0.25, mod_: Mod::Haotic }),
            culori: joc(FelCulori::Alearga, &["Roșu", "Albastru", "Verde", "Magenta"], 60.0, false),
            variante: vec![proprie(Fel::TotRingul), clasica("Caracatiță"), clasica("Full zig-zag"), proprie(Fel::Stea), proprie(Fel::Foarfeca)],
            ..Moment::default()
        },
        Moment {
            nume: "Manele".into(),
            miscare: Some(clasica("Valul șarpe")),
            reglaje: Some(ritm("Valul șarpe", 1.3)),
            culori: joc(FelCulori::Alearga, &["Roșu", "Portocaliu", "Magenta", "Galben"], 40.0, false),
            variante: vec![clasica("Valul șarpe"), clasica("Infinit 8"), clasica("Stea 8 ring"), clasica("Cerc larg"), proprie(Fel::Opt)],
            ..Moment::default()
        },
        Moment {
            nume: "Hora / Populară".into(),
            // Hora e în cerc: beam-urile se țin unul după altul, în culorile tricolorului.
            miscare: Some(proprie(Fel::Cerc)),
            reglaje: Some(Reglaje { viteza: 8.0, marime: 40.0, decalaj: 0.12, mod_: Mod::Impreuna }),
            culori: joc(FelCulori::Alearga, &["Roșu", "Galben", "Albastru"], 30.0, false),
            variante: vec![proprie(Fel::Cerc), clasica("Cerc larg"), clasica("Stea 8 ring")],
            ..Moment::default()
        },
        Moment {
            nume: "Disco / Retro".into(),
            miscare: Some(proprie(Fel::Opt)),
            reglaje: Some(Reglaje { viteza: 6.0, marime: 50.0, decalaj: 0.07, mod_: Mod::Oglinda }),
            culori: joc(FelCulori::Alearga, &["Magenta", "Cyan", "Galben", "Verde"], 120.0, false),
            variante: vec![proprie(Fel::Opt), clasica("Infinit 8"), proprie(Fel::Clepsidra)],
            ..Moment::default()
        },
        Moment {
            nume: "Rock".into(),
            miscare: Some(proprie(Fel::ZigZag)),
            reglaje: Some(Reglaje { viteza: 6.0, marime: 45.0, decalaj: 0.06, mod_: Mod::Alternativ }),
            culori: joc(FelCulori::Alternativ, &["Alb", "Roșu"], 90.0, false),
            variante: vec![proprie(Fel::ZigZag), clasica("L-R zig zag"), clasica("U-D zig zag"), proprie(Fel::Vertical)],
            ..Moment::default()
        },
        Moment {
            nume: "Masă".into(),
            miscare: Some(proprie(Fel::Plimbare)),
            reglaje: Some(Reglaje { viteza: 1.2, marime: 35.0, decalaj: 0.75, mod_: Mod::Impreuna }),
            culori: joc(FelCulori::Toate, &["Lavandă", "Albastru", "Alb cald"], 2.0, true),
            variante: vec![proprie(Fel::Plimbare), clasica("Slow Move"), clasica("Special lent"), clasica("Ring lent")],
            ..Moment::default()
        },
        Moment {
            nume: "Ursitoare".into(),
            miscare: Some(clasica("Stea magică")),
            reglaje: Some(ritm("Stea magică", 1.0)),
            culori: joc(FelCulori::Toate, &["Lavandă", "Albastru închis", "Cyan"], 3.0, true),
            variante: vec![clasica("Stea magică"), proprie(Fel::Plimbare), clasica("Slow Move")],
            ..Moment::default()
        },
        Moment {
            nume: "Tort".into(),
            miscare: Some(proprie(Fel::SpreCentru)),
            reglaje: Some(Reglaje { viteza: 1.0, marime: 12.0, decalaj: 0.0, mod_: Mod::Impreuna }),
            culoare: c("Alb"),
            ..Moment::default()
        },
    ]
}
