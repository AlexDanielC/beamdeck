<p align="center"><img src="docs/brand/logo-landscape.png" alt="BeamDeck" width="460"></p>

# BeamDeck DMX

**Control DMX în timp real, conceput pentru evenimente:** nunți, botezuri, majorate, petreceri private și corporate. Beam-uri, wash-uri și orice alte aparate de efecte (fum, baloane, confetti, flăcări, sparkulare, lasere), cu **configurații personalizate pentru fiecare client**, pe modelul exact al aparatelor lui.

**🌐 Site:** https://alexdanielc.github.io/beamdeck-releases/ · **⬇ Descarcă:** [BeamDeck.exe](https://github.com/AlexDanielC/beamdeck-releases/releases/latest/download/BeamDeck.exe) (Windows 10 și 11, fără instalare; fără licență merge în modul demo)

BeamDeck DMX transformă fiecare moment al evenimentului într-o singură comandă. Selectezi momentul (Primul dans, Club, Hora...) și aparatele preiau instantaneu mișcarea și culorile potrivite. Apoi rulează autonom, oricât durează momentul, fără ca un operator să fie nevoit să rămână la laptop.

![Interfața principală, cu momentul Hora / Populară activ](docs/capturi/01-ecran-principal.png)

> **Stadiul proiectului, versiunea 0.22.1:** wash-ul, Pulsația, BPM-ul scris de mână, modul demo și licențele (activare doar cu codul, panou de licențe online), descărcarea dintr-un link fix și site-ul de prezentare. Urmează proba pe aparatele reale și probele lungi; până atunci, la evenimente se folosește soluția actuală.

[Istoricul versiunilor](CHANGELOG.md) · [Planul și deciziile](PLAN.md)

**Cuprins:** [Prezentare generală](#prezentare-generală) · [Interfața](#interfața) · [Momentele](#momentele) · [Funcționare autonomă](#funcționare-autonomă) · [Editarea momentelor](#editarea-momentelor) · [Mișcări](#mișcări) · [Culori](#culori) · [Efecte de lumină, strobo și blitz](#efecte-de-lumină-strobo-și-blitz) · [Wash](#wash) · [Secvențe de efecte](#secvențe-de-efecte) · [Blackout](#blackout) · [Panoul de reglaje](#panoul-de-reglaje) · [Setup eveniment](#setup-eveniment) · [Licența și modul demo](#licența-și-modul-demo) · [DMX și teste](#dmx-și-teste) · [Ajutor integrat](#ajutor-integrat) · [Comenzi rapide](#comenzi-rapide) · [Fiabilitate și siguranță](#fiabilitate-și-siguranță) · [Pentru dezvoltare](#pentru-dezvoltare)

---

## Prezentare generală
- **Fără instalare:** un singur fișier executabil, gata de pornire pe orice laptop cu Windows 10 sau 11.
- **Optimizat pentru hardware modest:** rulează fluent și pe laptopuri mai vechi (reper: 8 GB RAM).
- **Control DMX prin USB:** detectează automat interfața DMX (tip Open DMX sau Enttec Pro).
- **Până la 8 × 7R Beam 230**, câte 16 canale fiecare; adresele DMX se aleg din aplicație (implicit 1, 17, 33, 49 și așa mai departe).
- **Wash Cameo Thunder Wash 600 RGB** (până la 4, implicit la adresa 129): urmează culorile beam-urilor, cu fila lui și butonul Blinder.
- **Simulator 3D integrat:** reproduce fidel ce primesc aparatele, inclusiv mișcarea reală a motoarelor. Permite pregătirea și instruirea fără echipament.
- **11 momente predefinite:** pornesc dintr-un clic sau de la tastele 1–9 și pot fi personalizate complet.
- **34 de mișcări**, jocuri de culori, efecte de lumină, strobo și blitz.
- **Persistență completă:** toate reglajele se păstrează de la o pornire la alta.

## Interfața
Interfața este organizată pe patru zone:

1. **Bara de sus:**
   - logo-ul și **starea interfeței DMX**, ca indicator: verde dacă e conectată, galben dacă lipsește (rulează doar simulatorul), roșu la o eroare;
   - **cele trei secțiuni ale aplicației:**
     - **Control live:** tot ce se folosește în timpul evenimentului;
     - **Setup eveniment:** configurarea montajului;
     - **DMX și teste:** interfața DMX și verificarea aparatelor;
   - **BLACKOUT**, evidențiat permanent ca cea mai importantă comandă;
   - comenzile secundare: afișarea simulatorului (cubul), tema întunecată sau deschisă (comutatorul lună/soare) și **Ajutor**.
2. **Simulatorul 3D:** scena cu aparatele pe schelă, într-o vizualizare fidelă a semnalului transmis. Capetele accelerează și frânează ca aparatele reale. Sub simulator se află:
   - **Beam 1–8 și Toate:** aparatele controlate. Indicatorul fiecăruia arată culoarea curentă.
   - **Strobo, Strobo alb, Blitz și Pulsație:** de la tastatură, active cât tasta e menținută; cu un clic, rămân pornite până la al doilea clic.
   - **Blinder** (când wash-ul e folosit): wash-ul pe alb, la maxim, la fel, ținut sau cu clic.
   - **Secvențele de efecte (Q W E R):** jocuri de strobo și blitz care rulează singure pe tempoul piesei.
3. **Panoul de control:** filele **Momente**, **Mișcare**, **Culori**, **Lumini** și **Wash** (când wash-ul e folosit). Un indicator marchează filele cu efecte active.
4. **Panoul de reglaje:** culoare, intensitate, direcție, gobo, prismă, difuz și claritate, pentru aparatele selectate.

Pe laptopurile cu resurse reduse, simulatorul poate fi ascuns. Controlul luminilor rămâne neschimbat, iar reglajele ocupă tot ecranul.

## Momentele
Momentele sunt comenzile principale din timpul evenimentului. Se activează **dintr-un clic** sau de la **tastele 1–9** (rândul de sus sau tastatura numerică).

| Tasta | Moment | Efect |
|---|---|---|
| 1 | **Primul dans** | Lumină **albă**, mișcarea „Ring lent” la jumătate din amplitudine, concentrată în centrul ringului |
| 2 | **Intrarea mirilor** | Alb, mișcare laterală lentă, aparatele în sensuri opuse |
| 3 | **Dans lent / Blues** | Mișcare fluidă pe ring, **roz și crem** alternativ |
| 4 | **Club** | Acoperă tot ringul, ritm haotic; roșu, albastru, verde și magenta în cascadă |
| 5 | **Manele** | Valul șarpe; roșu, portocaliu, magenta și galben |
| 6 | **Hora / Populară** | Cercuri pe ring; roșu, galben și albastru |
| 7 | **Disco / Retro** | Opt în oglindă; magenta, cyan, galben și verde, ritm alert |
| 8 | **Rock** | Zig-zag; alb și roșu alternativ |
| 9 | **Masă** | Mișcare foarte lentă, nuanțe calme (lavandă, albastru, alb cald) |
| – | **Ursitoare** | Pentru botezuri: stea lentă, lavandă, albastru și cyan |
| – | **Tort** | Toate aparatele convergente spre centru, alb. Poziționat mereu ultimul |

Denumirile sunt generice, potrivite oricărui tip de eveniment. Momentul activ este evidențiat, iar banda colorată a fiecărui moment îi arată paleta.

### Ce controlează un moment
Un moment controlează **exclusiv mișcarea și culorile**, cu parametrii lor:
- viteza și amplitudinea mișcării;
- relația dintre aparate;
- ritmul jocului de culori.

Prisma, gobo-ul, intensitatea, difuzul, claritatea, efectele de lumină și direcția din sală **rămân sub controlul operatorului** și nu se modifică la schimbarea momentului.

## Funcționare autonomă
La multe evenimente, nimeni nu stă permanent lângă laptop. BeamDeck DMX este gândit pentru acest scenariu:

- **Un moment activ rulează nelimitat:** mișcarea se repetă continuu, iar culorile alternează automat după jocul momentului.
- **Variație automată:** după **10 minute** fără nicio interacțiune, momentul trece **la fiecare 4 minute** la o mișcare înrudită (de exemplu, la Hora: Cerc, Cerc larg, Stea 8 ring), ca efectul să rămână dinamic. Paleta de culori se păstrează. Mișcările prin care trece se numesc **variantele** momentului și se configurează din [Editarea momentelor](#editarea-momentelor).
- **Revenire imediată la control:** orice interacțiune oprește variația. Schimbarea genului muzical înseamnă un singur clic pe alt moment.
- **Fără întreruperi:** cât rulează aplicația, laptopul nu intră în repaus și ecranul nu se stinge.
- **Revenire după repornire:** la o repornire neprevăzută, luminile revin automat la ultimul moment activ.

**Exemplu:** o oră și jumătate de horă, fără operator. Aparatele descriu cercuri pe ring, cu culorile în cascadă. După 10 minute, mișcarea alternează gradual între cercuri ample, stea și cerc, până la următoarea schimbare de moment.

## Editarea momentelor
Pentru a preveni modificările accidentale în timpul evenimentului, momentele se editează doar în modul **„Editează momentele”** (fila Momente, dreapta jos). Modul se închide cu **„Gata cu editarea”** și e mereu închis la pornirea aplicației.

![Editarea momentelor](docs/capturi/02-editare.png)

- **Salvează în moment:** mișcarea și culorile configurate în filele Mișcare și Culori se salvează într-un moment existent, cu toți parametrii lor. Numele momentului rămâne neschimbat.
- **+ Moment nou:** creează un moment nou din configurația curentă, cu un nume la alegere. Încap până la 15 momente.
- **Ștergere:** butonul × elimină momentul, cu posibilitatea de **„Anulează”** câteva secunde.
- **Reordonare:** momentele se mută prin tragere cu mouse-ul. Tastele 1–9 urmează noua ordine.
- **Culorile momentului** (butonul cu paletă): editorul complet de culori.
  - jocul de culori și culorile, în ordine;
  - culori întregi sau jumătăți;
  - viteza și trecerea lină;
  - sau, cu „Fără joc”, o singură culoare pentru toate aparatele.
  
  Modificările se aplică instantaneu dacă momentul este activ.
- **Mișcările momentului** (butonul cu săgeți): toate mișcările disponibile.
  - Cea marcată cu chenar este **mișcarea principală**; celelalte selectate sunt **variantele** folosite în funcționarea autonomă.
  - Dacă se elimină mișcarea principală, următoarea selectată îi ia locul, cu aceeași amplitudine și viteză relativă.

![Mișcările momentului Hora / Populară](docs/capturi/03-variante.png)

Momentele nemodificate se actualizează automat cu fiecare versiune nouă. Cele personalizate se păstrează exact cum au fost configurate.

## Mișcări
Fila **Mișcare** cuprinde 34 de mișcări:
- **13 mișcări BeamDeck:** Spre centru, Cerc, Opt, Clepsidră, Stea, Zig-zag, Val, Stânga–dreapta, Sus–jos, Evantai, Foarfecă, Tot ringul, Plimbare.
- **21 de mișcări clasice:** Cerc față, Primul dans, Slow Move, Infinit 8, Valul șarpe, Stea magică, Caracatiță, Blues 8 ring și altele.

**„Pe loc”** oprește mișcarea. Toate mișcările sunt centrate pe poziția curentă a aparatelor, implicit pe ring.

![Fila Mișcare](docs/capturi/04-miscare.png)

- **Viteză, Mărime, Între beam-uri:** ritmul, amplitudinea figurii și decalajul dintre aparate. La mișcările clasice, viteza și mărimea se exprimă în procente din original.
- **Sincronizarea aparatelor** (la mișcările BeamDeck):
  - **Împreună:** aceeași figură, fiecare aparat pe urma celui anterior;
  - **Oglindă:** aparatele din stânga, în oglindă față de cele din dreapta;
  - **Alternativ:** 1 și 3 într-un sens, 2 și 4 în celălalt;
  - **Haotic:** fiecare aparat cu ritm și sens propriu.
- **Valori inițiale:** readuce parametrii mișcării la valorile implicite.
- **BPM și Tap:** sub file, blocul **BPM** arată ritmul piesei (implicit 128). Se poate scrie sau potrivi cu **−** și **+** (ținute, merg repede); aproximativ e suficient. **Tap** (clic sau tasta **T**, de 3–4 ori pe bătaie) îl măsoară și pune bătaia fix pe muzică. Apoi, în Mișcare, Culori sau Lumini, se alege la câte bătăi durează un ciclu. BPM-ul e comun pentru mișcare, culori, Pulsație, Blitz pe tempo și secvențe și se ține minte.

## Culori
O culoare fixă se aplică direct din panoul de reglaje și oprește jocul de culori activ. Fila **Culori** oferă jocurile de culori:

![Fila Culori](docs/capturi/05-culori.png)

- **Toate odată:** toate aparatele își schimbă culoarea simultan.
- **Alternativ:** aparatele 1 și 3 au o culoare, 2 și 4 alta, apoi se inversează.
- **Aleargă:** culoarea se propagă de la un aparat la altul.
- **Roata se rotește:** roata de culori se rotește continuu, cu tranziții între culori.
- **Selecție de 1–4 culori**, în ordinea dorită.
- **Întregi / Jumătăți:** modul „Jumătăți” afișează **două culori în același fascicul**.
- **Viteză** și **Trecere lină:** la schimbarea culorii, lumina se atenuează scurt, pentru o tranziție curată.

Sus în fila Culori sunt două moduri folosite des, cu butoane mari și câte o viteză proprie, ținută minte:
- **Curcubeu:** roata fiecărui aparat trece lin, dus-întors, prin toate culorile, decalat față de vecini și în sens opus lor.
- **Toate culorile, lent:** roata de culori se rotește continuu, încet.

## Efecte de lumină, strobo și blitz
Fila **Lumini** conține efectele de intensitate: **Aprinse** (fără efect), **Pe rând**, **Alternativ**, **Pulsație** și **Aleatoriu**, cu viteză și amplitudine reglabile. Tot aici se reglează viteza efectelor Strobo și Blitz: în prima jumătate a cursorului, strobo e generat de aplicație, între 1 și 8 clipiri pe secundă (valoarea apare sub cursor); în a doua jumătate se folosește stroboscopul aparatului. Blitzul coboară până la o pereche pe secundă.

![Fila Lumini](docs/capturi/06-lumini.png)

**Strobo, Strobo alb, Blitz și Pulsație** funcționează în două feluri:
- **De la tastatură**, sunt active doar cât tasta e menținută: **Space** pentru strobo în culoarea curentă, **Shift** pentru strobo alb, **Ctrl** pentru blitz (aparatele alternativ, câte două), **Alt** pentru pulsație (lumina crește și scade pe fiecare bătaie a piesei, după Tap; bună pe refren). Dacă fereastra își pierde focusul, efectul se oprește.
- **Cu un clic pe buton**, efectul rămâne pornit, iar butonul pulsează; un al doilea clic îl oprește. Rulează un singur efect odată: un clic pe alt efect îl înlocuiește direct. O tastă menținută are prioritate, iar la eliberare revine efectul pornit cu clic.

**Esc** și **Blackout** opresc orice efect sau secvență.

## Wash
Wash-ul luminează larg ringul, de pe schelă. Se pornește din **Setup eveniment**, pe cardul **Wash**: pe aparat se alege modul DMX **„6 canale 2”** și aceeași adresă ca în aplicație (implicit 129).

![Fila Wash, cu wash-ul pe schelă în simulator](docs/capturi/11-wash.png)

Fila **Wash** din Control live:
- **Urmează beam-urile** (implicit): wash-ul ia culoarea beam-ului de lângă el pe schelă și se schimbă odată cu momentul și cu jocurile de culori. La Curcubeu, la „Toate culorile, lent” și la trecerea lină, wash-ul trece lin dintr-o culoare în alta, fără să se stingă.
- **O culoare fixă:** din paleta beam-urilor sau „Alta”, cu orice nuanță. Rămâne până apeși din nou „Urmează beam-urile”.
- **Intensitate:** separată de a beam-urilor.

**Strobo, Strobo alb, Blitz, Blackout, tap-ul și secvențele Q W E R** merg și pe wash. **Blinder** (tasta **B**) îl pune pe alb, la maxim, cât e ținut. **„Salvează în moment”** ține minte și culoarea wash-ului.

## Secvențe de efecte
Pentru momentele energice (prerefren, refren, drop), secvențele înlănțuie automat efectele, fără ca operatorul să rămână la tastatură. Fiecare secvență este o listă de pași, fiecare cu un efect și o durată în măsuri; la final, secvența se oprește și rămâne momentul curent.

| Tasta | Secvența | Pași |
|---|---|---|
| **Q** | Refren | Blitz 4 măsuri → Strobo alb 8 → Strobo 4 |
| **W** | Drop | Strobo alb 4 → Blitz pe tempo 4 |
| **E** | Blitz pe tempo | Blitz pe tempo 8 |
| **R** | Final de piesă | Strobo 2 → Strobo alb 2 → Blitz 4 |

- Durata urmează **BPM-ul** (scris sau bătut cu Tap; implicit 128); după Tap, schimbările de pas cad pe bătaie.
- **Blitz pe tempo** aprinde câte o pereche de aparate pe fiecare bătaie a piesei.
- Butonul secvenței arată pasul curent și o bară de progres; a doua apăsare o oprește, iar altă secvență sau un efect o înlocuiește.
- Secvențele rulează în motorul aplicației, deci sincronizarea rămâne exactă și pe calculatoare modeste.
- În modul **Editare**, un clic pe secvență deschide pașii ei: efectul și durata (1, 2, 4, 8 sau 16 măsuri) fiecărui pas, cu până la 8 pași.

## Blackout
Comanda **BLACKOUT** stinge instantaneu toate aparatele:
- efectele și mișcările se suspendă, iar capetele se aliniază într-o poziție neutră;
- butonul devine roșu, pulsează și afișează **„Aprinde la loc”**;
- la reactivare, aparatele revin exact în pozițiile anterioare și se aprind doar după ce au ajuns, ca deplasarea să nu fie vizibilă.

![Blackout](docs/capturi/07-blackout.png)

## Panoul de reglaje
Reglajele se aplică aparatelor selectate: unul, mai multe sau toate.
- **Culoare** și **Intensitate**.
- **Direcție:** poziționarea prin tragere, cu aliniere automată la centru.
  - Cu **Alt**, poziționarea e liberă; cu săgețile tastaturii și Alt, în pași fini.
  - **Resetează pozițiile** aduce toate aparatele în poziția de bază, pe ring.
  - **Poziții fixe:** Focus, Sus, Față, Jos, Sus/Față/Jos în X și Lumina pe ring (cu difuz). Alegerea uneia oprește mișcarea.
- **Gobo**, inclusiv efectul „Tremurat”.
- **Prismă** (cu rotație), **Difuz** și **Claritate (focus)**.

## Setup eveniment
Configurarea se face o singură dată, la montaj, și se păstrează până la apăsarea **„Eveniment nou”**.

![Setup eveniment](docs/capturi/10-eveniment.png)

- **Aparatele de azi:** câte un card pentru fiecare tip de aparat, cu bifa **„Folosite azi”**; un tip nefolosit nu primește semnal și nu apare în Control live.
- **Număr de aparate:** 1–8. La 2 aparate se folosesc primele două din listă.
- **Adrese DMX:** adresa fiecărui aparat, la fel ca pe ecranul lui; se păstrează de la un eveniment la altul. Suprapunerile de canale sunt semnalate în pagină, iar aparatul suprapus nu primește comenzi până la corectare. **Găsește-l** face aparatul ales să clipească alb 3 secunde, pentru identificare la montaj.
- **Pe schelă:** ordinea aparatelor, de la stânga la dreapta, privite din sală; se trag cu mouse-ul (sau cu săgețile). Mișcările, pozițiile fixe, jocurile și blitz-ul pe perechi țin cont de locul real, iar simulatorul le desenează la fel.
- **Montaj:** fiecare aparat poate fi **pe schelă** (suspendat) sau **pe case** (pe sol), în orice combinație. Mișcările se adaptează automat. Opțiunea „Întoarce stânga–dreapta” e pentru aparatele montate invers.
- **Limite:** zona în care aparatele au voie să proiecteze, ca lumina să nu ajungă în ochii invitaților sau în obiectivul camerelor.
- **Aliniere:** corecția fină a aparatelor montate imperfect.

## Licența și modul demo
- **Fără licență**, programul merge în **modul demo**: se poate încerca tot, cu un beam și un wash de probă, doar în simulator; spre lumini nu iese nimic. Sus scrie „MOD DEMO (fără DMX)”, iar la pornire o informare explică asta.
- **Cu licență:** în **Setup eveniment → Adaugă aparate** se scrie codul de licență: cu internet, licența se activează pe loc; fără internet, se alege și fișierul de licență (de pe pagina licenței). Licența merge pe un număr dat de calculatoare; scoasă de pe unul, locul se eliberează. Aparatele din licență apar singure, iar reglajele de până atunci rămân. Licența se vede în **DMX și teste → Licența**.
- **Scoate licența de pe acest calculator** (DMX și teste → Licența), de exemplu pe un laptop de rezervă: programul trece în modul demo, reglajele rămân.

## DMX și teste
Secțiunea de pregătire și diagnosticare.

![DMX și teste](docs/capturi/11-cutie-test.png)

- **Interfața DMX:**
  - se detectează automat pe USB;
  - tipul ei (Open DMX sau Enttec Pro) se poate alege manual, dacă e nevoie;
  - detaliile tehnice se pot copia, pentru asistență.
- **Lămpile aparatelor:** aprinderea și stingerea cer o apăsare menținută 2 secunde, ca protecție împotriva comenzilor accidentale. **Aceste comenzi nu se trimit niciodată automat.**
- **Testarea aparatelor:** verificarea individuală a culorilor, gobo-urilor și a celorlalte funcții, pe fiecare aparat.
- **Calibrarea culorilor:** roțile de culori diferă de la un lot la altul, așa că valorile din manual nu se potrivesc mereu. Pe canalul Culoare, un cursor fin (cu pași de 1) caută fiecare culoare pe aparatul real; un clic pe numele ei o reține, iar culorile care lipsesc de pe roată se scot. După salvare, toată aplicația folosește valorile găsite; tabelul din manual se poate restabili oricând.
- **Aparat necunoscut** (doar pentru dezvoltare, strict pentru crearea configurațiilor): pentru aparatele fără configurație, fiecare canal (de la o adresă aleasă, până la 64 de canale) se reglează de mână între 0 și 255, cu notițe pe fiecare canal. Notițele se salvează în *Documente\BeamDeck-notite* și din ele se face configurația aparatului. Canalele pornesc de la 0 și se schimbă doar cele mișcate.
- **Personalizare:** logo-ul firmei apare în bara de sus, lângă BeamDeck (PNG, JPG sau SVG).

## Ajutor integrat
Butonul **Ajutor** deschide o listă de întrebări frecvente, de exemplu:
- „Cum dau strobo sau blitz?”
- „Cum sting tot, repede?”
- „Pot să las un moment să meargă singur?”

![Panoul Ajutor](docs/capturi/08-ajutor.png)

La selectarea unei întrebări, aplicația navighează direct la comanda respectivă, o evidențiază vizual și afișează explicația lângă ea.

![Ajutorul evidențiază comanda și afișează explicația](docs/capturi/09-ajutor-arata.png)

## Comenzi rapide
| Tasta | Funcție |
|---|---|
| **1–9** (rândul de sus sau tastatura numerică) | Activează momentul corespunzător |
| **Space** (menținut) | Strobo |
| **Shift** (menținut) | Strobo alb |
| **Ctrl** (menținut) | Blitz |
| **Alt** (menținut) | Pulsație pe bătăile piesei |
| **B** (menținut) | Blinder: wash-ul pe alb, la maxim |
| **Q W E R** | Pornește sau oprește secvențele de efecte |
| **Esc** | Oprește efectele și secvențele; apoi iese din ecranul complet |
| **F11** | Ecran complet (fără bara de activități Windows) |
| **T** | Tap: măsoară BPM-ul și pune bătaia pe muzică |
| **Alt** (cu mouse-ul pe Direcție) | Poziționare liberă; cu săgețile, pași fini (aici nu pornește Pulsația) |

Comenzile rapide sunt dezactivate cât se introduce text.

## Fiabilitate și siguranță
- Aplicația e proiectată pentru utilizare în timp real: **stabilitatea are prioritate față de orice funcție nouă**.
- Interfața nu folosește ferestre care să se suprapună peste controlul luminilor. Mesajele apar discret, în pagină.
- Laptopul nu intră în repaus cât rulează aplicația. După o repornire, luminile revin automat la ultimul moment.
- Comenzile pentru lămpi și pentru resetarea aparatelor **nu se trimit niciodată automat**.
- **De validat pe aparate reale:**
  - canalele, culorile și orientarea (pe schelă și pe case);
  - jumătățile de culoare și viteza roții de culori;
  - claritatea și sensul de rotație al prismei;
  - timpul de revenire după blackout.

  Reprezentările gobo din aplicație sunt provizorii și vor fi înlocuite cu cele reale.

---

## Pentru dezvoltare
Necesare: Node, Rust și Microsoft C++ Build Tools.
```
npm install
npm start        # pornește aplicația în lucru
npm test         # testele motorului + verificarea interfeței
npm run exe      # face BeamDeck.exe, închide versiunea deschisă și o pornește pe cea nouă
```
- `motor/`: starea luminilor, momentele și calculul semnalului DMX (Rust, testabil fără fereastră).
- `src-tauri/`: fereastra și bucla motorului.
- `src/`: interfața și simulatorul (Svelte, Three.js). Întrebările din Ajutor sunt în `src/ghid.ts`.
- `profiluri/`: tabelele de canale ale aparatelor.
- `motor/miscari/clasice.json`: mișcările clasice incluse în program. Sunt scrise din proiectul LumiDMX de unealta din `src-tauri/src/lumidmx.rs`, folosită doar la teste. Proiectul .x1 nu stă în depozit.
- `docs/capturi/`: capturile din această pagină.
