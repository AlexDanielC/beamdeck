//! Licența: un fișier semnat de Alex, cu firma clientului și configurațiile aparatelor lui.
//! Aplicația are doar cheia publică: poate verifica o licență, dar nu poate face una.

use base64::{engine::general_purpose::STANDARD, Engine};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

/// Cheia publică a licențelor BeamDeck (perechea cheii secrete de pe calculatorul lui Alex).
pub const CHEIE_PUBLICA: [u8; 32] = [
    0x4b, 0x38, 0x27, 0x19, 0x37, 0x23, 0x92, 0xa9, 0x46, 0xb3, 0xee, 0xe3, 0x8c, 0xb7, 0x41, 0xc7,
    0xd8, 0x90, 0x00, 0x6c, 0x0a, 0x0e, 0x74, 0xea, 0x72, 0x48, 0xc2, 0x92, 0xd4, 0xae, 0x4e, 0xbe,
];

/// Fișierul de licență: datele, exact cum au fost semnate, și semnătura lor.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FisierLicenta {
    pub date: String,
    pub semnatura: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Licenta {
    pub cod: String,
    pub firma: String,
    /// Pe câte calculatoare are voie (se verifică online, de la 0.19).
    pub calculatoare: u32,
    pub emisa: String,
    /// Configurațiile aparatelor, fiecare ca în profiluri/.
    pub configuratii: Vec<serde_json::Value>,
}

/// Ce vede interfața despre licență.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DespreLicenta {
    pub firma: String,
    pub cod: String,
    pub calculatoare: u32,
    pub emisa: String,
    /// Numele aparatelor din configurații.
    pub aparate: Vec<String>,
}

impl Licenta {
    pub fn despre(&self) -> DespreLicenta {
        DespreLicenta {
            firma: self.firma.clone(),
            cod: self.cod.clone(),
            calculatoare: self.calculatoare,
            emisa: self.emisa.clone(),
            aparate: self.configuratii.iter().filter_map(|c| c.get("nume")?.as_str().map(String::from)).collect(),
        }
    }

    /// Configurațiile, ca text JSON, pentru `Configuratie::din_json`.
    pub fn texte_configuratii(&self) -> Vec<String> {
        self.configuratii.iter().map(|c| c.to_string()).collect()
    }
}

/// Codul se scrie oricum: cu litere mici, cu sau fără liniuțe și spații.
pub fn acelasi_cod(a: &str, b: &str) -> bool {
    let curat = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect::<String>();
    !curat(a).is_empty() && curat(a) == curat(b)
}

/// Citește și verifică un fișier de licență. Erorile sunt pentru om, în română.
pub fn verifica(text: &str, cheie: &[u8; 32]) -> Result<Licenta, String> {
    const NU_E: &str = "Fișierul ales nu e o licență BeamDeck.";
    let f: FisierLicenta = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| NU_E.to_string())?;
    let semnatura = STANDARD.decode(f.semnatura.trim()).ok().and_then(|s| Signature::from_slice(&s).ok()).ok_or(NU_E)?;
    let cheie = VerifyingKey::from_bytes(cheie).map_err(|_| NU_E)?;
    cheie
        .verify(f.date.as_bytes(), &semnatura)
        .map_err(|_| "Licența a fost modificată sau nu e făcută pentru BeamDeck.".to_string())?;
    let l: Licenta = serde_json::from_str(&f.date).map_err(|_| NU_E.to_string())?;
    if l.configuratii.is_empty() {
        return Err("Licența nu are niciun aparat.".into());
    }
    Ok(l)
}

#[cfg(test)]
mod teste {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn licenta(cheie: &SigningKey, date: &str) -> String {
        let semnatura = STANDARD.encode(cheie.sign(date.as_bytes()).to_bytes());
        serde_json::to_string(&FisierLicenta { date: date.into(), semnatura }).unwrap()
    }

    const DATE: &str = r#"{"cod":"BD-ABCD-EFGH-JKLM","firma":"Firma Test","calculatoare":2,"emisa":"2026-12-31","configuratii":[{"id":"b","nume":"Beam test"}]}"#;

    #[test]
    fn licenta_semnata_trece_iar_cea_modificata_nu() {
        let cheie = SigningKey::from_bytes(&[7; 32]);
        let publica = cheie.verifying_key().to_bytes();
        let l = verifica(&licenta(&cheie, DATE), &publica).unwrap();
        assert_eq!((l.firma.as_str(), l.calculatoare, l.despre().aparate), ("Firma Test", 2, vec!["Beam test".to_string()]));
        // Altă firmă, aceeași semnătură: respinsă.
        let mut f: FisierLicenta = serde_json::from_str(&licenta(&cheie, DATE)).unwrap();
        f.date = f.date.replace("Firma Test", "Altcineva");
        assert!(verifica(&serde_json::to_string(&f).unwrap(), &publica).unwrap_err().contains("modificată"));
        // Semnată cu altă cheie: respinsă.
        let alta = SigningKey::from_bytes(&[9; 32]);
        assert!(verifica(&licenta(&alta, DATE), &publica).is_err());
        // Nu e licență deloc.
        assert!(verifica("salut", &publica).unwrap_err().contains("nu e o licență"));
    }

    #[test]
    fn codul_se_poate_scrie_oricum() {
        assert!(acelasi_cod("bd abcd-efgh jklm", "BD-ABCD-EFGH-JKLM"));
        assert!(!acelasi_cod("BD-ABCD-EFGH-JKLN", "BD-ABCD-EFGH-JKLM"));
        assert!(!acelasi_cod("", ""));
    }
}
