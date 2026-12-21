#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cutie;
mod lumidmx;

use cutie::{Preferinta, StareCutie};
use motor::{Cadru, Eveniment, Importata, Jocuri, Miscare, Motor, Profil, Schimbare, Stare, CADRE_PE_SECUNDA};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{Emitter, Manager, State};

/// Configurația de pornire: 4 beam-uri pe adresele lor obișnuite.
const PROFIL: &str = include_str!("../../profiluri/beam-230-7r.json");
const ADRESE: [usize; 4] = [1, 17, 33, 49];
const EVENIMENT: &str = "eveniment.json";
const MISCARI: &str = "miscari.json";
const JOCURI: &str = "jocuri.json";
const IMPORTATE: &str = "importate.json";

/// Mișcările aduse din LumiDMX, păstrate pe calculator până la următorul import.
#[derive(Serialize, Deserialize)]
struct Importul {
    proiect: String,
    miscari: Vec<Importata>,
}

#[derive(Clone)]
struct Comun {
    motor: Arc<Mutex<Motor>>,
    /// Unde trimitem cadrele pentru simulator (fereastra curentă).
    simulator: Arc<Mutex<Option<Channel<InvokeResponseBody>>>>,
    /// Ultimul cadru calculat, de unde îl ia firul cutiei DMX.
    cadru: Arc<Mutex<Cadru>>,
    preferinta: Arc<Mutex<Preferinta>>,
    cutie: Arc<Mutex<StareCutie>>,
}

/// O eroare într-o comandă nu are voie să oprească luminile: continuăm cu ultima stare.
pub(crate) fn blocheaza<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Serialize)]
struct Pornire {
    profil: Profil,
    stare: Stare,
    cutie: StareCutie,
}

#[tauri::command]
fn porneste(comun: State<Comun>, canal: Channel<InvokeResponseBody>) -> Pornire {
    let pornire = {
        let mut m = blocheaza(&comun.motor);
        // O fereastră reîncărcată nu știe de un test rămas pornit.
        m.opreste_test();
        m.tine(false, false, false);
        m.arata(vec![], None);
        // Primul cadru pleacă imediat; apoi bucla trimite doar când se schimbă ceva.
        let _ = canal.send(InvokeResponseBody::Raw(m.cadru()[..m.canale_folosite()].to_vec()));
        Pornire { profil: m.profil().clone(), stare: m.stare().clone(), cutie: blocheaza(&comun.cutie).clone() }
    };
    *blocheaza(&comun.simulator) = Some(canal);
    pornire
}

#[tauri::command]
fn aplica(comun: State<Comun>, care: Vec<usize>, schimbare: Schimbare) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.aplica(&care, &schimbare);
    m.stare().clone()
}

#[tauri::command]
fn misca(comun: State<Comun>, miscare: Miscare) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.misca(miscare);
    m.stare().clone()
}

#[tauri::command]
fn joaca(comun: State<Comun>, jocuri: Jocuri) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.joaca(jocuri);
    m.stare().clone()
}

#[tauri::command]
fn tine(comun: State<Comun>, strobo: bool, alb: bool, blitz: bool) {
    blocheaza(&comun.motor).tine(strobo, alb, blitz);
}

#[tauri::command]
fn reseteaza_pozitiile(comun: State<Comun>) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.reseteaza_pozitiile();
    m.stare().clone()
}

/// Citește mișcările dintr-un proiect LumiDMX. Fișierul vine întreg din fereastră, numele lui în antet.
#[tauri::command]
fn importa(app: tauri::AppHandle, comun: State<Comun>, request: tauri::ipc::Request) -> Result<Stare, String> {
    let tauri::ipc::InvokeBody::Raw(fisier) = request.body() else { return Err("Fișierul nu a ajuns.".into()) };
    let nume = request.headers().get("nume").and_then(|v| v.to_str().ok()).map(decodeaza).unwrap_or_default();
    let proiect = nume.rsplit_once('.').map_or(nume.as_str(), |x| x.0).trim().to_string();
    let profil = blocheaza(&comun.motor).profil().clone();
    let miscari = lumidmx::citeste(fisier, &profil, &ADRESE)?;
    let importul = Importul { proiect, miscari };
    let folder = app.path().app_config_dir().map_err(|e| e.to_string())?;
    scrie(&folder.join(IMPORTATE), &importul).map_err(|e| format!("Mișcările nu au putut fi salvate ({e})."))?;
    let mut m = blocheaza(&comun.motor);
    m.pune_importate(importul.proiect, importul.miscari);
    Ok(m.stare().clone())
}

/// Numele fișierului vine codat ca într-o adresă web (%C8%9B și așa mai departe).
fn decodeaza(s: &str) -> String {
    let b = s.as_bytes();
    let mut v = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (b[i], hex) {
            (b'%', Some(x)) => { v.push(x); i += 3 }
            (c, _) => { v.push(c); i += 1 }
        }
    }
    String::from_utf8_lossy(&v).into_owned()
}

#[tauri::command]
fn stinge(comun: State<Comun>, stins: bool) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.stinge(stins);
    m.stare().clone()
}

#[tauri::command]
fn pune_eveniment(comun: State<Comun>, eveniment: Eveniment) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.pune_eveniment(eveniment);
    m.stare().clone()
}

#[tauri::command]
fn arata(comun: State<Comun>, care: Vec<usize>, punct: Option<[f64; 2]>) {
    blocheaza(&comun.motor).arata(care, punct);
}

#[tauri::command]
fn porneste_test(comun: State<Comun>, care: usize) -> Option<Vec<u8>> {
    blocheaza(&comun.motor).porneste_test(care)
}

#[tauri::command]
fn canal_test(comun: State<Comun>, canal: usize, valoare: u8) {
    blocheaza(&comun.motor).canal_test(canal, valoare);
}

#[tauri::command]
fn opreste_test(comun: State<Comun>) {
    blocheaza(&comun.motor).opreste_test();
}

#[tauri::command]
fn lampa(comun: State<Comun>, care: Vec<usize>, aprinde: bool) {
    blocheaza(&comun.motor).lampa(&care, aprinde);
}

#[tauri::command]
fn alege_cutia(comun: State<Comun>, preferinta: Preferinta) {
    *blocheaza(&comun.preferinta) = preferinta;
}

#[tauri::command(async)]
fn lista_usb() -> Vec<String> {
    cutie::lista_usb()
}

fn citeste<T: DeserializeOwned>(cale: &Path) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(cale).ok()?).ok()
}

/// Scrie întâi alături și abia apoi înlocuiește, ca o pană de curent să nu strice fișierul.
fn scrie<T: Serialize>(cale: &Path, ce: &T) -> std::io::Result<()> {
    if let Some(folder) = cale.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let alaturi = cale.with_extension("tmp");
    std::fs::write(&alaturi, serde_json::to_string_pretty(ce)?)?;
    std::fs::rename(alaturi, cale)
}

/// Salvează singur evenimentul, reglajele mișcărilor și ale jocurilor, la scurt timp după fiecare schimbare.
fn bucla_salvare(comun: Comun, folder: PathBuf) {
    let de_salvat = || {
        let m = blocheaza(&comun.motor);
        let s = m.stare();
        // La pornirea aplicației, beam-urile stau pe loc și niciun joc nu merge.
        (s.eveniment.clone(), Miscare { pornita: false, ..s.miscare.clone() }, s.jocuri.clone().opreste())
    };
    let mut salvat = de_salvat();
    loop {
        std::thread::sleep(Duration::from_millis(400));
        let acum = de_salvat();
        if acum.0 != salvat.0 && scrie(&folder.join(EVENIMENT), &acum.0).is_ok() {
            salvat.0 = acum.0;
        }
        if acum.1 != salvat.1 && scrie(&folder.join(MISCARI), &acum.1).is_ok() {
            salvat.1 = acum.1;
        }
        if acum.2 != salvat.2 && scrie(&folder.join(JOCURI), &acum.2).is_ok() {
            salvat.2 = acum.2;
        }
    }
}

/// Bucla motorului, pe firul ei: 40 de cadre pe secundă, indiferent ce face fereastra.
fn bucla(comun: Comun) {
    let perioada = Duration::from_secs(1) / CADRE_PE_SECUNDA;
    let mut ultimul = Instant::now();
    let mut urmatorul = ultimul + perioada;
    let mut trimis: Option<Cadru> = None;
    loop {
        std::thread::sleep(urmatorul.saturating_duration_since(Instant::now()));
        let acum = Instant::now();
        // După o pauză lungă (laptopul a dormit) nu recuperăm cadrele pierdute.
        let dt = (acum - ultimul).as_secs_f64().min(0.1);
        ultimul = acum;
        urmatorul = (urmatorul + perioada).max(acum);

        let (cadru, folosite) = {
            let mut m = blocheaza(&comun.motor);
            m.pas(dt);
            (m.cadru(), m.canale_folosite())
        };
        *blocheaza(&comun.cadru) = cadru;

        if let Some(canal) = blocheaza(&comun.simulator).as_ref() {
            if trimis != Some(cadru) {
                let _ = canal.send(InvokeResponseBody::Raw(cadru[..folosite].to_vec()));
                trimis = Some(cadru);
            }
        }
    }
}

#[cfg(windows)]
fn mesaj(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null_mut(), w(text).as_ptr(), w("BeamDeck").as_ptr(), MB_ICONERROR) };
}

fn main() {
    if tauri::webview_version().is_err() {
        #[cfg(windows)]
        mesaj("Pe acest calculator lipsește componenta Microsoft Edge WebView2.\n\nDescarc-o gratuit de la Microsoft (developer.microsoft.com/microsoft-edge/webview2), instaleaz-o și pornește din nou BeamDeck.");
        return;
    }
    let profil = Profil::din_json(PROFIL).expect("profil valid");
    let comun = Comun {
        motor: Arc::new(Mutex::new(Motor::nou(profil, &ADRESE).expect("adrese valide"))),
        simulator: Arc::default(),
        cadru: Arc::new(Mutex::new([0; 512])),
        preferinta: Arc::default(),
        cutie: Arc::default(),
    };
    let pentru_bucla = comun.clone();
    std::thread::Builder::new()
        .name("motor-dmx".into())
        .spawn(move || bucla(pentru_bucla))
        .expect("pornirea motorului");
    tauri::Builder::default()
        // Două ferestre BeamDeck s-ar bate pe aceeași cutie: a doua o aduce în față pe prima.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(f) = app.get_webview_window("main") {
                let _ = f.unminimize();
                let _ = f.set_focus();
            }
        }))
        .setup({
            let comun = comun.clone();
            move |app| {
                let folder = app.path().app_config_dir()?;
                // Întâi mișcările importate, ca reglajele lor din miscari.json să-și găsească locul.
                if let Some(i) = citeste::<Importul>(&folder.join(IMPORTATE)) {
                    blocheaza(&comun.motor).pune_importate(i.proiect, i.miscari);
                }
                if let Some(e) = citeste(&folder.join(EVENIMENT)) {
                    blocheaza(&comun.motor).pune_eveniment(e);
                }
                if let Some(m) = citeste::<Miscare>(&folder.join(MISCARI)) {
                    blocheaza(&comun.motor).misca(Miscare { pornita: false, ..m });
                }
                if let Some(j) = citeste::<Jocuri>(&folder.join(JOCURI)) {
                    blocheaza(&comun.motor).joaca(j.opreste());
                }
                let pentru_salvare = comun.clone();
                std::thread::Builder::new()
                    .name("salvare".into())
                    .spawn(move || bucla_salvare(pentru_salvare, folder))?;
                let app = app.handle().clone();
                std::thread::Builder::new().name("cutie-dmx".into()).spawn(move || {
                    cutie::bucla(comun.cadru.clone(), comun.preferinta.clone(), |s| {
                        let mut acum = blocheaza(&comun.cutie);
                        if *acum != s {
                            *acum = s.clone();
                            let _ = app.emit("cutie", s);
                        }
                    })
                })?;
                Ok(())
            }
        })
        .manage(comun)
        .invoke_handler(tauri::generate_handler![
            porneste, aplica, misca, stinge, porneste_test, canal_test, opreste_test, lampa, alege_cutia, lista_usb,
            pune_eveniment, arata, joaca, tine, reseteaza_pozitiile, importa
        ])
        .run(tauri::generate_context!())
        .expect("pornirea ferestrei");
}
