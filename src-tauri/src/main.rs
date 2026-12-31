#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cutie;
#[cfg(test)]
mod lumidmx;

use cutie::{Preferinta, StareCutie};
use motor::{acelasi_cod, verifica_licenta, DespreLicenta, Licenta, CHEIE_PUBLICA, Cadru, Culoare, Efect, Eveniment, JocCulori, Jocuri, Miscare, Moment, Configuratie, GrupSalvat, Instalatie, LocAparat, StareInstalatie, StareWash, PasEfect, Profil, Rulare, Schimbare, Secventa, Stare, CADRE_PE_SECUNDA};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Emitter, Manager, State};

/// Fără licență: aparate generice, cu toate funcțiile, doar în simulator (spre lumini nu iese nimic).
const DEMO_BEAM: &str = include_str!("../../profiluri/demo-beam.json");
const DEMO_WASH: &str = include_str!("../../profiluri/demo-wash.json");
/// Licența adăugată, exact cum a venit (semnată); aparatele de azi vin din ea.
const LICENTA: &str = "licenta.json";
/// Reglajele wash-urilor (adrese, câte, culoare, intensitate) și așezarea aparatelor pe schelă.
const WASH: &str = "wash.json";
const ASEZARE: &str = "asezare.json";
/// Până la 8 beam-uri, din 16 în 16; adresele se schimbă din Setup eveniment și se păstrează în ADRESE_SALVATE.
const ADRESE: [usize; 8] = [1, 17, 33, 49, 65, 81, 97, 113];
const ADRESE_SALVATE: &str = "adrese.json";
const EVENIMENT: &str = "eveniment.json";
const MISCARI: &str = "miscari.json";
const JOCURI: &str = "jocuri.json";
const MOMENTE: &str = "momente.json";
const SECVENTE: &str = "secvente.json";
/// Culorile găsite pe beam-ul real cu unealta de calibrare (lipsește = tabelul din manual), câte un fișier pe configurație.
fn fisier_culori(configuratie: &str) -> String {
    format!("culori-{configuratie}.json")
}
/// Unde stăteau culorile calibrate în 0.12–0.13, când exista o singură configurație.
const CULORI_VECHI: &str = "culori.json";
/// Grupurile de aparate și bifa „folosit azi”.
const APARATE: &str = "aparate.json";

/// Momentele, cu cel pornit ultima dată: după o repornire, luminile revin pe el.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Momente {
    momente: Vec<Moment>,
    moment: Option<usize>,
    /// Lista e a utilizatorului: nu se înlocuiește cu cea din versiunea nouă.
    #[serde(default)]
    proprii: bool,
}

#[derive(Clone)]
struct Comun {
    /// Instalația de azi; comenzile beam-urilor ajung la grupul de beam-uri.
    motor: Arc<Mutex<Instalatie>>,
    /// Unde trimitem cadrele pentru simulator (fereastra curentă).
    simulator: Arc<Mutex<Option<Channel<InvokeResponseBody>>>>,
    /// Ultimul cadru calculat, de unde îl ia firul cutiei DMX.
    cadru: Arc<Mutex<Cadru>>,
    preferinta: Arc<Mutex<Preferinta>>,
    cutie: Arc<Mutex<StareCutie>>,
    /// Licența verificată; fără ea, modul demo.
    licenta: Arc<Mutex<Option<Licenta>>>,
    /// De ce n-a mers licența găsită la pornire (stricată, alt program...).
    eroare_licenta: Arc<Mutex<Option<String>>>,
    /// Firul cutiei DMX pornește doar cu licență, o singură dată.
    cutie_pornita: Arc<AtomicBool>,
    /// Fără licență (și după ce a fost scoasă) spre cutie pleacă doar zerouri.
    cu_licenta: Arc<AtomicBool>,
    /// „Aparat necunoscut”: adresa de start și valorile puse de mână, peste cadrul calculat (doar spre cutie).
    necunoscut: Arc<Mutex<Option<(usize, Vec<u8>)>>>,
}

/// Aparatele de azi: din licență sau, fără ea, cele demo.
fn instalatia(licenta: Option<&Licenta>) -> Result<Instalatie, String> {
    let texte = match licenta {
        Some(l) => l.texte_configuratii(),
        None => vec![DEMO_BEAM.to_string(), DEMO_WASH.to_string()],
    };
    let configuratii = texte.iter().map(|t| Configuratie::din_json(t)).collect::<Result<Vec<_>, _>>()?;
    Instalatie::noua(configuratii, &ADRESE)
}

/// Licența salvată, dacă e întreagă și semnată.
fn licenta_salvata(folder: &Path) -> Result<Option<Licenta>, String> {
    match std::fs::read_to_string(folder.join(LICENTA)) {
        Err(_) => Ok(None),
        Ok(text) => verifica_licenta(&text, &CHEIE_PUBLICA).map(Some),
    }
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
    culori_manual: Vec<Culoare>,
    instalatie: StareInstalatie,
    /// Fără licență: doar simulatorul, spre lumini nu iese nimic.
    demo: bool,
    licenta: Option<DespreLicenta>,
    eroare_licenta: Option<String>,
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
        let licenta = blocheaza(&comun.licenta).as_ref().map(Licenta::despre);
        Pornire {
            profil: m.profil().clone(),
            stare: m.stare().clone(),
            cutie: blocheaza(&comun.cutie).clone(),
            culori_manual: m.culori_manual().to_vec(),
            instalatie: m.stare_instalatie(),
            demo: licenta.is_none(),
            licenta,
            eroare_licenta: blocheaza(&comun.eroare_licenta).clone(),
        }
    };
    *blocheaza(&comun.simulator) = Some(canal);
    pornire
}

/// Serverul de licențe: activarea cu codul și eliberarea locului unui calculator.
const SERVER: &str = "https://beamdeck-licente.beamdeck-panou.workers.dev";
/// Semnătura acestui calculator pentru server: un număr întâmplător, făcut o dată și ținut în datele programului.
const CALCULATOR: &str = "calculator.id";

fn calculatorul(folder: &Path) -> Result<String, String> {
    if let Ok(s) = std::fs::read_to_string(folder.join(CALCULATOR)) {
        if s.trim().len() >= 16 { return Ok(s.trim().to_string()); }
    }
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    let id: String = b.iter().map(|x| format!("{x:02x}")).collect();
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    std::fs::write(folder.join(CALCULATOR), &id).map_err(|e| e.to_string())?;
    Ok(id)
}

/// O cerere spre serverul de licențe; răspunsul e JSON, cu „eroare” când serverul refuză.
fn cere_serverul(cale: &str, corp: serde_json::Value) -> Result<serde_json::Value, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .build()
        .into();
    let mut r = agent.post(format!("{SERVER}{cale}")).send_json(&corp)
        .map_err(|_| "Nu am putut ajunge la serverul de licențe (fără internet?).".to_string())?;
    let ok = r.status().is_success();
    let v: serde_json::Value = r.body_mut().read_json().map_err(|_| "Serverul de licențe a răspuns ciudat. Încearcă din nou.".to_string())?;
    if ok { Ok(v) } else { Err(v["eroare"].as_str().unwrap_or("Serverul de licențe a refuzat cererea.").to_string()) }
}

/// Activarea cu codul, prin internet: serverul ține evidența calculatoarelor și trimite licența semnată.
#[tauri::command(async)]
fn activeaza_licenta(app: AppHandle, comun: State<Comun>, cod: String) -> Result<DespreLicenta, String> {
    let folder = app.path().app_config_dir().map_err(|e| e.to_string())?;
    let nume = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default();
    let r = cere_serverul("/app/activeaza", serde_json::json!({ "cod": cod, "calculator": calculatorul(&folder)?, "nume": nume }))?;
    let continut = serde_json::to_string_pretty(&r["licenta"]).map_err(|e| e.to_string())?;
    adauga_licenta(app, comun, continut, cod)
}

/// Adaugă licența primită: codul trebuie să fie al ei. Aparatele de azi vin de acum din ea, cu reglajele salvate.
#[tauri::command(async)]
fn adauga_licenta(app: AppHandle, comun: State<Comun>, continut: String, cod: String) -> Result<DespreLicenta, String> {
    let l = verifica_licenta(&continut, &CHEIE_PUBLICA)?;
    if !acelasi_cod(&cod, &l.cod) {
        return Err("Codul nu e al acestei licențe. Verifică-l în mesajul primit odată cu fișierul.".into());
    }
    let mut noua = instalatia(Some(&l)).map_err(|e| format!("Licența are o configurație pe care această versiune n-o cunoaște ({e}). Descarcă versiunea nouă a programului."))?;
    let folder = app.path().app_config_dir().map_err(|e| e.to_string())?;
    incarca(&mut noua, &folder);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let alaturi = folder.join("licenta.tmp");
    std::fs::write(&alaturi, &continut).and_then(|_| std::fs::rename(&alaturi, folder.join(LICENTA))).map_err(|e| format!("Licența nu a putut fi salvată: {e}"))?;
    *blocheaza(&comun.motor) = noua;
    let despre = l.despre();
    *blocheaza(&comun.licenta) = Some(l);
    *blocheaza(&comun.eroare_licenta) = None;
    comun.cu_licenta.store(true, Ordering::SeqCst);
    porneste_cutia(&app, &comun);
    Ok(despre)
}

/// Scoate licența de pe acest calculator (de exemplu un laptop de rezervă): programul trece în modul demo.
/// Locul se eliberează și pe server; fără internet, întoarce un mesaj (locul se eliberează atunci din panou).
#[tauri::command(async)]
fn scoate_licenta(app: AppHandle, comun: State<Comun>) -> Result<Option<String>, String> {
    let folder = app.path().app_config_dir().map_err(|e| e.to_string())?;
    let cod = blocheaza(&comun.licenta).as_ref().map(|l| l.cod.clone());
    let atentie = match (cod, calculatorul(&folder)) {
        (Some(cod), Ok(calculator)) => cere_serverul("/app/elibereaza", serde_json::json!({ "cod": cod, "calculator": calculator }))
            .err().map(|e| format!("{e} Locul de pe server nu s-a eliberat: îl eliberează cel care ți-a dat licența.")),
        _ => None,
    };
    match std::fs::remove_file(folder.join(LICENTA)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("Licența nu a putut fi scoasă: {e}")),
        _ => {}
    }
    comun.cu_licenta.store(false, Ordering::SeqCst);
    let mut demo = instalatia(None)?;
    incarca(&mut demo, &folder);
    *blocheaza(&comun.motor) = demo;
    *blocheaza(&comun.licenta) = None;
    Ok(atentie)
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
fn tine_pulsatie(comun: State<Comun>, da: bool) {
    blocheaza(&comun.motor).tine_pulsatie(da);
}

/// Bifa „folosit azi” a unui grup de aparate.
#[tauri::command]
fn foloseste(comun: State<Comun>, configuratie: String, da: bool) -> StareInstalatie {
    let mut m = blocheaza(&comun.motor);
    m.foloseste(&configuratie, da);
    m.stare_instalatie()
}

/// Grupurile, așezarea pe schelă și wash-urile, după o schimbare făcută altundeva (moment, eveniment).
#[tauri::command]
fn stare_instalatie(comun: State<Comun>) -> StareInstalatie {
    blocheaza(&comun.motor).stare_instalatie()
}

#[tauri::command]
fn pune_wash(comun: State<Comun>, wash: StareWash) -> StareInstalatie {
    let mut m = blocheaza(&comun.motor);
    m.pune_wash(wash);
    m.stare_instalatie()
}

/// Blinderul merge cât e ținut; fereastra confirmă din când în când.
#[tauri::command]
fn blinder(comun: State<Comun>, da: bool) {
    blocheaza(&comun.motor).blinder(da);
}

#[tauri::command]
fn pune_asezare(comun: State<Comun>, asezare: Vec<LocAparat>) -> StareInstalatie {
    let mut m = blocheaza(&comun.motor);
    m.pune_asezare(asezare);
    m.stare_instalatie()
}

/// „Găsește-l” pentru un aparat din orice grup.
#[tauri::command]
fn gaseste_in(comun: State<Comun>, configuratie: String, care: usize) {
    blocheaza(&comun.motor).gaseste_in(&configuratie, care);
}

/// Unde era fereastra înainte de ecranul complet: poziția, mărimea și dacă era mărită.
static INAINTE_DE_ECRAN: Mutex<Option<(tauri::PhysicalPosition<i32>, tauri::PhysicalSize<u32>, bool)>> = Mutex::new(None);

/// Ecran complet: fără bara de activități Windows, doar BeamDeck. Întoarce starea nouă.
/// Nu folosește ecranul complet clasic: acolo, cu simulatorul 3D, pe unele plăci video cursorul rămânea
/// desenat pe loc (mouse-ul mergea, imaginea lui nu). Fereastra se face fără margini și cu un pixel mai înaltă
/// decât ecranul: Windows ascunde tot bara, dar nu mai trece pe modul acela de afișare.
#[tauri::command]
async fn ecran_complet(fereastra: tauri::WebviewWindow, da: Option<bool>) -> bool {
    let mut inainte = blocheaza(&INAINTE_DE_ECRAN);
    let acum = inainte.is_some();
    let vreau = da.unwrap_or(!acum);
    if vreau == acum {
        return acum;
    }
    if vreau {
        let Ok(Some(ecran)) = fereastra.current_monitor() else { return false };
        let (Ok(loc), Ok(marime)) = (fereastra.outer_position(), fereastra.inner_size()) else { return false };
        *inainte = Some((loc, marime, fereastra.is_maximized().unwrap_or(false)));
        let _ = fereastra.unmaximize();
        let _ = fereastra.set_decorations(false);
        let colt = *ecran.position();
        let _ = fereastra.set_position(colt);
        let m = ecran.size();
        let _ = fereastra.set_size(tauri::PhysicalSize::new(m.width, m.height + 1));
        // Windows lasă o margine invizibilă de redimensionare: interiorul se mută exact în colțul ecranului.
        if let (Ok(afara), Ok(inauntru)) = (fereastra.outer_position(), fereastra.inner_position()) {
            let (dx, dy) = (inauntru.x - afara.x, inauntru.y - afara.y);
            if dx != 0 || dy != 0 {
                let _ = fereastra.set_position(tauri::PhysicalPosition::new(colt.x - dx, colt.y - dy));
            }
        }
        let _ = fereastra.set_focus();
    } else if let Some((loc, marime, marita)) = inainte.take() {
        let _ = fereastra.set_decorations(true);
        let _ = fereastra.set_size(marime);
        let _ = fereastra.set_position(loc);
        if marita {
            let _ = fereastra.maximize();
        }
    }
    vreau
}

/// Culorile calibrate pe beam-ul real; profilul se schimbă, deci fereastra îl primește din nou.
#[tauri::command]
fn calibreaza_culori(comun: State<Comun>, valori: Vec<Option<u8>>) -> Result<Culori, String> {
    let mut m = blocheaza(&comun.motor);
    m.calibreaza_culori(&valori)?;
    Ok(Culori { profil: m.profil().clone(), stare: m.stare().clone() })
}

#[derive(Serialize)]
struct Culori {
    profil: Profil,
    stare: Stare,
}

#[tauri::command]
fn culori_din_manual(comun: State<Comun>) -> Culori {
    let mut m = blocheaza(&comun.motor);
    m.culori_din_manual();
    Culori { profil: m.profil().clone(), stare: m.stare().clone() }
}

/// Adresele DMX ale tuturor beam-urilor, în ordine.
#[tauri::command]
fn pune_adresele(comun: State<Comun>, adrese: Vec<usize>) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.pune_adresele(&adrese);
    m.stare().clone()
}

/// „Găsește-l”: beam-ul clipește alb 3 secunde, celelalte se sting.
#[tauri::command]
fn gaseste(comun: State<Comun>, care: usize) {
    blocheaza(&comun.motor).gaseste(care);
}

#[tauri::command]
fn fixeaza(comun: State<Comun>, efect: Option<Efect>) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.fixeaza(efect);
    m.stare().clone()
}

#[tauri::command]
fn porneste_secventa(comun: State<Comun>, i: usize) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.porneste_secventa(i);
    m.stare().clone()
}

#[tauri::command]
fn opreste_efectele(comun: State<Comun>) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.opreste_efectele();
    m.stare().clone()
}

#[tauri::command]
fn pune_tempo(comun: State<Comun>, batai: f64) {
    blocheaza(&comun.motor).pune_tempo(batai);
}

#[tauri::command]
fn schimba_tempo(comun: State<Comun>, batai: f64) {
    blocheaza(&comun.motor).schimba_tempo(batai);
}

#[tauri::command]
fn rulare(comun: State<Comun>) -> Option<Rulare> {
    blocheaza(&comun.motor).rulare()
}

#[tauri::command]
fn pune_secventa(comun: State<Comun>, i: usize, pasi: Vec<PasEfect>) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.pune_secventa(i, pasi);
    m.stare().clone()
}

#[tauri::command]
fn pozitie_fixa(comun: State<Comun>, care: usize) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.pozitie_fixa(care);
    m.stare().clone()
}

#[tauri::command]
fn reseteaza_pozitiile(comun: State<Comun>) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.reseteaza_pozitiile();
    m.stare().clone()
}

#[tauri::command]
fn alege_moment(comun: State<Comun>, i: usize) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.alege_moment(i);
    m.stare().clone()
}

#[tauri::command]
fn salveaza_moment(comun: State<Comun>, unde: Option<usize>, din: usize) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.salveaza_moment(unde, din);
    m.stare().clone()
}

#[tauri::command]
fn redenumeste_moment(comun: State<Comun>, i: usize, nume: String) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.redenumeste_moment(i, &nume);
    m.stare().clone()
}

#[tauri::command]
fn sterge_moment(comun: State<Comun>, i: usize) -> (Stare, Option<Moment>) {
    let mut m = blocheaza(&comun.motor);
    let sters = m.sterge_moment(i);
    (m.stare().clone(), sters)
}

#[tauri::command]
fn insereaza_moment(comun: State<Comun>, i: usize, moment: Moment) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.insereaza_moment(i, moment);
    m.stare().clone()
}

#[tauri::command]
fn muta_moment(comun: State<Comun>, din: usize, la: usize) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.muta_moment(din, la);
    m.stare().clone()
}

#[tauri::command]
fn pune_culori_moment(comun: State<Comun>, i: usize, culori: JocCulori, culoare: usize) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.pune_culori_moment(i, culori, culoare);
    m.stare().clone()
}

#[tauri::command]
fn pune_variante(comun: State<Comun>, i: usize, variante: Vec<String>) -> Stare {
    let mut m = blocheaza(&comun.motor);
    m.pune_variante(i, variante);
    m.stare().clone()
}

/// Starea de acum: lăsat singur, motorul schimbă singur mișcarea, iar fereastra trebuie să afle.
#[tauri::command]
fn stare(comun: State<Comun>) -> Stare {
    blocheaza(&comun.motor).stare().clone()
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

/// Aparat necunoscut: valorile canalelor, de la adresa dată, pleacă spre cutie așa cum sunt.
#[tauri::command]
fn pune_necunoscut(comun: State<Comun>, adresa: usize, valori: Vec<u8>) {
    let adresa = adresa.clamp(1, 512);
    let mut valori = valori;
    valori.truncate(513 - adresa);
    *blocheaza(&comun.necunoscut) = Some((adresa, valori));
}

#[tauri::command]
fn opreste_necunoscut(comun: State<Comun>) {
    *blocheaza(&comun.necunoscut) = None;
}

/// Notițele despre un aparat necunoscut, ca fișier text în Documente\BeamDeck-notite.
#[tauri::command(async)]
fn salveaza_notite(app: AppHandle, nume: String, text: String) -> Result<String, String> {
    let folder = app.path().document_dir().map_err(|e| e.to_string())?.join("BeamDeck-notite");
    std::fs::create_dir_all(&folder).map_err(|e| format!("Folderul nu a putut fi făcut: {e}"))?;
    let curat: String = nume.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c }).collect();
    let curat = curat.trim();
    let cale = folder.join(format!("{}.txt", if curat.is_empty() { "Aparat necunoscut" } else { curat }));
    std::fs::write(&cale, text).map_err(|e| format!("Fișierul nu a putut fi scris: {e}"))?;
    Ok(cale.display().to_string())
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
        // La pornirea aplicației, beam-urile stau pe loc și niciun joc nu merge, afară de momentul pornit.
        (
            s.eveniment.clone(),
            Miscare { pornita: false, ..s.miscare.clone() },
            s.jocuri.clone().opreste(),
            Momente { momente: s.momente.clone(), moment: s.moment, proprii: s.momente_proprii },
            s.secvente.clone(),
            (m.profil().id.clone(), m.profil().culori.clone()),
            s.aparate.iter().map(|a| a.adresa).collect::<Vec<_>>(),
            m.salvate(),
            (m.stare_instalatie().wash, m.asezare().to_vec()),
        )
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
        if acum.3 != salvat.3 && scrie(&folder.join(MOMENTE), &acum.3).is_ok() {
            salvat.3 = acum.3;
        }
        if acum.4 != salvat.4 && scrie(&folder.join(SECVENTE), &acum.4).is_ok() {
            salvat.4 = acum.4;
        }
        if acum.5 != salvat.5 && scrie(&folder.join(fisier_culori(&acum.5 .0)), &acum.5 .1).is_ok() {
            salvat.5 = acum.5;
        }
        if acum.6 != salvat.6 && scrie(&folder.join(ADRESE_SALVATE), &acum.6).is_ok() {
            salvat.6 = acum.6;
        }
        if acum.7 != salvat.7 && scrie(&folder.join(APARATE), &acum.7).is_ok() {
            salvat.7 = acum.7;
        }
        if acum.8 .0 != salvat.8 .0 && acum.8 .0.as_ref().is_none_or(|w| scrie(&folder.join(WASH), w).is_ok()) {
            salvat.8 .0 = acum.8 .0.clone();
        }
        if acum.8 .1 != salvat.8 .1 && scrie(&folder.join(ASEZARE), &acum.8 .1).is_ok() {
            salvat.8 .1 = acum.8 .1;
        }
    }
}

/// Bucla motorului, pe firul ei: 40 de cadre pe secundă, indiferent ce face fereastra.
fn bucla(comun: Comun) {
    // Cât merge BeamDeck, laptopul nu adoarme și ecranul nu se stinge: luminile merg ore întregi singure.
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
        SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
    }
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
        // Fără licență, cutia (dacă a mai rămas pornită de la o licență scoasă) primește doar zerouri.
        let mut spre_cutie = if comun.cu_licenta.load(Ordering::SeqCst) { cadru } else { [0; 512] };
        if let (true, Some((adresa, valori))) = (comun.cu_licenta.load(Ordering::SeqCst), blocheaza(&comun.necunoscut).as_ref()) {
            spre_cutie[adresa - 1..adresa - 1 + valori.len()].copy_from_slice(valori);
        }
        *blocheaza(&comun.cadru) = spre_cutie;

        if let Some(canal) = blocheaza(&comun.simulator).as_ref() {
            if trimis != Some(cadru) {
                let _ = canal.send(InvokeResponseBody::Raw(cadru[..folosite].to_vec()));
                trimis = Some(cadru);
            }
        }
    }
}

/// Reglajele salvate, puse pe o instalație nouă (la pornire sau după o licență nouă), înainte să fie folosită.
fn incarca(m: &mut Instalatie, folder: &Path) {
    if let Some(g) = citeste::<Vec<GrupSalvat>>(&folder.join(APARATE)) {
        m.pune_salvate(&g);
    }
    // Întâi culorile calibrate: tot ce urmează (jocuri, momente) le folosește.
    let id = m.profil().id.clone();
    if let Some(c) = citeste::<Vec<Culoare>>(&folder.join(fisier_culori(&id))).or_else(|| citeste(&folder.join(CULORI_VECHI))) {
        m.pune_culori(c);
    }
    if let Some(a) = citeste::<Vec<usize>>(&folder.join(ADRESE_SALVATE)) {
        m.pune_adresele(&a);
    }
    if let Some(e) = citeste(&folder.join(EVENIMENT)) {
        m.pune_eveniment(e);
    }
    if let Some(w) = citeste::<StareWash>(&folder.join(WASH)) {
        m.pune_wash(w);
    }
    // Ultima: se potrivește cu ce aparate sunt folosite azi (citite mai sus).
    if let Some(a) = citeste::<Vec<LocAparat>>(&folder.join(ASEZARE)) {
        m.pune_asezare_salvata(a);
    }
    if let Some(x) = citeste::<Miscare>(&folder.join(MISCARI)) {
        m.misca(Miscare { pornita: false, ..x });
    }
    if let Some(j) = citeste::<Jocuri>(&folder.join(JOCURI)) {
        m.joaca(j.opreste());
    }
    if let Some(x) = citeste::<Momente>(&folder.join(MOMENTE)) {
        m.pune_momente(x.momente, x.moment, x.proprii);
        // O repornire (și una din greșeală, în mijlocul petrecerii) continuă cu momentul de dinainte.
        if let Some(i) = m.stare().moment {
            m.alege_moment(i);
        }
    }
    if let Some(s) = citeste::<Vec<Secventa>>(&folder.join(SECVENTE)) {
        m.pune_secvente(s);
    }
}

/// Firul cutiei DMX: doar cu licență (în modul demo spre lumini nu iese nimic) și o singură dată.
fn porneste_cutia(app: &AppHandle, comun: &Comun) {
    if comun.cutie_pornita.swap(true, Ordering::SeqCst) {
        return;
    }
    let (app, comun) = (app.clone(), comun.clone());
    let _ = std::thread::Builder::new().name("cutie-dmx".into()).spawn(move || {
        cutie::bucla(comun.cadru.clone(), comun.preferinta.clone(), |s| {
            let mut acum = blocheaza(&comun.cutie);
            if *acum != s {
                *acum = s.clone();
                let _ = app.emit("cutie", s);
            }
        })
    });
}

#[cfg(windows)]
fn mesaj(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null_mut(), w(text).as_ptr(), w("BeamDeck").as_ptr(), MB_ICONERROR) };
}

/// Fără meniul de sistem din tastatură (Alt+Space, sau Alt singur): Alt e Pulsația și Space e strobo,
/// iar meniul Windows ar fura tastatura în mijlocul evenimentului. Meniul cu mouse-ul (clic pe iconiță) rămâne.
#[cfg(windows)]
fn fara_meniul_din_tastatura(f: &tauri::WebviewWindow) {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SC_KEYMENU, WM_SYSCOMMAND};
    unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _date: usize) -> LRESULT {
        if msg == WM_SYSCOMMAND && (wp & 0xFFF0) as u32 == SC_KEYMENU {
            return 0;
        }
        unsafe { DefSubclassProc(h, msg, wp, lp) }
    }
    if let Ok(h) = f.hwnd() {
        unsafe { SetWindowSubclass(h.0 as HWND, Some(proc), 1, 0) };
    }
}

fn main() {
    if tauri::webview_version().is_err() {
        #[cfg(windows)]
        mesaj("Pe acest calculator lipsește componenta Microsoft Edge WebView2.\n\nDescarc-o gratuit de la Microsoft (developer.microsoft.com/microsoft-edge/webview2), instaleaz-o și pornește din nou BeamDeck.");
        return;
    }
    let comun = Comun {
        // Până citim licența (în setup), aparatele demo; nimic nu iese spre lumini înainte de ea.
        motor: Arc::new(Mutex::new(instalatia(None).expect("configurațiile demo"))),
        simulator: Arc::default(),
        cadru: Arc::new(Mutex::new([0; 512])),
        preferinta: Arc::default(),
        cutie: Arc::default(),
        licenta: Arc::default(),
        eroare_licenta: Arc::default(),
        cutie_pornita: Arc::default(),
        cu_licenta: Arc::default(),
        necunoscut: Arc::default(),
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
                #[cfg(windows)]
                if let Some(f) = app.get_webview_window("main") {
                    fara_meniul_din_tastatura(&f);
                }
                let folder = app.path().app_config_dir()?;
                // Licența decide aparatele; una stricată sau a altui program lasă aplicația în modul demo.
                let licenta = licenta_salvata(&folder).unwrap_or_else(|e| {
                    *blocheaza(&comun.eroare_licenta) = Some(e);
                    None
                });
                let (mut m, licenta) = match licenta.as_ref().map(|l| instalatia(Some(l))) {
                    Some(Ok(m)) => (m, licenta),
                    Some(Err(e)) => {
                        *blocheaza(&comun.eroare_licenta) = Some(format!("Licența are o configurație pe care această versiune n-o cunoaște ({e}). Descarcă versiunea nouă a programului."));
                        (instalatia(None).expect("configurațiile demo"), None)
                    }
                    None => (instalatia(None).expect("configurațiile demo"), None),
                };
                incarca(&mut m, &folder);
                *blocheaza(&comun.motor) = m;
                let cu_licenta = licenta.is_some();
                *blocheaza(&comun.licenta) = licenta;
                let pentru_salvare = comun.clone();
                std::thread::Builder::new()
                    .name("salvare".into())
                    .spawn(move || bucla_salvare(pentru_salvare, folder))?;
                if cu_licenta {
                    comun.cu_licenta.store(true, Ordering::SeqCst);
                    porneste_cutia(app.handle(), &comun);
                }
                Ok(())
            }
        })
        .manage(comun)
        .invoke_handler(tauri::generate_handler![
            porneste, aplica, misca, stinge, porneste_test, canal_test, opreste_test, lampa, alege_cutia, lista_usb,
            pune_eveniment, arata, joaca, tine, tine_pulsatie, schimba_tempo, adauga_licenta, activeaza_licenta, scoate_licenta, pune_necunoscut, opreste_necunoscut, salveaza_notite, reseteaza_pozitiile, alege_moment, salveaza_moment,
            redenumeste_moment, stare, sterge_moment, insereaza_moment, muta_moment, pune_variante, pune_culori_moment,
            ecran_complet, pozitie_fixa, calibreaza_culori, culori_din_manual, pune_adresele, gaseste, foloseste, stare_instalatie, pune_wash, blinder, pune_asezare, gaseste_in, fixeaza, porneste_secventa, opreste_efectele, pune_tempo, rulare, pune_secventa
        ])
        .run(tauri::generate_context!())
        .expect("pornirea ferestrei");
}
