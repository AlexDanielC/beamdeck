# Soft de control lumini DMX – planul proiectului (nume nedecis)

> Document viu: se actualizează la fiecare decizie. Nicio etapă nu începe fără acordul lui Alex.

## 1. Ideea
O aplicație nouă, făcută de la zero, pentru **show de lumini LIVE** la evenimente (nunți, botezuri, majorate, concerte). Pornește de la beam-urile 7R Beam 230, dar e gândită ca **produs generic, vandabil** și altor firme, cu alte modele de aparate.
Luminile trebuie să poată merge singure ore întregi; cine vrea, trece pe la laptop și face show.

## 2. Decizii luate (19.12.2026)
| Subiect | Decizie |
|---|---|
| Depozit | **Privat** (schimbat din public) |
| Cod | De la zero, în stilul de comenzi cunoscut în domeniu; nimic copiat din softul vechi sau din proiectul cumpărat |
| Nume | Generic, **fără GMN**; firma își pune logo-ul propriu în aplicație |
| Platformă | **Windows 10–11**, inclusiv laptopuri vechi și slabe; Mac – eventual mai târziu |
| Livrare | **Un singur `.exe`, fără installer**, dacă se poate |
| Aparate la început | **4 × 7R Beam 230**; fără bare LED. Alte modele se pot adăuga ulterior |
| Cutia DMX | Încercăm să rămână cea actuală (model neconfirmat) |
| Mod de lucru | **Doar LIVE**, fără programări pe piese |
| Momente | Butoane care schimbă tot: Primul dans, Dans lent / Blues, Club, Manele etc. |
| Scurtături | Taste pentru strobo, blitz și alte efecte de moment |
| Limite de mișcare | Da, pe evenimentul curent; nu se păstrează la următorul |
| Ghid | În aplicație; un clic duce la opțiune și o evidențiază. Texte scurte de ajutor unde e cazul |
| Tema | Întunecată implicit, cu variantă deschisă |
| Controller MIDI | Da, la un moment dat; mouse-ul și tastatura trebuie să fie suficiente |
| Spre final | Sincron cu muzica, control de pe telefon, mașina de baloane cu fum (DMX) |
| La final | **Licență cu plată unică** + perioadă de probă |
| Termen | Fără; softul vechi se folosește până când acesta e pregătit |

## 3. Aparatele și montajul
Adrese de start: beam 1 = **1**, beam 2 = **17**, beam 3 = **33**, beam 4 = **49** (16 canale fiecare). Se păstrează la fiecare eveniment, dar se pot schimba.
- Cu 2 beam-uri se folosesc mereu 1 și 2.
- Fiecare beam poate fi **pe schelă** (atârnat) sau **pe case** (în picioare, mișcări inversate), în orice combinație.
- Înălțimea diferă de la o sală la alta.

Canale (din profilul vechi, DE CONFIRMAT pe aparat): 1 culoare · 2 shutter/strobe · 3 dimmer · 4 gobo · 5 prismă · 6 rotire prismă · 7 nefolosit · 8 frost · 9 focus · 10 pan · 11 pan fin · 12 tilt · 13 tilt fin · 14 macro · 15 reset · 16 lampă.

Beam-urile „230 7R” sunt fabricate de mai multe firme, cu tabele DMX diferite. Profilul trebuie verificat valoare cu valoare pe aparatul real, prin ecranul de test.

## 4. Propuneri (de aprobat)
- **Tehnic:** motor în Rust + interfață web în Tauri: un `.exe` mic, potrivit pentru laptopuri slabe. Motorul DMX rulează separat de interfață.
- **Efecte, nu liste de pași:** formă + viteză + mărime + centru + decalaj, pe 16 biți.
- **Straturi independente:** poziție/mișcare, culoare, gobo, prismă, intensitate, strobo.
- **„Evenimentul de azi”:** câte beam-uri, schelă sau case, limite. Butonul „Eveniment nou” le șterge. Se păstrează la o repornire accidentală.
- **Mers nesupravegheat:** laptopul nu adoarme, cutia DMX se reconectează singură, la repornire se reia ultima stare.
- **Simulator** ușor, care se poate opri pe laptopurile slabe.
- **Licență verificabilă fără internet**, legată de calculator.

## 5. Etape (de aprobat)
| Versiune | Etapă | Cere beam-uri? |
|---|---|---|
| 0.1.0 | Fereastra aplicației, motorul DMX și simulatorul cu 4 beam-uri | nu |
| 0.2.0 | Conectarea cutiei DMX + ecranul de test al canalelor, profilul corect al lui Beam 230 | **da** |
| 0.3.0 | „Evenimentul de azi”: 2 sau 4 beam-uri, schelă / case, centrare, limite | da, la final |
| 0.4.0 | Mișcări cu reglaje live | da, la final |
| 0.5.0 | Culori, gobo, prismă, jocuri de lumini, strobo, blitz | da, la final |
| 0.6.0 | Modul Utilizare: momente, scurtături, mers nesupravegheat | da, la final |
| 0.7.0 | Modul Editare + Ghidul cu evidențiere | nu |
| 0.8.0 | Adăugarea altor aparate, logo-ul firmei, controller MIDI | parțial |
| 0.9.0 | Probe de câteva ore, pe ambele laptopuri vechi | **da** |
| 1.0.0 | Primul eveniment, cu softul vechi ca rezervă | da |
| după 1.0 | Mașina de baloane, telefon, sincron cu muzica, licență și perioadă de probă, semnătură digitală, Mac | – |

## 6. De stabilit
Numele · modelul cutiei DMX · marca exactă a beam-urilor · procesorul și memoria laptopurilor.
