# BeamDeck – planul proiectului

> Document viu: se actualizează la fiecare decizie. Nicio etapă nu începe fără acordul lui Alex.

## 1. Ideea
O aplicație nouă, făcută de la zero, pentru **show de lumini LIVE** la evenimente (nunți, botezuri, majorate, concerte). Pornește de la beam-urile 7R Beam 230, dar e gândită ca **produs generic, vandabil** și altor firme, cu alte modele de aparate.
Luminile trebuie să poată merge singure ore întregi; cine vrea, trece pe la laptop și face show.

## 2. Decizii luate (19.12.2026)
| Subiect | Decizie |
|---|---|
| Depozit | **Public**; exe-ul de test se descarcă din Releases (26.12.2026) |
| Cod | De la zero, în stilul de comenzi cunoscut în domeniu; nimic copiat din softul vechi sau din proiectul cumpărat (excepție: mișcările lui Toni, mai jos) |
| Nume | **BeamDeck**, generic, **fără GMN**; firma își pune logo-ul propriu în aplicație |
| Platformă | **Windows 10–11**, inclusiv laptopuri vechi și slabe; Mac – eventual mai târziu |
| Livrare | **Un singur `.exe`, fără installer**, dacă se poate |
| Aparate la început | **4 × 7R Beam 230**; fără bare LED. Alte modele se pot adăuga ulterior |
| Cutia DMX | Încercăm să rămână cea actuală (model neconfirmat) |
| Mod de lucru | **Doar LIVE**, fără programări pe piese |
| Momente | Butoane care schimbă tot: Primul dans, Dans lent / Blues, Club, Manele etc. **Hotărât la 21.12.2026:** pornim cu Primul dans, Intrarea mirilor, Dans lent / Blues, Club, Manele, Masă, Tort; **termeni generici** (și botezuri, majorate): „Primul dans”, nu „Dansul mirilor”; stau într-o filă a panoului de jos; tastele 1–9; se salvează cu butonul „Salvează în moment” (și „+ Moment nou”, maxim 15). **De la 0.8.0** (hotărât la 21.12.2026): și Hora / Populară, Disco / Retro, Rock, Ursitoare; fără „Majorat” (îl acoperă Club); Tort mereu ultimul. Un moment schimbă **strict mișcarea și culorile** (cerut la 21.12.2026): prisma, gobo, intensitatea, difuzul, claritatea, jocul de lumini și direcția nu se ating (**confirmat la 22.12.2026:** direcția rămâne a sălii, nu intră în moment). **Primul dans e mereu alb**, aproape de mijlocul ringului; Blues: roz și crem |
| Scurtături | Taste pentru strobo, blitz și alte efecte de moment. **Aceleași ca în LumiDMX** (21.12.2026): Space = strobo, Shift = strobo alb, Ctrl = blitz; T = tap |
| Mișcările lui Toni Cluj | Alex deține drepturile asupra proiectului (21.12.2026). **Toate 21 sunt incluse direct în program**, în lista de mișcări (cerut la 21.12.2026, în locul importului), corectate doar unde trebuie (16 biți, drum lin) și **centrate unde stau beam-urile, implicit jos pe ring**, nu sus ca în proiect. Fișierul .x1 nu intră în depozit. Pe lângă ele, mișcări proprii BeamDeck în același stil |
| Blackout | Stinge tot, pune totul pe pauză, beam-urile stau drepte; la revenire se aprind când au ajuns la loc. **Motoarele nu se opresc**: după oprire, beam-ul trebuie resetat ca să-și regăsească poziția, iar resetul nu se trimite niciodată automat |
| Limite de mișcare | Da, pe evenimentul curent; nu se păstrează la următorul |
| Ghid | În aplicație; un clic duce la opțiune și o evidențiază. Texte scurte de ajutor unde e cazul. **Ales la 21.12.2026:** panoul „Ajutor” (butonul „?”), cu întrebări scurte; clicul arată butonul și răspunsul lângă el |
| Modul Editare | În mod obișnuit merge tot, doar momentele nu se salvează, șterg sau mută; „Editează momentele” le deschide. **Fără PIN** (renunțat la 22.12.2026: nimeni nu umblă la laptop, iar pentru colegi ar fi complicat). Numele momentelor nu se editează: în moment se schimbă doar mișcarea și culorile, cu vitezele lor. Ștergerea fără confirmare, cu „Anulează” câteva secunde; ordinea prin tragere; variantele alese de mână |
| Numele | **Hotărât la 22.12.2026:** numele oficial e **BeamDeck DMX** (există și alte produse BeamDeck, iar „DMX” spune din prima despre ce e vorba). Pe logo scrie doar **BeamDeck**. Logo-ul are o variantă clasică și una distinctă, landscape, iar sigla aplicației are beam-uri în spate, ca acum. Branding kit-ul îl face Alex cu Claude.ai (0.10.0) |
| Tema | Întunecată implicit, cu variantă deschisă; se schimbă dintr-un comutator mic (lună/soare) |
| Bara de sus | **Hotărât la 22.12.2026:** premium, cu iconițe; paginile se numesc **Control live**, **Setup eveniment**, **DMX și teste**; **Blackout mereu evidențiat** (cel mai important buton); tema = comutator mic; „Ajutor” scris lângă iconiță; logo-ul se face separat, mai târziu |
| Controller MIDI | Da, la un moment dat; mouse-ul și tastatura trebuie să fie suficiente |
| Spre final | Sincron cu muzica, control de pe telefon, mașina de baloane cu fum (DMX) |
| Tehnic | **Tauri + Rust** (aprobat): un `.exe` mic, potrivit pentru laptopuri slabe |
| Laptopuri | Reperul: Windows 10, 8 GB RAM, procesor vechi |
| Limbă | Română; pregătită pentru engleză mai târziu |
| Lăsat singur | **Variază lent** (ales la 21.12.2026): după 10 minute fără atingere, la fiecare 4 minute trece la următoarea mișcare din variantele momentului; culorile rămân. Laptopul nu adoarme cât merge BeamDeck; după o repornire, revine pe ultimul moment |
| La final | **Licență pe firmă, cu plată unică**, 2–3 calculatoare + perioadă de probă |
| Ce se vinde | Aplicația + o configurație la alegere, la preț standard. **Contra cost în plus:** alte configurații, modificări la cerere (interfață, culori, jocuri, poziții), controllere MIDI |
| Termen | Fără; softul vechi se folosește până când acesta e pregătit |

## 3. Aparatele și montajul
Adrese de start: beam 1 = **1**, beam 2 = **17**, beam 3 = **33**, beam 4 = **49** (16 canale fiecare). Se păstrează la fiecare eveniment, dar se pot schimba.
- Cu 2 beam-uri se folosesc mereu 1 și 2.
- Fiecare beam poate fi **pe schelă** (atârnat) sau **pe case** (în picioare, mișcări inversate), în orice combinație.
- Înălțimea diferă de la o sală la alta.

Canale (din profilul vechi, DE CONFIRMAT pe aparat): 1 culoare · 2 shutter/strobe · 3 dimmer · 4 gobo · 5 prismă · 6 rotire prismă · 7 nefolosit · 8 frost · 9 focus · 10 pan · 11 pan fin · 12 tilt · 13 tilt fin · 14 macro · 15 reset · 16 lampă.

Beam-urile „230 7R” sunt fabricate de mai multe firme, cu tabele DMX diferite. Profilul trebuie verificat valoare cu valoare pe aparatul real, prin ecranul de test.

## 4. Cum o construim (aprobat 19.12.2026)
- **Motorul DMX** are firul lui de execuție, separat de interfață: dacă fereastra se blochează, semnalul continuă.
- **Configurațiile (profilurile de aparate) sunt fișiere separate de cod**, ca să poată fi vândute și adăugate individual, legate de licență.
- **Efecte, nu liste de pași:** formă + viteză + mărime + centru + decalaj, pe 16 biți.
- **Straturi independente:** poziție/mișcare, culoare, gobo, prismă, intensitate, strobo.
- **„Setup eveniment”** (fostul „Evenimentul de azi”): câte beam-uri, schelă sau case, limite. Butonul „Eveniment nou” le șterge. Se păstrează la o repornire accidentală.
- **Mers nesupravegheat:** laptopul nu adoarme, cutia DMX se reconectează singură, la repornire se reia ultima stare.
- **Simulator** ușor, care se poate opri pe laptopurile slabe.
- **Licență verificabilă fără internet**, legată de calculator.

## 5. Etape (aprobate 19.12.2026)
| Versiune | Etapă | Cere beam-uri? |
|---|---|---|
| 0.1.0 ✅ | Fereastra aplicației, motorul DMX și simulatorul cu 4 beam-uri | nu |
| 0.2.0 (de verificat pe aparat) | Conectarea cutiei DMX + ecranul de test al canalelor, profilul corect al lui Beam 230 | **da** |
| 0.3.0 (de verificat pe aparat) | „Evenimentul de azi”: 2 sau 4 beam-uri, schelă / case, centrare, limite | da, la final |
| 0.4.0 (de verificat pe aparat) | Mișcări cu reglaje live | da, la final |
| 0.5.0 (de verificat pe aparat) | Culori, gobo, prismă, jocuri de lumini, strobo, blitz | da, la final |
| 0.6.0 (de verificat pe aparat) | Mișcări și culori, runda a doua: mișcările lui Toni incluse în program, mișcări noi legate, moduri, blitz nou, strobo alb, jumătăți de culoare, blackout, resetarea pozițiilor | da, la final |
| 0.7.0 (de verificat pe aparat) | Momente, lăsat singur, laptopul nu adoarme, revenire după repornire | da, la final |
| 0.8.0 ✅ | Modul Editare (șterge, mută, variante; PIN-ul scos în 0.8.1), momente noi, Ajutorul cu evidențiere | nu |
| 0.9.0 ✅ | Interfață: bara de sus refăcută (Control live, Setup eveniment, DMX și teste; Blackout mereu evidențiat), simulator cu mișcarea motoarelor | nu |
| 0.10.0 ✅ | Identitatea: numele BeamDeck DMX, sigla și logo-ul din branding kit (Desktop\BeamDeck_Brand_Kit) | nu |
| 0.11.0 ✅ | Efecte cu clic (rămân pornite), secvențe de efecte pe tempo (Q W E R, editabile), ecran complet F11; după prima probă: gobo-uri reale, focus/difuz reparat (0.10.1) | da, la proba următoare |
| 0.12.0 ✅ | După proba a doua: calibrarea culorilor pe beam-ul real, Curcubeu și Toate culorile lent, strobo/blitz lent, poziții fixe, eticheta Simulator | da, la proba următoare |
| 0.13.0 ✅ | Până la 8 beam-uri, adresele alese din Setup eveniment, Găsește-l | da, la proba următoare |
| 0.13.1 ✅ | Beam-urile adăugate preiau setările primului | – |
| 0.14.0 ✅ | **Fundația pentru tipuri de aparate** (vezi secțiunea 7): motorul și Setup eveniment lucrează cu „configurații”, bifa „folosit azi”; cu doar 7R totul arată ca acum | da, la proba următoare (să meargă exact ca înainte) |
| 0.15.0 ✅ | **Wash-ul** de pe schelă: configurația lui, fila Wash, Blinder, partea lui din momente, efecte comune, simulator; **„Pe schelă”**: ordinea reală a aparatelor | da, la proba următoare |
| 0.16.0 ✅ | **Pulsație** ca efect ținut (tasta Alt) sau cu clic, pe bătăile tap-ului, și în secvențe | da, la proba următoare |
| 0.17.0 ✅ | **BPM scris de mână** (− și +, ținut minte), Tap mutat lângă el, în toate filele | – |
| 0.18.0 ✅ | **Modul demo și licența în aplicație:** demo fără DMX cu informare la pornire, „MOD DEMO (fără DMX)” sus; „Adaugă aparate” cu cod + fișier de licență semnat; secțiunea „Licența”; licența GMN Sound | da (licența pe laptopul de lumini) |
| 0.19.0 ✅ | **Scoate licența de pe acest calculator** (DMX și teste → Licența), înapoi în modul demo | – |
| 0.20.0 ✅ | **Aparat necunoscut** (orice aparat, canal cu canal, cu notițe pentru configurații noi) și **logo-ul firmei** (Personalizare) | da (aparat necunoscut, pe un aparat real) |
| 0.21.0 ✅ | **Panoul de licențe online** (site cu parolă, Cloudflare gratuit, cod în `beamdeck-admin`): clienți, coduri, configurații, calculatoare active, eliberare, fișier de licență, **copie de siguranță** a bazei; activarea cu codul și mutarea pe alt calculator | nu |
| 0.22.0 ✅ | **Descărcarea:** `.exe` simplu (fără installer) în `beamdeck-releases` (public, cu link fix) și **site de prezentare** pe GitHub Pages, cu descărcare directă | nu |
| apoi | Mașina de baloane (configurație), controller MIDI, probe de câteva ore pe ambele laptopuri vechi | parțial |
| 1.0.0 | Primul eveniment, cu softul vechi ca rezervă | da |
| după 1.0 | Telecomanda pe telefon (secțiunea 8), sincron cu muzica, semnătură digitală, Mac | – |

## 7. Varianta comercială (aprobată 30.12.2026)
Programul înlocuiește LumiDMX la noi și se vinde și altor firme.
- **Configurație** = un tip de aparat (beam 7R, wash, mașina de baloane...): canalele, ce știe să facă, desenul din simulator, fila din Control live. O face Alex pentru fiecare client; e semnată, ca să nu poată fi modificată, și **vine cu licența** (nu e blocată în aplicație: aparate noi fără versiune nouă).
- **Licență ONE TIME**, nimic pe abonament. La cumpărare, o configurație gratuită; fiecare în plus se plătește separat. Firma noastră e clientul nr. 1 (configurația 7R). Fără licența unei configurații, aparatul acela nu se poate folosi; cine schimbă aparatele primește configurația nouă și cea veche dispare din program.
- **Pe câte calculatoare:** ales de Alex pentru fiecare client (de obicei 2). Clientul **își mută singur** licența: o activează pe calculatorul nou (internet o dată), iar cel vechi se dezactivează **doar când se conectează la internet**. **Niciodată după un termen**, fără internet merge oricât; dacă serverul nu răspunde, aplicația merge mai departe. Verificarea se face doar la pornire, niciodată în timpul unui eveniment. Mesajele apar în pagină, fără pop-up. (Decizia lui Alex: mai bine scapă o licență decât să-l sune clienții blocați.)
- **Evidența clienților** (pentru Alex): caută după numele firmei și vede codul de licență, configurațiile cumpărate, câte calculatoare are voie și care sunt active acum (cu data ultimei activări); poate elibera un calculator. Datele stau pe serverul de activare, nu în depozit.
- **Cum primește clientul configurațiile (ales 31.12.2026):** doar un **cod de licență**. În Setup eveniment, „Adaugă aparate” → scrie codul → aplicația îl verifică pe internet și **descarcă singură configurațiile cumpărate**, care rămân salvate pe calculator (merg și după restart, fără internet). O configurație cumpărată ulterior: Alex o adaugă la client în evidență, iar la următoarea pornire cu internet apare singură („Configurație nouă: ...”, discret în pagină). **Rezervă pentru cei fără internet:** din evidență se exportă un fișier de licență (semnat, cu configurațiile), clientul apasă „Importă fișier” și i se cere codul. Secțiunea **„Licența”** din „DMX și teste”: numele firmei, configurațiile, „2 din 2 calculatoare”, „Verifică acum”.
- **Setup eveniment → „Aparatele de azi”:** câte un rând pe tip activat (câte bucăți, adrese, unde stau: schelă, case, jos) și bifa **„folosit azi”**: debifat, dispare din Control live și din simulator.
- **Control live:** doar ce e bifat. Fiecare tip în plus are fila lui (ca Momente, Lumini), cu toate reglajele. Momentele au o parte pentru fiecare tip: implicit urmează culorile momentului, dar se pot regla separat și se salvează în moment. Strobo, blitz, Blackout, tap și secvențele merg pentru toate.
- **Configurațiile pe clienți (ales 31.12.2026):** stau într-un folder privat, doar pe calculatorul lui Alex (`Documente\BeamDeck-configuratii`), **niciodată în depozit**: câte un subfolder pe model, fișiere „Model - Client.json” (de ex. `Beam 230 7R\Beam 230 7R - GMN Sound.json`). În aplicație apare numele aparatului, cu „pentru <client>” mic dedesubt. Client nou cu un aparat asemănător (alt brand, mici diferențe): `npm run configuratie -- "Beam 230 7R" "Client X" --din "GMN Sound"` face o copie pe numele lui, se modifică ce e diferit și se testează pe aparatele lui. Depozitul ține doar modelele de bază, fără nume de clienți.
- **Licența GMN Sound** (firma lui Alex) e prima licență din evidență și primește **toate configurațiile făcute acum** (Beam 230 7R, Thunder Wash 600 RGB). Numele firmei apare doar ca nume de client în configurațiile ei; aplicația rămâne fără marcă.
- **Accesul la configurații nu se pierde niciodată:** folderul cu configurații și cheia de semnare au copii în încă două locuri (stick + cloud ales de Alex); o configurație intrată în aplicație nu expiră și nu dispare, nici dacă serverul e oprit; unealta lui Alex poate reface oricând fișierul oricărui client.
- **Securitate:** cheia secretă de semnare stă doar pe calculatorul lui Alex (plus copii pe stick și în cloud) și ca secret pe serverul de licențe; **niciodată în git**, nici în `beamdeck-admin`. Aplicația are doar cheia publică, care verifică semnăturile.
- **Depozitele (decis 31.12.2026):** `beamdeck` = aplicația, **rămâne public** cel puțin încă o lună (vânzarea începe abia anul viitor, după câteva luni de folosit la firmă); `beamdeck-admin` = **privat**: configurațiile clienților, panoul de licențe, uneltele lui Alex; nimic de acolo nu ajunge vreodată în `beamdeck`; `beamdeck-releases` = public, doar `.exe`-ul de descărcat (nu se mai șterge).
- **Fără installer** (decis 31.12.2026): un singur `.exe`, ca acum; un installer nesemnat ar speria clienții cu avertismentele Windows.
- **Modul demo (decis 31.12.2026):** fără licență, aplicația merge cu o configurație demo (beam și wash generice, cu toate funcțiile; funcțiile noi intră singure și în demo), simulatorul arată tot, **spre lumini nu iese nimic** (blocat în motor). Sus scrie „MOD DEMO (fără DMX)”. La fiecare pornire în demo, o informare în mijlocul ecranului explică ce e demo-ul și că fără licență rămâne demo („Încearcă demo-ul” / „Am o licență”).
- **Panoul de licențe (decis 31.12.2026):** site cu parolă, folosit de Alex fără ajutor (de pe calculator sau telefon): adaugă clienți (codul se face singur), caută după firmă, vede configurațiile și calculatoarele active, eliberează un calculator, exportă fișierul de licență, încarcă configurații noi și **descarcă oricând o copie de siguranță cu toată baza** (Alex: să nu se trezească într-o zi fără datele clienților și licențele lor). Același site e serverul de activare pentru aplicații.

## 8. Telecomanda pe telefon (aleasă 30.12.2026, după 1.0)
Opțională; telefonul e doar o telecomandă a aplicației de pe laptop, care trimite în continuare semnalul la lumini.
- **În browser, cu cod QR:** pe laptop apeși „Telefon”, apare un cod QR; îl scanezi și se deschide telecomanda. Nimic de instalat, fără App Store / Google Play; se poate pune pe ecranul principal ca o aplicație. Merge la fel pe iPhone și Android.
- **Pe Wi-Fi local, fără internet.** Wi-Fi-ul sălii nu e de încredere, așa că laptopul poate face el rețeaua (Hotspot mobil din Windows, aplicația ajută la pornire); variantă sigură: un router mic de voiaj lângă laptop. Nu Bluetooth (rază mică, împerechere grea), nu prin internet (lipsă la evenimente, întârziere).
- **Pe telefon doar comenzile de petrecere:** momente, Blackout, strobo/blitz, secvențe Q W E R, tap, intensitate, culori, poziții fixe, pentru toate tipurile de aparate. Setup eveniment, calibrarea și testele rămân pe laptop.
- **Siguranță:** comandă doar telefonul care a scanat codul QR (invitații din aceeași rețea nu pot face nimic). Dacă legătura cade, luminile merg mai departe, iar un strobo ținut pe telefon se oprește singur. Laptopul are ultimul cuvânt; ce se apasă pe unul se vede pe celălalt.
- **Idei pentru mai târziu:** mai multe telefoane odată (de exemplu DJ-ul doar cu strobo, blitz și tap), tabletă cu butoane mai mari, aplicație în magazine doar la cerere (Tauri poate face și aplicații de telefon).
- De stabilit atunci: opțiune plătită separat (ca o configurație) sau inclusă.

## 6. De stabilit
~~Modelul cutiei DMX~~: generică, „USB DMX 512 V1.0”, recunoscută pe loc (proba din 30.12.2026).

**Unde am rămas (22.12.2026, după 0.10.0, urcată pe GitHub):** programul e gata pentru proba pe aparate. Alex revine cu beam-urile; **următorul pas e proba pe beam-uri reale**, apoi probele lungi pe laptopurile vechi.

**La revenire, proba pe beam-uri (în ordine):**
1. **Cutia DMX:** o găsește singur? Ce tip e (Simplă / Pro)? Se notează modelul.
2. **Pagina „DMX și teste”, pe fiecare beam:** canalele, culorile (fiecare culoare din program = culoarea reală?), gobo-urile, prisma și sensul ei de rotire, claritatea (focus), difuzul, strobo, lampa (aprindere/stingere ținând 2 secunde).
3. **Direcția:** sensul stânga–dreapta și sus–jos, pe schelă și pe case; „Resetează pozițiile” = drept în față, jos pe ring?
4. **Culorile speciale:** jumătățile de culoare (între două culori), viteza roții care se rotește singură (canalul de culoare 200–255) și dacă se văd culorile intermediare la schimbare (dacă da, lumina se stinge o clipă la fiecare schimbare).
5. **Blackout:** se stinge pe loc, se așază drepte, iar la „Aprinde la loc” se aprind abia când au ajuns (motorul așteaptă drum/250°/s + 0,1 s; de potrivit cu viteza reală).
6. **Mișcările și momentele pe ring:** fiecare moment pe rând; Primul dans (Ring lent, alb) aproape de mijloc; mișcările clasice centrate pe ring; dacă vreuna iese din sală, se reglează limitele în „Setup eveniment”.
7. **Lăsat singur:** un moment pornit 15–20 de minute fără atingere: variază după 10 minute, laptopul nu adoarme.
8. **Gobo-urile:** se fotografiază cele reale și se înlocuiesc desenele inventate din program.

**De verificat la proba următoare (0.10.1):** cu un gobo pe perete, sliderul Claritate (focus) trebuie să facă imaginea clară/neclară pe toată plaja; butonul Difuz trebuie să facă diferență mare (pornit = ceață, oprit = imagine clară). Din 0.11.0: secvențele Q W E R pe beam-uri, cu tap pe o piesă (blitz pe tempo pe bătăi), strobo/blitz cu clic.
Din 0.12.0: **calibrarea culorilor** pe un beam (toate cele 15, apoi butoanele de culoare pe toate 4), strobo lent (1–8 clipiri/s) și blitz rar, Curcubeu și Toate culorile lent, pozițiile fixe pe ring (în special Focus și Lumina pe ring).
Din 0.14.0: totul merge exact ca înainte (aceleași mișcări, culori, efecte); „Folosite azi” oprit = beam-urile nu mai primesc nimic.
Din 0.13.0: un beam mutat pe altă adresă din aplicație și din meniul lui răspunde; „Găsește-l” clipește beam-ul corect; un beam pus intenționat peste altul nu primește nimic.
Din 0.15.0: **wash-ul** pus pe modul „6 canale 2” și adresa 129 răspunde (dacă modul sau canalele diferă de manual, se corectează configurația); „Găsește-l” îl clipește; culoarea urmează beam-ul de lângă el și momentele (din 0.15.1: lin la Curcubeu, la Toate culorile lent și la trecerea lină; dacă tura de la „lent” pare prea rapidă sau prea lentă, se schimbă un singur număr, `tura_roata`); culoare fixă și intensitate din fila Wash; strobo (lent și rapid), blitz, Blackout și Blinder pe el; **„Pe schelă”**: cu wash-ul pus în ordinea reală, mișcările și blitz-ul pe perechi merg pe locul corect.

**Unde am rămas (31.12.2026, după 0.14.0):** fundația pentru tipuri de aparate e gata: configurații separate, instalația cu grupuri (motorul de beam-uri neschimbat, comenzile comune la toate), cardul „Aparatele de azi” cu „Folosite azi”, calibrarea pe configurație. **Următorul pas: 0.15.0, wash-ul** (de la Alex: modelul și tabelul DMX). De făcut atunci: partea fiecărui tip din momente, așezarea amestecată pe schelă, Control live fără beam-uri (acum grupul de beam-uri e obligatoriu).

**Rămas deschis la 21.12.2026, după 0.6.0:**
- **Momentele (0.7.0, după):** Alex le încearcă și le reglează cu „Salvează în moment”; din 0.8.0 se și șterg, mută și își aleg variantele, în Editare.
- **Pe beam-ul real:** pozițiile de jumătate de culoare (între două culori) și viteza roții care se rotește singură (canalul de culoare 200–255); cât de repede ajung beam-urile la loc după blackout.
- **Proba pe un beam real**, cu pagina „DMX și teste”. De confirmat: sensul stânga–dreapta pe schelă și pe case, canalele, culorile, ce face canalul de claritate, sensul de rotire a prismei.
- **Desenele gobo-urilor** ✅ refăcute după pozele de pe beam-urile reale (0.10.1); roata are 12 gobo-uri, Gobo 1 = cerc plin.
- **Schimbarea culorii pe întuneric:** dacă se văd culorile intermediare ale roții, lumina se stinge o clipă la fiecare schimbare.
