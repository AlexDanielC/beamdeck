use serde::{Deserialize, Serialize};

/// Un interval de valori DMX, capetele incluse.
pub type Interval = [u8; 2];

/// Mijlocul intervalului. Valorile de la margine pot nimeri între două poziții
/// ale roții (gobo sau culoare) și aparatul tremură.
pub fn mijloc(i: Interval) -> u8 {
    ((i[0] as u16 + i[1] as u16) / 2) as u8
}

/// Valoarea aflată la fracția `f` (0–1) din interval.
pub fn intre(i: Interval, f: f64) -> u8 {
    (i[0] as f64 + (i[1] as f64 - i[0] as f64) * f.clamp(0.0, 1.0)).round() as u8
}

/// Felurile de aparate pe care le știe aplicația. Wash-ul și mașina de baloane vin la etapele lor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipAparat {
    #[default]
    Beam,
    Wash,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Culoare {
    pub nume: String,
    pub hex: String,
    pub interval: Interval,
}

/// Pe ce canal (de la 1) stă fiecare funcție a aparatului.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Harta {
    pub culoare: usize,
    pub shutter: usize,
    pub dimmer: usize,
    pub gobo: usize,
    pub prisma: usize,
    pub prisma_rotire: usize,
    pub frost: usize,
    pub focus: usize,
    pub pan: usize,
    pub pan_fin: usize,
    pub tilt: usize,
    pub tilt_fin: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shutter {
    pub inchis: Interval,
    pub strobo: Interval,
    pub deschis: Interval,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Gobo {
    pub nume: String,
    pub interval: Interval,
    pub tremurat: Interval,
    /// Desenul gobo-ului (cale SVG pe un pătrat de 24), după poza aparatelor clientului; lipsă = un desen standard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desen: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prisma {
    pub fara: Interval,
    pub cu: Interval,
    pub fixa: Interval,
    /// De la rapid la lent.
    pub spre_stanga: Interval,
    /// De la lent la rapid.
    pub spre_dreapta: Interval,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frost {
    pub fara: Interval,
    pub cu: Interval,
}

/// Ce știm despre un canal; folosit de ecranul de test.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Functie {
    pub canal: usize,
    pub nume: String,
    pub intervale: Vec<Valoare>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Valoare {
    pub nume: String,
    pub interval: Interval,
}

/// Comanda lămpii: valoarea se ține câteva secunde, apoi canalul revine la 0.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lampa {
    pub canal: usize,
    pub aprinde: u8,
    pub stinge: u8,
    pub secunde: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profil {
    pub id: String,
    pub nume: String,
    /// Ce fel de aparat descrie configurația; după el se alege motorul și fila din Control live.
    #[serde(default)]
    pub tip: TipAparat,
    /// Clientul pentru care e făcută configurația (vine cu licența); lipsește la cele din aplicație.
    #[serde(default)]
    pub pentru: Option<String>,
    /// Semnătura configurației, verificată la etapa cu licențele.
    #[serde(default)]
    pub semnatura: Option<String>,
    /// Fals până când fiecare valoare e verificată pe aparatul real.
    pub confirmat: bool,
    pub canale: usize,
    pub pan_grade: f64,
    /// Unghiul la care capul bate spre partea cu meniul.
    pub pan_fata: f64,
    pub tilt_grade: f64,
    pub harta: Harta,
    pub shutter: Shutter,
    pub culori: Vec<Culoare>,
    /// Roata de culori care se rotește continuu, de la lent la rapid.
    pub roata: Interval,
    pub fara_gobo: Interval,
    pub gobouri: Vec<Gobo>,
    pub prisma: Prisma,
    pub frost: Frost,
    pub lampa: Lampa,
    /// Doar canalele care pot fi testate; lampa și resetul lipsesc intenționat.
    pub functii: Vec<Functie>,
}

impl Profil {
    pub fn din_json(text: &str) -> Result<Self, String> {
        let p: Profil = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let h = &p.harta;
        let canale = [
            h.culoare, h.shutter, h.dimmer, h.gobo, h.prisma, h.prisma_rotire, h.frost, h.focus,
            h.pan, h.pan_fin, h.tilt, h.tilt_fin,
        ];
        for (i, c) in canale.iter().enumerate() {
            if *c == 0 || *c > p.canale {
                return Err(format!("{}: canalul {c} nu există", p.nume));
            }
            if canale[..i].contains(c) {
                return Err(format!("{}: canalul {c} e folosit de două ori", p.nume));
            }
        }
        if p.lampa.canal == 0 || p.lampa.canal > p.canale || canale.contains(&p.lampa.canal) {
            return Err(format!("{}: canalul lămpii e greșit", p.nume));
        }
        if p.functii.iter().any(|f| f.canal == 0 || f.canal > p.canale || f.canal == p.lampa.canal) {
            return Err(format!("{}: o funcție de test folosește un canal greșit", p.nume));
        }
        if p.culori.is_empty() {
            return Err(format!("{}: nu are nicio culoare", p.nume));
        }
        Ok(p)
    }
}
