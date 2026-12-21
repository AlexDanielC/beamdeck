//! Citirea mișcărilor dintr-un proiect LumiDMX (.x1). Nu e în aplicație: e unealta care a scris
//! `motor/miscari/clasice.json`, mișcările clasice incluse în BeamDeck (proiectul îi aparține lui Alex).
//! Se rulează din nou cu `BEAMDECK_X1=cale\proiect.x1 BEAMDECK_SCRIE=1 cargo test -p beamdeck clasice`.
//!
//! Fișierul .x1 e o arhivă CAB. Scenele stau în `LivePanel.xml`: fiecare are pași („Cue”), cu timp de trecere,
//! timp de așteptare și valorile tuturor canalelor, comprimate (zlib) și scrise în hexazecimal. Valoarea 0 înseamnă
//! „neschimbat”. Luăm doar poziția beam-urilor de pe adresele din BeamDeck; restul scenei rămâne în LumiDMX.

use flate2::read::ZlibDecoder;
use motor::{Importata, Montaj, Profil, Punct};
use std::io::{Cursor, Read};

pub fn citeste(fisier: &[u8], profil: &Profil, adrese: &[usize]) -> Result<Vec<Importata>, String> {
    let xml = live_panel(fisier)?;
    let doc = roxmltree::Document::parse(&xml).map_err(|e| format!("Proiectul LumiDMX nu poate fi citit ({e})."))?;
    let mut miscari: Vec<Importata> = Vec::new();
    for scena in doc.descendants().filter(|n| n.has_tag_name("light")) {
        let Some(nume) = scena.attribute("Name").map(str::trim).filter(|n| !n.is_empty()) else { continue };
        let pasi: Vec<_> = scena.descendants().filter(|n| n.has_tag_name("Cue")).filter_map(pas).collect();
        if let Some(m) = miscare(nume, &pasi, profil, adrese) {
            if !miscari.iter().any(|x| x.nume == m.nume) {
                miscari.push(m);
            }
        }
    }
    if miscari.is_empty() {
        return Err("În acest proiect LumiDMX nu am găsit nicio mișcare pentru beam-urile de pe adresele din BeamDeck.".into());
    }
    Ok(miscari)
}

/// `LivePanel.xml` din arhivă, ca text pe care îl poate citi un cititor XML obișnuit.
fn live_panel(fisier: &[u8]) -> Result<String, String> {
    let gresit = || "Fișierul ales nu e un proiect LumiDMX (.x1).".to_string();
    let mut cab = cab::Cabinet::new(Cursor::new(fisier)).map_err(|_| gresit())?;
    let nume = cab
        .folder_entries()
        .flat_map(|f| f.file_entries())
        .map(|f| f.name().to_string())
        .find(|n| n.replace('\\', "/").to_lowercase().ends_with("livepanel.xml"))
        .ok_or_else(gresit)?;
    let mut octeti = Vec::new();
    cab.read_file(&nume).and_then(|mut f| f.read_to_end(&mut octeti)).map_err(|_| gresit())?;
    let text = String::from_utf8(octeti.clone()).unwrap_or_else(|_| octeti.iter().map(|&b| b as char).collect());
    // LumiDMX scrie și etichete care încep cu o cifră (<1>…</1>), pe care XML nu le permite.
    let mut curat = String::with_capacity(text.len());
    let mut sir = text.chars().peekable();
    while let Some(c) = sir.next() {
        curat.push(c);
        if c == '<' {
            if sir.peek() == Some(&'/') {
                curat.push(sir.next().unwrap_or('/'));
            }
            if sir.peek().is_some_and(char::is_ascii_digit) {
                curat.push('n');
            }
        }
    }
    Ok(curat)
}

/// Un pas: timpii, în secunde, și toate canalele.
struct Pas {
    drum: f64,
    sta: f64,
    canale: Vec<u8>,
}

fn pas(cue: roxmltree::Node) -> Option<Pas> {
    let timp = |a: &str| cue.attribute(a).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(0.0).max(0.0) / 1000.0;
    let hex = cue.descendants().find(|n| n.has_tag_name("Values"))?.text()?.trim();
    let octeti: Vec<u8> = (0..hex.len() / 2).filter_map(|i| u8::from_str_radix(hex.get(2 * i..2 * i + 2)?, 16).ok()).collect();
    let mut canale = Vec::new();
    ZlibDecoder::new(&octeti[..]).read_to_end(&mut canale).ok()?;
    Some(Pas { drum: timp("FadeTime"), sta: timp("WaitTime"), canale })
}

/// Drumul beam-urilor dintr-o scenă; nimic dacă scena nu le mișcă.
fn miscare(nume: &str, pasi: &[Pas], p: &Profil, adrese: &[usize]) -> Option<Importata> {
    let durata: f64 = pasi.iter().map(|x| x.drum + x.sta).sum();
    if pasi.len() < 2 || durata <= 0.0 {
        return None;
    }
    let h = &p.harta;
    let montaj = Montaj::default();
    let mut drumuri = Vec::new();
    for &adresa in adrese {
        // Pentru fiecare canal: valorile pas cu pas, unde 0 păstrează valoarea de dinainte (și de la capătul turei).
        let canal = |c: usize| -> Option<Vec<u8>> {
            let brut: Vec<u8> = pasi.iter().map(|x| x.canale.get(adresa - 1 + c - 1).copied().unwrap_or(0)).collect();
            let mut v = *brut.iter().rev().find(|&&x| x != 0)?;
            Some(brut.iter().map(|&x| { if x != 0 { v = x } v }).collect())
        };
        let (Some(pan), Some(tilt)) = (canal(h.pan), canal(h.tilt)) else { break };
        let fin = |c: usize| canal(c).unwrap_or_else(|| vec![0; pasi.len()]);
        let (pan_fin, tilt_fin) = (fin(h.pan_fin), fin(h.tilt_fin));
        let grade = |gros: u8, fin: u8, total: f64| (gros as f64 * 256.0 + fin as f64) / 65535.0 * total;
        let drum: Vec<Punct> = (0..pasi.len())
            .map(|k| Punct {
                loc: montaj.din_fizic(p, grade(pan[k], pan_fin[k], p.pan_grade), grade(tilt[k], tilt_fin[k], p.tilt_grade)),
                drum: pasi[k].drum,
                sta: pasi[k].sta,
            })
            .collect();
        drumuri.push(drum);
    }
    let toate: Vec<[f64; 2]> = drumuri.iter().flatten().map(|x| x.loc).collect();
    let margini = |a: usize| {
        let v = toate.iter().map(|x| x[a]);
        (v.clone().fold(f64::MAX, f64::min), v.fold(f64::MIN, f64::max))
    };
    let (l, i) = (margini(0), margini(1));
    // O scenă în care beam-urile nu se mișcă e o poziție, nu o mișcare.
    if drumuri.is_empty() || (l.1 - l.0).max(i.1 - i.0) < 1.0 {
        return None;
    }
    let centru = [(l.0 + l.1) / 2.0, (i.0 + i.1) / 2.0];
    for x in drumuri.iter_mut().flatten() {
        x.loc = [x.loc[0] - centru[0], x.loc[1] - centru[1]];
    }
    Some(Importata { nume: nume.to_string(), centru, raza: [(l.1 - l.0) / 2.0, (i.1 - i.0) / 2.0], drumuri })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cu un proiect adevărat: `BEAMDECK_X1=cale\proiect.x1 cargo test`. Fără el, testul nu face nimic.
    #[test]
    fn citeste_un_proiect_adevarat() {
        let Ok(cale) = std::env::var("BEAMDECK_X1") else { return };
        let p = Profil::din_json(include_str!("../../profiluri/beam-230-7r.json")).unwrap();
        let m = citeste(&std::fs::read(cale).unwrap(), &p, &[1, 17, 33, 49]).unwrap();
        for x in &m {
            println!("{:<20} {:5.1} s  centru {:4.0} {:4.0}  raza {:4.0} {:4.0}  beam-uri {}", x.nume, x.durata(), x.centru[0], x.centru[1], x.raza[0], x.raza[1], x.drumuri.len());
        }
        assert!(m.len() > 5);
    }

    /// Numele, cu diacritice și fără să se repete cu mișcările proprii.
    const NUME: [(&str, &str); 13] = [
        ("Cerc fata", "Cerc față"), ("Pozitii fixe", "Poziții fixe"), ("Dansul Mirilor", "Dansul mirilor"),
        ("Clepsidra", "Clepsidră mare"), ("Valul sarpe", "Valul șarpe"), ("Stea magica", "Stea magică"),
        ("Valul Vertical", "Valul vertical"), ("Valul Orizontal", "Valul orizontal"), ("Ring Lent", "Ring lent"),
        ("Special Lent", "Special lent"), ("Caracatita", "Caracatiță"), ("Blues 2Circle", "Blues 2 cercuri"),
        ("Blues 8Ring", "Blues 8 ring"),
    ];

    #[test]
    fn scrie_miscarile_clasice() {
        let (Ok(cale), Ok(_)) = (std::env::var("BEAMDECK_X1"), std::env::var("BEAMDECK_SCRIE")) else { return };
        let p = Profil::din_json(include_str!("../../profiluri/beam-230-7r.json")).unwrap();
        let mut m = citeste(&std::fs::read(cale).unwrap(), &p, &[1, 17, 33, 49]).unwrap();
        let rotunjit = |v: f64, z: f64| (v * z).round() / z;
        let mut text = String::from("[\n");
        let n = m.len();
        for (k, x) in m.iter_mut().enumerate() {
            if let Some((_, nou)) = NUME.iter().find(|n| n.0 == x.nume) {
                x.nume = nou.to_string();
            }
            x.raza = x.raza.map(|v| rotunjit(v, 100.0));
            for d in &mut x.drumuri {
                for pt in d.iter_mut() {
                    pt.loc = pt.loc.map(|v| rotunjit(v, 100.0));
                    pt.drum = rotunjit(pt.drum, 1000.0);
                    pt.sta = rotunjit(pt.sta, 1000.0);
                }
            }
            // Figura se centrează unde stau beam-urile, nu unde era în proiect.
            x.centru = [0.0, 0.0];
            text += &serde_json::to_string(x).unwrap();
            text += if k + 1 < n { ",\n" } else { "\n" };
        }
        text += "]\n";
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../motor/miscari/clasice.json"), text).unwrap();
    }

    #[test]
    fn respinge_alte_fisiere() {
        let p = Profil::din_json(include_str!("../../profiluri/beam-230-7r.json")).unwrap();
        assert!(citeste(b"nu e un proiect", &p, &[1]).unwrap_err().contains(".x1"));
    }
}
