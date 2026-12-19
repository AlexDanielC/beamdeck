# GMN Sound Lights – planul proiectului (nume provizoriu)

> Document viu: se actualizează la fiecare decizie. Nicio etapă nu începe fără acordul lui Alex.

## 1. Ideea
Un soft propriu de control lumini DMX, care înlocuiește softul vechi folosit până acum. Gândit întâi pentru configurația GMN Sound, dar cu posibilitatea de a adăuga alte aparate și configurații.
Două moduri separate: **Utilizare** (la eveniment, nu se poate strica nimic) și **Editare** (ușor de folosit, fără cunoștințe avansate).

## 2. Decizii luate
| Subiect | Decizie |
|---|---|
| Depozit | Public (19.12.2026) |
| Nume | Provizoriu, se schimbă ulterior |
| Cod | De la zero; softul vechi e doar referință pentru nevoi, nu se copiază |
| Platformă | Windows, aplicație `.exe` |

## 3. Configurația actuală (din analiza proiectului existent, DE CONFIRMAT pe aparate)
Un singur univers DMX.

| Aparat | Buc. | Canale | Adrese de start |
|---|---|---|---|
| Beam 7R, tip A | 4 | 16 | 1, 17, 33, 49 |
| Bară LED RGBWA+UV | 3 | 11 | 65, 76, 87 |
| Beam 7R, tip B | 5 | 16 | 98, 114, 130, 146, 162 |

Ordinea pe schelă, de la stânga la dreapta: 98 · 1 · 114 · 17 · 130 · 33 · 146 · 49 · 162 (tipurile B și A alternează).

| Canal | Tip A | Tip B |
|---|---|---|
| 1 | culoare | pan |
| 2 | shutter / strobe | tilt |
| 3 | dimmer | pan fin |
| 4 | gobo | tilt fin |
| 5 | prismă | viteză pan/tilt |
| 6 | rotire prismă | frost |
| 7 | (nefolosit) | shutter / strobe |
| 8 | frost | dimmer |
| 9 | focus | culoare |
| 10 | pan | ajustare culoare |
| 11 | pan fin | gobo |
| 12 | tilt | shake gobo |
| 13 | tilt fin | focus |
| 14 | macro | prismă |
| 15 | reset | rotire prismă |
| 16 | lampă | reset / lampă |

Bara LED: roșu, verde, albastru, alb, amber, UV, dimmer, strobe, macro, viteză macro, fade macro.

## 4. Propuneri (neaprobate încă)
- **Mișcarea ca efect, nu ca listă de pași:** formă + viteză + mărime + centru + decalaj între aparate, fiecare cu un slider și previzualizare live.
- **Mișcare pe 16 biți** (canalele fine folosite mereu).
- **Straturi independente:** mișcare, culoare, gobo, intensitate, strobe.
- **Motorul DMX separat de interfață:** dacă fereastra se blochează, luminile continuă.
- **Simulator 3D**, ca să se poată lucra fără aparate conectate.
- **Calibrare pe fiecare aparat:** centru, sens, limite.
- **Salvare automată cu istoric de versiuni**, fără întrebarea de la închidere.

## 5. Etape propuse (neaprobate încă)
| Versiune | Etapă |
|---|---|
| 0.1.0 | Dovada tehnică: interfața DMX existentă comandă un singur beam |
| 0.2.0 | Motorul și profilurile celor trei tipuri de aparate, testul fiecărui canal, calibrarea |
| 0.3.0 | Simulatorul 3D |
| 0.4.0 | Efectele de mișcare |
| 0.5.0 | Culori, gobo, prismă, lumini, strobe, bare LED |
| 0.6.0 | Modul Utilizare |
| 0.7.0 | Modul Editare |
| 0.8.0 | Configurații multiple și adăugarea de aparate noi |
| 0.9.0 | Probe lungi și repetiție pe schela completă, cu softul vechi ca rezervă |
| 1.0.0 | Primul eveniment |

## 6. De stabilit
Interfața DMX (modelul exact), laptopul de la evenimente, configurația folosită în prezent, controlul fizic (MIDI / tastatură), sincronizarea cu muzica, licența depozitului, numele final.
