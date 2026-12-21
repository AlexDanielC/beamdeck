<p align="center"><img src="docs/brand/logo-landscape.png" alt="BeamDeck" width="460"></p>

# BeamDeck DMX

Program pentru Windows care comandă luminile de tip beam la evenimente, **pe viu**: nunți, botezuri, majorate, petreceri. Apeși pe momentul serii (Primul dans, Club, Hora...) și luminile pornesc singure, cu mișcarea și culorile potrivite. Apoi merg singure cât ține momentul, fără să mai stea cineva lângă laptop.

![Ecranul principal: momentul Hora / Populară pornit](docs/capturi/01-ecran-principal.png)

> **Stadiul de acum (versiunea 0.10.0):** totul merge în simulator, dar **nimic nu a fost încă încercat pe beam-uri adevărate**. Până la proba pe aparate, la evenimente se folosește softul vechi.

[Istoricul versiunilor](CHANGELOG.md) · [Planul și deciziile](PLAN.md)

**Cuprins:** [Pe scurt](#pe-scurt) · [Ecranul principal](#ecranul-principal) · [Momentele](#momentele) · [Lăsat singur](#lăsat-singur-de-exemplu-o-oră-și-jumătate-de-horă) · [Editează momentele](#editează-momentele) · [Mișcări](#mișcări) · [Culori](#culori) · [Lumini, strobo și blitz](#lumini-strobo-și-blitz) · [Blackout](#blackout) · [Panoul din dreapta](#panoul-din-dreapta) · [Setup eveniment](#setup-eveniment) · [DMX și teste](#dmx-și-teste) · [Ajutor](#ajutor) · [Tastele](#tastele) · [Siguranța](#siguranța-la-eveniment) · [Pentru dezvoltare](#pentru-dezvoltare)

---

## Pe scurt
- **Un singur fișier, `BeamDeck.exe`.** Nu se instalează: îl copiezi pe laptop și îl pornești.
- Merge pe **Windows 10 și 11**, și pe laptopuri vechi (reperul: 8 GB RAM, procesor vechi).
- Comandă **4 beam-uri 7R Beam 230** (adresele DMX 1, 17, 33 și 49, câte 16 canale) printr-o **cutie DMX pe USB**. Programul găsește singur cutia.
- **Fără cutie** merge doar simulatorul, ca să poți pregăti sau învăța acasă.
- Tot ce reglezi rămâne ținut minte de la o pornire la alta.

## Ecranul principal
Ecranul are trei părți:

1. **Bara de sus**, de la stânga la dreapta:
   - logo-ul și **starea cutiei DMX**: bulina e verde când cutia e conectată, galbenă când lipsește (atunci merge doar simulatorul) și roșie la o problemă;
   - la mijloc, **cele trei pagini**, cu iconițe:
     - **Control live:** tot ce folosești în timpul evenimentului;
     - **Setup eveniment:** montajul de azi;
     - **DMX și teste:** cutia și verificarea aparatelor;
   - **BLACKOUT**, mereu evidențiat cu roșu, fiindcă e cel mai important buton;
   - uneltele mici: **cubul** (arată sau ascunde simulatorul), **comutatorul cu lună și soare** (tema întunecată sau deschisă) și **Ajutor**.
2. **Mijloc, stânga:** **simulatorul**, o scenă 3D cu beam-urile pe schelă. Arată exact ce trimite programul spre lumini. Capetele se mișcă la fel ca ale beam-urilor adevărate: pornesc, accelerează și frânează, nu sar dintr-un loc în altul. Sub el:
   - **Beam 1–4 și Toate:** alegi pe care le comanzi. Bulina din dreptul fiecăruia arată culoarea pe care o are acum.
   - **Strobo, Strobo alb și Blitz:** merg doar cât le ții apăsate.
3. **Jos:** panoul cu file: **Momente**, **Mișcare**, **Culori**, **Lumini**. Bulina de lângă o filă arată că acolo merge ceva acum.
4. **Dreapta:** culoarea, intensitatea, direcția, gobo-ul, prisma, difuzul și claritatea, pentru beam-urile alese.

Pe laptopurile foarte slabe, **cubul** din dreapta sus ascunde simulatorul. Luminile merg la fel, iar reglajele primesc tot ecranul.

## Momentele
Momentele sunt butoanele pe care le folosești toată seara. **Un clic** (sau **tastele 1–9**, de sus sau din dreapta tastaturii) pornește momentul.

| Tasta | Moment | Ce face |
|---|---|---|
| 1 | **Primul dans** | Mereu **alb**, „Ring lent” la jumătate din mărime, aproape de mijlocul ringului |
| 2 | **Intrarea mirilor** | Alb, stânga–dreapta lent, beam-urile în sensuri opuse |
| 3 | **Dans lent / Blues** | Mișcare lină pe ring, **roz și crem** pe rând |
| 4 | **Club** | Tot ringul, haotic; roșu, albastru, verde și magenta care aleargă |
| 5 | **Manele** | Valul șarpe; roșu, portocaliu, magenta și galben |
| 6 | **Hora / Populară** | Cercuri pe ring; roșu, galben și albastru |
| 7 | **Disco / Retro** | Opt în oglindă; magenta, cyan, galben și verde, repede |
| 8 | **Rock** | Zig-zag; alb și roșu pe rând |
| 9 | **Masă** | Plimbare foarte lentă, culori calme (lavandă, albastru, alb cald) |
| – | **Ursitoare** | Pentru botezuri: stea lentă, lavandă, albastru și cyan |
| – | **Tort** | Toate beam-urile strânse spre centru, alb. Rămâne mereu ultimul |

Numele sunt generice, ca să se potrivească la orice eveniment: „Primul dans”, nu „Dansul mirilor”. Momentul care merge acum are chenar deschis la culoare. Banda colorată de pe fiecare moment arată culorile lui.

### Ce schimbă un moment și ce nu
Un moment schimbă **doar mișcarea și culorile**, cu vitezele lor: viteza și mărimea mișcării, felul în care merg beam-urile unul față de altul și viteza jocului de culori.

**Nu atinge niciodată** prisma, gobo-ul, intensitatea, difuzul, claritatea, jocul de lumini și direcția în care bat beam-urile în sală. Pe acestea le pornești și le reglezi tu, cum crezi. Rămân așa și când schimbi momentul.

## Lăsat singur (de exemplu, o oră și jumătate de horă)
La multe evenimente nu stă nimeni lângă laptop. BeamDeck e făcut pentru asta:

- **Un moment pornit merge singur, cât vrei.** Mișcarea se repetă fără oprire. Culorile se schimbă singure, dacă momentul are joc de culori; Hora, de exemplu, are roșu, galben și albastru.
- **Ca să nu fie mereu la fel:** dacă nu atinge nimeni laptopul **10 minute**, momentul trece **la fiecare 4 minute** la altă mișcare potrivită lui. Hora, de exemplu, trece pe rând prin Cerc, Cerc larg și Stea 8 ring. Culorile rămân ale momentului. Mișcările prin care trece se numesc **variantele** momentului și se aleg în [Editează momentele](#editează-momentele).
- **Orice atingere** a laptopului oprește variația. Dacă se schimbă genul muzicii, apeși alt moment și totul trece pe cel nou.
- **Laptopul nu adoarme** și ecranul nu se stinge cât merge BeamDeck.
- **După o repornire**, chiar și una din greșeală, luminile revin singure pe momentul de dinainte.

Exemplu: pornești **Hora** și pleci de la laptop. Beam-urile fac cercuri pe ring, iar culorile aleargă. După 10 minute trec încet pe cercuri mai largi, apoi pe stea, apoi iar pe cerc. Așa merge până se schimbă muzica.

## Editează momentele
Ca să nu se strice nimic din greșeală în timpul petrecerii, momentele se schimbă doar după ce apeși **„Editează momentele”** (jos, în dreapta filei Momente). Iese cu **„Gata cu editarea”**. Programul pornește mereu cu editarea închisă.

![Editează momentele](docs/capturi/02-editare.png)

- **Salvează în moment:** reglezi mișcarea și culorile cum îți plac (în filele Mișcare și Culori), apoi apeși „Salvează în moment” și alegi momentul. Intră mișcarea și culorile, cu vitezele lor; restul nu. Numele momentului rămâne același.
- **+ Moment nou:** apare când salvezi. Pune ce e acum pe lumini într-un moment nou, căruia îi scrii numele. Încap 15 momente, câte 5 pe rând.
- **× șterge** momentul, fără întrebări. Câteva secunde, jos apare **„Anulează”**, care îl pune la loc.
- **Mutare:** apuci un moment cu mouse-ul și îl tragi peste alt loc. Tastele 1–9 urmează noua ordine.
- **Culorile momentului** (butonul cu paleta de pe moment): același editor ca în fila Culori, adică jocul de culori, culorile în ordine, întregi sau jumătăți, viteza și trecerea lină. Cu „Fără joc” alegi o singură culoare pentru toate beam-urile. Se schimbă doar culorile; dacă momentul merge acum, le vezi pe loc.
- **Mișcările momentului** (butonul cu două săgeți de pe moment): toate mișcările programului, ca butoane. Cea cu chenar e **mișcarea momentului**; celelalte aprinse sunt **variantele**, prin care trece când e lăsat singur. Un clic pe o mișcare aprinsă o scoate. Dacă scoți mișcarea momentului, locul ei îl ia următoarea aleasă, la aceeași mărime și viteză față de original. Ultima nu se poate scoate.

![Variantele momentului Hora / Populară](docs/capturi/03-variante.png)

Momentele pe care nu le-ai schimbat se iau mereu din versiunea nouă a programului, cu tot cu îmbunătățiri. Cele salvate de tine rămân exact cum le-ai făcut.

## Mișcări
Fila **Mișcare** are 34 de mișcări:
- **13 mișcări BeamDeck:** Spre centru, Cerc, Opt, Clepsidră, Stea, Zig-zag, Val, Stânga–dreapta, Sus–jos, Evantai, Foarfecă, Tot ringul, Plimbare.
- **21 de mișcări clasice:** Cerc față, Primul dans, Slow Move, Infinit 8, Valul șarpe, Stea magică, Caracatiță, Blues 8 ring și celelalte.

**„Pe loc”** oprește mișcarea. Toate mișcările se fac în jurul locului în care bat beam-urile, implicit jos pe ring.

![Fila Mișcare](docs/capturi/04-miscare.png)

- **Viteză, Mărime, Între beam-uri:** cât de repede merge, cât de mare e figura și cât de decalate sunt beam-urile unul față de altul. La mișcările clasice, viteza și mărimea sunt în procente din original (100% = ca în original).
- **Cum merg beam-urile unul față de altul** (doar la mișcările BeamDeck):
  - **Împreună:** aceeași figură, fiecare pe urma celui dinainte;
  - **Oglindă:** cele din stânga fac invers față de cele din dreapta;
  - **Alternativ:** 1 și 3 într-o parte, 2 și 4 în cealaltă;
  - **Haotic:** fiecare cu ritmul și sensul lui.
- **Valori inițiale:** readuce reglajele mișcării la cele de pornire.
- **Tap:** apeși de câteva ori în ritmul melodiei (cu mouse-ul sau tasta **T**). Programul află ritmul, iar apoi alegi la câte bătăi face mișcarea o tură. Tap-ul e același pentru mișcare, culori și lumini.

## Culori
Pentru o culoare simplă, apeși pe ea în dreapta: se schimbă la beam-urile alese și oprește jocul de culori, dacă mergea. În fila **Culori** sunt jocurile de culori:

![Fila Culori](docs/capturi/05-culori.png)

- **Toate odată:** toate beam-urile schimbă culoarea deodată.
- **Alternativ:** beam-urile 1 și 3 au o culoare, 2 și 4 alta, apoi invers.
- **Aleargă:** culoarea trece de la un beam la altul.
- **Roata se rotește:** roata de culori se învârte continuu, iar culorile trec una în alta.
- **Alege 1–4 culori, în ordine.** Numerele de pe culori arată ordinea.
- **Întregi / Jumătăți:** „Jumătăți” pune **două culori în același fascicul**, câte o jumătate fiecare.
- **Viteză** (schimbări pe minut) și **Trecere lină:** lumina scade o clipă cât se schimbă culoarea, ca trecerea să fie lină.

## Lumini, strobo și blitz
Fila **Lumini** are jocurile de lumină:
- **Aprinse:** fără joc;
- **Pe rând**, **Alternativ**, **Pulsație**, **Aleatoriu**: cu viteză și cu „Cât scade lumina”.

Tot aici se reglează viteza la Strobo și la Blitz.

![Fila Lumini](docs/capturi/06-lumini.png)

**Strobo, Strobo alb și Blitz** merg doar cât sunt ținute apăsate, cu mouse-ul sau cu tasta lor:
- **Space:** strobo, în culoarea de acum;
- **Shift:** strobo alb;
- **Ctrl:** blitz, beam-urile pe rând, câte două.

Dacă fereastra pierde atenția (de exemplu, treci în alt program), se opresc singure.

## Blackout
Butonul roșu din dreapta sus **stinge tot pe loc**: lumina se stinge, mișcările și jocurile stau pe pauză, iar beam-urile se așază drepte, ca oprite. Cât e blackout, butonul e roșu plin, pulsează și scrie **„Aprinde la loc”**. Apăsat din nou, întoarce beam-urile exact unde erau. Se aprind abia după ce au ajuns la loc, ca să nu se vadă drumul. În simulator se vede cum capetele se întorc, frânează și se opresc, ca în realitate.

![Blackout](docs/capturi/07-blackout.png)

## Panoul din dreapta
Se aplică beam-urilor alese sub simulator: unul, câteva sau Toate.
- **Culoare** și **Intensitate**.
- **Direcție:** tragi punctul ca să îndrepți beam-urile.
  - Punctul se prinde singur de mijloc; cu **Alt** ținut se mută liber.
  - Merge și cu săgețile tastaturii, iar cu Alt face pași mici.
  - **Resetează pozițiile** oprește mișcarea și aduce toate beam-urile drept în față, jos pe ring.
- **Gobo:** desenul din fascicul, plus „Tremurat”.
- **Prismă** (cu rotirea ei), **Difuz** și **Claritate (focus)**.

## Setup eveniment
Se reglează o dată, la montaj. Reglajele rămân până apeși **„Eveniment nou”**.

![Setup eveniment](docs/capturi/10-eveniment.png)

- **Câte beam-uri folosești:** 1–4. Cu 2 beam-uri se folosesc mereu primele două adrese.
- **Montaj:** fiecare beam poate fi **pe schelă** (atârnat) sau **pe case** (în picioare), în orice combinație. Mișcările se întorc singure ca să arate la fel. „Întoarce stânga–dreapta” e pentru beam-ul montat invers.
- **Limite:** tragi colțurile zonei în care au voie să bată beam-urile, ca lumina să nu ajungă în ochii oamenilor sau în cameră.
- **Aliniere:** toate beam-urile bat drept înainte, iar pe cel strâmb îl corectezi.

## DMX și teste
Pentru pregătire și pentru probleme.

![DMX și teste](docs/capturi/11-cutie-test.png)

- **Cutia DMX:**
  - Se caută singură pe USB.
  - Dacă e conectată, dar beam-urile nu reacționează, alegi celălalt tip: Simplă (Open DMX) sau Pro (Enttec Pro).
  - „Copiază detaliile cutiei” e pentru când trebuie trimise mai departe, la o problemă.
- **Lămpile beam-urilor:** aprinderea și stingerea lămpilor merg doar ținând apăsat 2 secunde, ca să nu se întâmple din greșeală. După stingere, lămpile trebuie lăsate să se răcească. **Comenzile pentru lampă nu pleacă niciodată singure.**
- **Testează un beam:** alegi un beam și încerci pe rând culorile, gobo-urile și celelalte funcții, ca să vezi dacă face ce scrie pe buton.

## Ajutor
Butonul **Ajutor** din dreapta sus deschide întrebări scurte, de exemplu:
- „Cum dau strobo sau blitz?”
- „Cum sting tot, repede?”
- „Pot să las un moment să meargă singur?”

![Panoul Ajutor](docs/capturi/08-ajutor.png)

Un clic pe întrebare duce la butonul despre care e vorba, chiar dacă e pe altă filă sau pagină. Butonul **clipește**, iar răspunsul apare lângă el câteva secunde.

![Ajutorul arată butonul și răspunsul](docs/capturi/09-ajutor-arata.png)

## Tastele
| Tasta | Ce face |
|---|---|
| **1–9** (sus sau din dreapta tastaturii) | Pornește momentul cu numărul acela |
| **Space** (ținut) | Strobo |
| **Shift** (ținut) | Strobo alb |
| **Ctrl** (ținut) | Blitz |
| **T** | Tap: ritmul melodiei |
| **Alt** (pe Direcție) | Punctul se mută liber; cu săgețile, pași mici |

Când scrii un nume, tastele nu pornesc nimic.

## Siguranța la eveniment
- Programul e făcut pentru folosit pe viu: **siguranța în funcționare vine înaintea oricărei funcții noi**.
- Fără ferestre care să sară peste program: mesajele apar discret, în pagină.
- Laptopul nu adoarme cât merge BeamDeck. După o repornire, luminile revin pe momentul de dinainte.
- Comenzile pentru lămpi și pentru resetul aparatelor **nu se trimit niciodată automat**.
- **Încă de verificat pe beam-uri adevărate:**
  - canalele, culorile și sensul stânga–dreapta (pe schelă și pe case);
  - jumătățile de culoare și viteza roții;
  - claritatea și sensul în care se rotește prisma;
  - cât de repede revin beam-urile după blackout.
  
  Desenele gobo-urilor din program sunt provizorii și se înlocuiesc cu cele reale.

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
