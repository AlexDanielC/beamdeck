#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use motor::{Cadru, Miscare, Motor, Profil, Schimbare, Stare, CADRE_PE_SECUNDA};
use serde::Serialize;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::State;

/// Configurația de pornire: 4 beam-uri pe adresele lor obișnuite.
const PROFIL: &str = include_str!("../../profiluri/beam-230-7r.json");
const ADRESE: [usize; 4] = [1, 17, 33, 49];

#[derive(Clone)]
struct Comun {
    motor: Arc<Mutex<Motor>>,
    /// Unde trimitem cadrele pentru simulator (fereastra curentă).
    simulator: Arc<Mutex<Option<Channel<InvokeResponseBody>>>>,
}

/// O eroare într-o comandă nu are voie să oprească luminile: continuăm cu ultima stare.
fn blocheaza<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Serialize)]
struct Pornire {
    profil: Profil,
    stare: Stare,
}

#[tauri::command]
fn porneste(comun: State<Comun>, canal: Channel<InvokeResponseBody>) -> Pornire {
    let pornire = {
        let m = blocheaza(&comun.motor);
        // Primul cadru pleacă imediat; apoi bucla trimite doar când se schimbă ceva.
        let _ = canal.send(InvokeResponseBody::Raw(m.cadru()[..m.canale_folosite()].to_vec()));
        Pornire { profil: m.profil().clone(), stare: m.stare().clone() }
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
fn stinge(comun: State<Comun>, stins: bool) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.stinge(stins);
    m.stare().clone()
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
        // Aici intră, în etapa 0.2.0, trimiterea către cutia DMX.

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
    };
    let pentru_bucla = comun.clone();
    std::thread::Builder::new()
        .name("motor-dmx".into())
        .spawn(move || bucla(pentru_bucla))
        .expect("pornirea motorului");
    tauri::Builder::default()
        .manage(comun)
        .invoke_handler(tauri::generate_handler![porneste, aplica, misca, stinge])
        .run(tauri::generate_context!())
        .expect("pornirea ferestrei");
}
