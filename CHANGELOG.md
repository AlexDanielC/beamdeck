# Istoricul versiunilor

## 0.22.1 – 31.12.2026
- **Alt+Space nu mai deschide meniul Windows** (Restore, Move, Close…): Alt ține Pulsația și Space strobo, deși pot fi apăsate împreună. Nici Alt singur nu mai mută tastatura în meniul ferestrei. Meniul cu mouse-ul, pe iconița din colț, rămâne.

## 0.22.0 – 31.12.2026
- **Descărcarea:** BeamDeck e un singur fișier `.exe`, fără instalare, cu un link care nu se schimbă de la o versiune la alta: https://github.com/AlexDanielC/beamdeck-releases/releases/latest/download/BeamDeck.exe
- **Site de prezentare:** https://alexdanielc.github.io/beamdeck-releases/ – ce face programul, capturi, cum se fac configurațiile (pe măsură, pentru modelul exact al aparatelor fiecărui client), cum începi, întrebări și contact.
- Pagina licenței fiecărui client are și butonul „Descarcă BeamDeck”.

## 0.21.0 – 31.12.2026
- **Activarea doar cu codul:** în Setup eveniment → Adaugă aparate scrii codul și apeși **„Activează licența”**; cu internet, licența vine pe loc de pe serverul de licențe. Fără internet rămâne varianta cu **fișierul de licență** („Fără internet? Folosește fișierul de licență”), pe care clientul îl găsește pe pagina licenței lui.
- Licența merge pe câte calculatoare scrie în ea: dacă e deja pe toate, programul spune clar ce e de făcut.
- **Scoate licența de pe acest calculator** eliberează și locul de pe server, ca licența să poată fi activată pe alt calculator. Fără internet, programul spune că locul se eliberează din panou.
- După activare, programul merge și fără internet (la evenimente nu are nevoie de rețea).

## 0.20.2 – 31.12.2026
- **Testează un beam → canalul Gobo:** scrie câte gobo-uri are configurația și te lasă să cauți mai departe (cursorul sau **+5**). La fiecare gobo nou apeși **„Gobo nou aici”** și scrii cum arată; vezi totalul (de exemplu „14 în configurație · 2 găsite în plus · 16 în total”). Lista se ține minte și intră în raportul copiat, ca să fie adăugată în configurație.

## 0.20.1 – 31.12.2026
- **Aparat necunoscut** scrie clar, sus, că e doar pentru dezvoltare: servește strict la crearea configurațiilor pentru aparate noi și nu are altă utilitate în program.

## 0.20.0 – 31.12.2026
- **Aparat necunoscut** (DMX și teste, lângă „Testează un beam”): pentru un aparat fără configurație. Alegi adresa și câte canale are (până la 64); fiecare canal are cursor 0–255, − și +, valoarea scrisă de mână și o notiță. **„Notează”** scrie valoarea de acum în notiță, ca să adaugi ce face aparatul (de exemplu gobo-urile de după al 14-lea). Toate canalele pornesc de la 0 și se schimbă doar cele pe care le miști (lampa și resetul nu pleacă singure). Notițele se țin minte; **„Salvează notițele”** le scrie în *Documente\BeamDeck-notite*, ca să se facă din ele configurația.
- **Personalizare** (DMX și teste): logo-ul firmei tale apare sus, lângă BeamDeck, și în informările din mijlocul ecranului. PNG, JPG sau SVG; se ține minte pe calculatorul respectiv și se poate scoate oricând.

## 0.19.0 – 31.12.2026
- **Scoate licența de pe acest calculator** (DMX și teste → Licența): de exemplu după ce ai lucrat pe un laptop de rezervă. Ceri o confirmare chiar acolo, fără ferestre în plus; programul trece în modul demo și nu mai trimite nimic spre lumini, iar reglajele rămân. Licența se pune oricând la loc cu codul și fișierul ei.

## 0.18.1 – 31.12.2026
- **După adăugarea licenței**, programul se încarcă din nou și arată o singură dată informarea **„Licență activată”**: pentru ce firmă e, aparatele, codul (de păstrat, pentru alt calculator), pe câte calculatoare și că pentru alte modele de aparate se adaugă o licență nouă, tot din Setup eveniment → Adaugă aparate.
- **Gobo-urile vin din configurație:** fiecare configurație își aduce desenele gobo-urilor (după pozele aparatelor clientului). Demo-ul și configurațiile fără desene au un set standard de 12 gobo-uri. Desenele de până acum, după beam-urile GMN Sound, sunt acum în configurația GMN Sound.

## 0.18.0 – 31.12.2026
Modul demo și licența.
- **Fără licență, programul merge în modul demo:** totul se poate încerca (momente, mișcări, culori, efecte, wash, simulatorul), cu un beam și un wash de probă, dar **spre lumini nu iese nimic** (cutia DMX nici nu e pornită). Sus scrie **„MOD DEMO (fără DMX)”**, iar la fiecare pornire o informare în mijlocul ecranului explică modul demo („Încearcă demo-ul” / „Am o licență”).
- **Setup eveniment → Adaugă aparate:** codul de licență și fișierul primit odată cu el. Licența e semnată: una modificată sau a altui program nu trece, iar un cod greșit e refuzat cu un mesaj clar. Aparatele vin din licență; programul se încarcă din nou singur, cu reglajele de până atunci (momente, eveniment, calibrare). Licența rămâne și după repornire.
- **DMX și teste → Licența:** firma, aparatele, codul și pe câte calculatoare.
- Cu licență, totul merge ca înainte.

## 0.17.2 – 31.12.2026
- **Bula din Ajutor** nu mai dispare după 8 secunde: stă un minut, ca să apuci să citești. O închizi mai devreme cu **×**, cu **Esc** sau cu un clic în altă parte; un clic pe ea nu o închide.

## 0.17.1 – 31.12.2026
- **Ajutor:** grup nou, **„BPM și Tap”**: ce e BPM-ul și ce merge pe el, cum îl pui cu − și +, când și cum dai Tap, BPM scris sau Tap și cum faci mișcarea sau culorile să meargă pe bătăi.
- Butonul Tap de sub BPM e centrat.

## 0.17.0 – 31.12.2026
- **BPM scris de mână:** sub filele din Control live, blocul **BPM** arată ritmul piesei. Îl scrii sau îl potrivești cu **−** și **+** (ținute, merg tot mai repede); se ține minte și după repornire. Schimbarea nu mută bătaia, doar viteza.
- **Tap** stă acum lângă BPM, în toate filele (și în Momente); după primele apăsări scrie „Încă…” până are destule. Tap măsoară BPM-ul și pune bătaia fix pe muzică.
- Straturile care mergeau pe bătăi (de exemplu „o tură la 8 bătăi”) țin pasul cu BPM-ul nou.

## 0.16.0 – 31.12.2026
- **Pulsație**, lângă Strobo și Blitz: lumina pulsează pe bătăile piesei, în culorile și mișcarea de acum, cu vârful pe fiecare bătaie (după Tap; fără tap, la 128 de bătăi pe minut). Merge ca celelalte: cât ții **Alt**, sau pornită cu un clic până la al doilea clic. Pulsează și wash-ul.
- Pe pătratul Direcției, Alt mută în continuare punctul liber, fără să pornească Pulsația.
- Pulsația se poate pune și ca pas în secvențele Q W E R (Editare).

## 0.15.1 – 31.12.2026
Wash-ul trece lin prin culori, cu „Urmează beam-urile” pornit:
- **Curcubeu:** wash-ul trece prin aceleași culori ca beam-ul de lângă el și arată amestecul dintre ele, nu mai sare de la o culoare la alta.
- **Toate culorile, lent:** wash-ul trece lin prin culorile beam-urilor, una în alta, în ritmul lui. Cursorul de viteză îl face mai lent (o tură în 90 de secunde) sau mai rapid (o tură în 6 secunde).
- **Trecere lină** (la Toate, Alternativ, Aleargă): beam-urile se sting scurt la schimbare, iar wash-ul trece direct în culoarea următoare, fără să se stingă.

## 0.15.0 – 31.12.2026
Wash-ul de pe schelă și ordinea reală a aparatelor.
- **Wash-ul** (Cameo Thunder Wash 600 RGB) are cardul lui în **Setup eveniment → Aparatele de azi**: „Folosite azi”, câte folosești (1–4), adresa DMX (implicit 129) cu − și +, **Găsește-l** și modul care trebuie ales pe aparat („6 canale 2”). Dacă își calcă canalele cu un beam, rândul se face roșu.
- **Fila Wash** în Control live: implicit ia culoarea beam-ului de lângă el și se schimbă odată cu momentul; poți alege o culoare fixă (din paleta beam-urilor sau „Alta”) și intensitatea lui.
- **Blinder** (tasta **B**, ținută, sau cu clic): wash-ul pe alb, la maxim.
- **Strobo, strobo alb, blitz, Blackout, tap și secvențele Q W E R** merg și pe wash. **„Salvează în moment”** ține minte și culoarea lui.
- **Pe schelă** (Setup eveniment): tragi aparatele cu mouse-ul în ordinea în care le-ai montat, privite din sală (sau le muți cu săgețile). Wash-ul stă implicit în mijloc. Mișcările, pozițiile fixe, jocurile de culori și blitz-ul pe perechi țin cont de locul real al fiecărui beam. Ordinea se ține minte, și după „Eveniment nou”.
- **Simulatorul** desenează wash-ul, cu lumina lui largă pe ring, colorată după semnalul trimis, și așază aparatele în ordinea de pe schelă.
- Pentru dezvoltare: `npm run configuratie` face configurația unui client nou într-un folder privat, în afara depozitului.

## 0.14.0 – 31.12.2026
Fundația pentru mai multe tipuri de aparate (wash, mașina de baloane și configurațiile clienților vin la etapele următoare).
- În **Setup eveniment**, secțiunea de sus se numește **„Aparatele de azi”** și are câte un card pentru fiecare tip de aparat. Deocamdată e unul: **Beam-uri** (Beam 230 7R), cu câte folosești și adresele lor.
- Bifa **„Folosite azi”** de pe card: oprită, beam-urile nu mai primesc nimic și dispar din Control live, din simulator și din teste. Se ține minte.
- Pe dinăuntru, fiecare tip de aparat vine dintr-o configurație separată (cu loc pentru clientul ei și pentru semnătură, la licențe), are motorul lui, iar Blackout, strobo, blitz, tap și secvențele merg pentru toate. Calibrarea culorilor se ține pe configurație. Setările de până acum se păstrează.
- Beam-urile primesc exact același semnal ca înainte.

## 0.13.2 – 30.12.2026
- **Cursorul nu mai rămâne înghețat pe ecranul complet.** Mouse-ul mergea (butoanele se aprindeau la trecere), dar cursorul rămânea desenat pe loc. Ecranul complet se face acum cu o fereastră fără margini care acoperă tot ecranul, iar bara Windows dispare ca înainte. F11, Esc și butonul merg la fel, iar fereastra revine exact unde și cât era.

## 0.13.1 – 30.12.2026
- **Beam-urile adăugate în timpul funcționării fac ce fac celelalte:** preiau de la Beam 1 culoarea, gobo-ul, prisma și rotirea ei, difuzul, claritatea, intensitatea și direcția. Înainte porneau cu setările de la început (de exemplu fără prismă) și rămâneau așa până le alegeai pe fiecare.

## 0.13.0 – 30.12.2026
Mai multe beam-uri, cu adresele alese din aplicație.
- **Până la 8 beam-uri** în Setup eveniment. Programul pornește tot cu 4; câte folosești se ține minte și rămâne și după „Eveniment nou”.
- **Adresa DMX a fiecărui beam** se schimbă din Setup eveniment, cu − și + sau tastată. Implicit sunt 1, 17, 33, 49, 65, 81, 97, 113. Adresele se păstrează, și după „Eveniment nou”.
- Dacă două beam-uri își calcă canalele, rândul se face roșu și scrie cu cine se suprapune; beam-ul acela nu primește nimic până îi corectezi adresa. „Adrese în ordine” le pune din nou din 16 în 16.
- **Găsește-l**: beam-ul ales clipește alb 3 secunde, iar celelalte se sting, ca să vezi la montaj care aparat e.
- Pe 5–8 beam-uri, mișcările clasice dau fiecărui beam traseul locului cel mai apropiat dintr-un rând de 4 (marginile ca marginile). Mișcările BeamDeck, pozițiile fixe, jocurile și blitzul pe perechi merg pe tot rândul. Pe 1–4 beam-uri totul rămâne ca înainte.
- Simulatorul strânge beam-urile pe schelă ca să încapă toate, iar butoanele Beam 1–8 stau pe un rând.

## 0.12.0 – 30.12.2026
Culori potrivite cu beam-ul real, poziții fixe și strobo mai lent.
- **Calibrarea culorilor** pe pagina „DMX și teste” (beam-ul ales, canalul Culoare): muți cursorul, cu − și + pentru pași de 1, până beam-ul arată o culoare curată, apoi apeși pe numele ei. Dacă o culoare nu există pe roată, apeși × și dispare din program. „Salvează culorile” le păstrează în aplicație; butoanele, jocurile de culori și momentele le folosesc de atunci. „Înapoi la tabelul din manual” anulează calibrarea.
- **Curcubeu** și **Toate culorile, lent**: două butoane mari, sus în fila Culori, fiecare cu viteza lui ținută minte. La Curcubeu, roata fiecărui beam merge lin dus-întors prin toate culorile, decalat, cu vecinii în sensuri opuse.
- **Strobo lent:** prima jumătate a cursorului Strobo clipește de 1 până la 8 ori pe secundă, cât scrie sub el; a doua jumătate e stroboscopul beam-ului. Blitzul poate merge și mult mai rar (până la o pereche pe secundă).
- **Poziții fixe** sub Direcție: Focus, Sus, Față, Jos, Sus/Față/Jos în X și Lumina pe ring (cu difuz). Mișcarea se oprește când alegi una.
- Butonul din dreapta sus care ascunde simulatorul are acum scris „Simulator”.
- Bara de sus nu se mai suprapune pe nicio lățime de fereastră, nici la 1280 px, mărimea cu care pornește: pe ecranele înguste se scurtează întâi textul cutiei DMX.
- Ajutorul are întrebări noi: strobo prea rapid, Curcubeu, calibrarea culorilor.

## 0.11.0 – 30.12.2026
Jocuri de strobo și blitz fără mâna pe tastatură.
- **Strobo, Strobo alb și Blitz cu clic rămân pornite**, iar butonul pulsează; al doilea clic le oprește. De la tastatură (Space, Shift, Ctrl) merg tot doar cât ții tasta. Merge un singur efect odată: clic pe altul îl înlocuiește direct. O tastă ținută trece peste efectul pornit, iar când îi dai drumul, revine el.
- **Secvențe de efecte**, pe tastele **Q W E R** sau cu clic: pași de strobo, strobo alb, blitz și **blitz pe tempo** (câte o pereche pe fiecare bătaie), fiecare ținut câteva măsuri. Merg singure pe tempoul bătut cu T (128 BPM fără tap), cu schimbările pe bătaie, și se opresc la final. Pe buton se vede pasul și o bară de progres.
- Patru secvențe de pornire: Refren, Drop, Blitz pe tempo, Final de piesă. **Pașii se schimbă din Editare** (clic pe secvență): efectul, 1–16 măsuri, până la 8 pași.
- **Esc** oprește orice efect sau secvență; **Blackout** la fel.
- **Ecran complet cu F11** (sau butonul cu colțurile, din dreapta sus): dispare bara Windows. Se iese cu F11 sau Esc.
- Bara de sus se strânge puțin pe ecranele de 1366 px, ca meniul să nu atingă Blackout.

## 0.10.1 – 30.12.2026
După prima probă pe beam-urile reale.
- **Gobo-urile sunt desenate după pozele de pe beam-urile noastre**, atât pe butoane, cât și în simulator.
- Roata are **12 gobo-uri**, nu 17 cum scria în manual (de la al 13-lea modelele se repetă). Gobo 1 e cercul plin, care arată la fel ca fără gobo.
- Butoanele gobo-urilor stau pe două rânduri egale.
- **Claritatea (focus) și difuzul:** când difuzul e oprit, se trimite acum 0 pe canalul lui, ca în LumiDMX. Înainte se trimitea 63, iar pe beam-urile reale difuzul rămânea pornit puțin: focusul părea că nu face nimic și diferența dintre cu și fără difuz era mică. La fel pentru prisma oprită și prisma fixă.

## 0.10.0 – 22.12.2026
Identitatea nouă.
- Numele oficial e **BeamDeck DMX**: apare în titlul ferestrei și în descriere. Pe logo scrie doar „BeamDeck”.
- **Sigla nouă** (evantaiul de fascicule crem pe grafit) e pe fereastră, pe taskbar și pe fișierul .exe, cu variante desenate special pentru mărimile mici.
- În stânga sus, **logo-ul compact** ia locul textului; are câte o variantă pentru tema întunecată și pentru cea deschisă.

## 0.9.1 – 22.12.2026
- **Primul dans** folosește acum mișcarea „Ring lent”, tot albă și la jumătate din mărime, aproape de mijlocul ringului.
- În editorul de mișcări al unui moment se poate scoate și mișcarea momentului (cea cu chenar): locul ei îl ia următoarea aleasă, la aceeași mărime și viteză față de original. Înainte, mișcarea momentului nu se putea scoate.
- **Culorile unui moment se schimbă direct din Editare**, cu butonul cu paleta: jocul de culori, culorile în ordine, jumătățile, viteza, sau o singură culoare (fără joc). Dacă momentul merge, se văd pe loc; mișcarea și restul nu se ating.

## 0.9.0 – 22.12.2026
Bara de sus, refăcută.
- Paginile au nume și iconițe noi, într-un singur bloc, la mijloc:
  - **Control live** (înainte „Lumini”);
  - **Setup eveniment** (înainte „Evenimentul de azi”);
  - **DMX și teste** (înainte „Cutie și test”).
- **BLACKOUT** e mereu evidențiat: roșu închis cu iconița de pornire/oprire; cât e blackout, roșu plin, pulsând.
- Starea cutiei DMX e o etichetă cu bulină: verde = conectată, galbenă = lipsește (doar simulator), roșie = problemă.
- Tema e un comutator mic, cu lună și soare. Simulatorul se arată sau se ascunde din butonul cu cub. „Ajutor” are text și iconiță.
- **Simulatorul mișcă beam-urile ca motoarele reale:** capetele pornesc, accelerează și frânează (până la 250°/s), nu mai sar dintr-un loc în altul. La blackout se vede cum se întorc și se opresc, iar la revenire cum pleacă înapoi pe întuneric și se aprind când au ajuns.
- Ajutor: o întrebare nouă despre ascunderea simulatorului; numele paginilor sunt la zi.

## 0.8.1 – 22.12.2026
- Fără PIN: „Editează momentele” se deschide direct.
- În Editare nu se mai schimbă numele momentelor (creionul a dispărut). Salvarea peste un moment îi păstrează numele; doar un moment nou primește nume.
- Răspunsul din Ajutor dispare și când treci pe altă pagină.

## 0.8.0 – 22.12.2026
Modul Editare și Ajutorul.
- Momentele nu se mai pot strica din greșeală: în mod obișnuit merge tot, dar lista de momente nu se schimbă. **„Editează momentele”** (jos, în fila Momente) cere un PIN de 4 cifre, ales prima dată și scris de două ori. Programul pornește mereu fără Editare. PIN-ul se poate schimba din Editare.
  *(PIN-ul a fost scos în 0.8.1.)*
- În Editare: „Salvează în moment”, creionul pentru nume, **× șterge momentul** (câteva secunde apare „Anulează”, care îl pune la loc) și **mutarea prin tragere** cu mouse-ul; tastele 1–9 urmează noua ordine.
- **Variantele**: butonul cu săgeți de pe moment arată toate mișcările; alegi prin care trece momentul când e lăsat singur. Mișcarea momentului rămâne prima.
- Momente noi de pornire: **Hora / Populară**, **Disco / Retro**, **Rock** și **Ursitoare** (pentru botezuri), înainte de Masă și Tort. Tort rămâne ultimul. Încap 15 momente, câte 5 pe rând.
- **Ajutor** (butonul „?” din dreapta sus): întrebări scurte. Un clic duce la butonul despre care e vorba, îl face să clipească și arată răspunsul lângă el, câteva secunde.
- Numele lungi ale momentelor trec pe două rânduri, nu se mai taie.
- Corectură: literele și cifrele scrise în numele unui moment nu mai pornesc tap-ul sau alt moment.

## 0.7.2 – 21.12.2026
- Un moment schimbă **doar mișcarea și culorile**. Prisma, gobo-ul, intensitatea, lumina difuză, claritatea și jocul de lumini rămân exact cum le-ai lăsat.
- Ordinea momentelor: Primul dans, Intrarea mirilor, Dans lent / Blues, Club, Manele, Masă, Tort.
- Termeni generici, pentru orice eveniment (și botezuri, majorate): mișcarea „Dansul mirilor” se numește acum „Primul dans”.
- Fără textul mic de sub numele momentelor.
- Trecerea lină a intensității la schimbarea momentului a dispărut, odată ce momentul nu mai umblă la intensitate.

## 0.7.1 – 21.12.2026
- Primul dans e mereu alb și stă aproape de mijlocul ringului (jumătate din mărimea mișcării), fără să treacă singur la alte mișcări.
- Dans lent / Blues: roz și crem, pe rând.
- Momentele pe care nu le-ai schimbat tu se iau mereu din versiunea nouă, cu tot cu corecturi; cele salvate de tine rămân cum le-ai făcut.

## 0.7.0 – 21.12.2026
Momente. **Încă neverificate pe beam-uri adevărate.**
- Fila „Momente”, prima din panoul de jos: Primul dans, Dans lent / Blues, Club, Manele, Tort, Intrarea mirilor, Masă. Un clic sau tasta 1–9 (de sus sau din dreapta tastaturii) schimbă tot: mișcarea, culorile, jocurile, gobo-ul, prisma, intensitatea. Locul în care bat beam-urile rămâne cel al sălii.
- La schimbarea momentului, mișcarea și intensitatea trec lin.
- „Salvează în moment”: pui ce e acum pe lumini peste un moment sau într-unul nou („+ Moment nou”, până la 12), apoi îi scrii numele. Creionul schimbă doar numele.
- Lăsat singur: după 10 minute fără nicio atingere, la fiecare 4 minute trece încet la altă mișcare potrivită momentului (de ex. la Club: Tot ringul, Caracatiță, Full zig-zag, Stea, Foarfecă). Orice atingere oprește variația.
- Cât merge BeamDeck, laptopul nu adoarme și ecranul nu se stinge.
- După o repornire (și una din greșeală), luminile revin pe momentul de dinainte.
- Bulina de lângă fiecare filă arată ce merge acum.

## 0.6.1 – 21.12.2026
- Toate cele 21 de mișcări din proiectul LumiDMX sunt acum direct în program, în aceeași listă cu celelalte mișcări. Nu mai trebuie alese dintr-un fișier, iar fila separată a dispărut.
- Mișcările clasice se fac în jurul locului unde stau beam-urile, deci implicit jos pe ring (înainte porneau sus, unde erau în proiect). Direcția le mută ca pe toate celelalte.
- „Clepsidra” din LumiDMX se numește „Clepsidră mare”, ca să nu se încurce cu cea BeamDeck; numele au diacritice.
- Panoul de jos are aceeași înălțime pe toate filele, ca simulatorul să nu sară.
- Aplicația e mai mică: cititorul de proiecte LumiDMX nu mai e în ea.

## 0.6.0 – 21.12.2026
Mișcări și culori, runda a doua. **Încă neverificate pe beam-uri adevărate.**
- Mișcări noi: Spre centru (pe loc, beam-urile din margini bat spre mijloc), Clepsidră, Stea, Zig-zag, Tot ringul (haotic, prin toată sala). Valul a devenit șarpe.
- Cercul, optul și celelalte figuri sunt „legate”: toate beam-urile fac aceeași figură, unul pe urma celuilalt.
- Fiecare mișcare se poate face Împreună, în Oglindă, Alternativ (1 și 3 într-o parte, 2 și 4 în cealaltă) sau Haotic.
- Mișcările din proiectul LumiDMX se aduc din fișierul .x1, cu numele și timpii lor, dar pe 16 biți și cu drum lin. Au fila lor, cu viteza și mărimea în procente din original.
- „Resetează pozițiile”: oprește mișcarea și duce toate beam-urile drept în față, jos pe ring.
- Blackout: butonul din antet stinge tot, pune mișcările și jocurile pe pauză și lasă beam-urile drepte (în jos pe schelă, în sus pe case). La „Aprinde la loc” se întorc unde erau și se aprind abia când au ajuns.
- Tastele din LumiDMX: Space = strobo, Shift = strobo alb, Ctrl = blitz; sunt scrise pe butoane. Strobo alb e nou.
- Blitzul nou: perechi de beam-uri pe rând (1 și 3, apoi 2 și 4), cu strobo rapid și o pulsație; viteza lui se reglează la Lumini.
- Culori: jumătăți de roată (două culori în același fascicul), roata care se rotește singură, „Trecere lină” (lumina scade o clipă la schimbare), jocuri și cu o singură culoare.
- Pe direcție, Alt mută punctul liber și face pașii fini de la săgeți (înainte era Shift, care acum e strobo alb). Clicul în simulator alege un singur beam.

## 0.5.0 – 19.12.2026
Culori, gobo, prismă și jocuri de lumini. **Încă neverificate pe beam-uri adevărate; desenele gobo-urilor sunt aproximative.**
- Jocuri de culori: 2–4 culori, toate odată, alternativ sau alergând de la un beam la altul.
- Jocuri de lumini: pe rând, alternativ, pulsație și aleatoriu; se alege cât scade lumina.
- Strobo și blitz merg cât ții apăsat butonul sau tasta (S, B), apoi revine exact ce era. Se opresc singure dacă fereastra nu mai răspunde.
- 17 gobo-uri, cu tremurat; prismă cu rotire în ambele sensuri; lumină difuză; claritate.
- „Tap” dă același ritm mișcării, culorilor și luminilor.
- Mișcare, Culori și Lumini sunt file ale aceluiași panou; un punct arată ce merge acum.
- Simulatorul desenează gobo-urile, prisma, lumina difuză și stroboscopul.
- Bulinele beam-urilor arată culoarea pe care o au în clipa aceea.

## 0.4.0 – 19.12.2026
Mișcările. **Încă neverificate pe beam-uri adevărate.**
- Opt mișcări: cerc, opt, val, stânga–dreapta, sus–jos, evantai, foarfecă și plimbare; „Pe loc” le oprește.
- Viteză, mărime și diferență între beam-uri pentru fiecare mișcare, ținute minte separat, și după repornire. „Valori inițiale” le aduce la loc.
- Vitezele mici se reglează mult mai fin.
- Oglindă: beam-urile din stânga fac invers față de cele din dreapta.
- Trecere lină de la o mișcare la alta.
- „Tap” (sau tasta T): apeși în ritmul melodiei și mișcarea îi ia tempoul; alegi la câte bătăi face o tură.
- Mișcările stau într-un panou propriu, sub simulator.

## 0.3.0 – 19.12.2026
„Evenimentul de azi”. **Încă neverificat pe beam-uri adevărate.**
- Câte beam-uri folosești (1–4). Cele nefolosite rămân stinse și dispar din ecran.
- Montaj pentru fiecare beam: pe schelă sau pe case, plus „Întoarce stânga–dreapta”. Simulatorul le arată așa cum sunt puse.
- Direcțiile sunt cele din sală: „dreapta” și „sus” înseamnă același lucru și pe schelă, și pe case.
- Limite: tragi colțurile zonei, iar beam-urile arată pe loc unde ajunge. Nicio mișcare nu iese din ea.
- Aliniere: toate beam-urile bat drept înainte, iar cel strâmb se corectează din două reglaje.
- Reglajele se păstrează la repornire, până apeși „Eveniment nou” (cu „Anulează”).
- La direcție, punctul se agață ușor de liniile din mijloc. Cu Shift se mută liber.

## 0.2.0 – 19.12.2026
Cutia DMX și testul pe beam-ul real. **Încă neverificat cu o cutie și un beam adevărat.**
- Cutia DMX e găsită și conectată singură; dacă e scoasă din USB, se reconectează. Merg tipurile „simplă” (Open DMX, cip FTDI sau CH340) și „Pro” (Enttec Pro).
- Mesaj clar când cutia e folosită de alt program sau e de un tip necunoscut; „Copiază detaliile cutiei” pentru identificare.
- Pagina „Cutie și test”: fiecare funcție a beam-ului se încearcă pe rând, se notează „Da” sau „Nu, altceva”, iar raportul se copiază dintr-un clic.
- Lămpile se aprind și se sting doar cu apăsare lungă. Resetul nu poate fi trimis din greșeală.
- În simulator: clic pe un beam sau pe lumina lui îl alege; cu Ctrl sau Shift se adaugă la cele alese. Beam-urile alese sunt marcate pe schelă.
- A doua pornire a aplicației aduce în față fereastra deja deschisă.

## 0.1.0 – 19.12.2026
Prima versiune, fără cutie DMX: luminile se văd doar în simulator.
- Un singur `BeamDeck.exe`, fără instalare.
- Motorul DMX: 40 de cadre pe secundă, pe firul lui, separat de fereastră. Mișcarea folosește și canalele fine.
- Simulatorul cu cele 4 beam-uri pe schelă, desenat din semnalul DMX real; se poate ascunde pe laptopurile slabe.
- Alegerea beam-urilor (1–4 sau toate), 15 culori, intensitate, direcție cu mouse-ul sau săgețile.
- Mișcare în cerc, de probă, cu viteză, mărime și diferență între beam-uri reglabile pe loc.
- „Stinge tot” închide complet luminile, nu le lasă la intensitate minimă.
- Temă întunecată (implicită) și deschisă.

Canalele și culorile beam-ului nu sunt încă verificate pe aparatul real.
