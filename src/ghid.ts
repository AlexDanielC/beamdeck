// Ajutorul din program: întrebări scurte; un clic duce la butonul despre care e vorba și îl face să clipească.
export type Pagina = 'lumini' | 'eveniment' | 'aparate'
export type Fila = 'momente' | 'wash' | 'miscare' | 'culori' | 'lumini'

export interface Intrebare {
  intrebare: string
  raspuns: string
  /** Unde trebuie mers înainte; nimic = rămâne unde e. */
  pagina?: Pagina
  fila?: Fila
  /** Ce clipește: primul care există pe ecran. */
  tinte: string[]
}

const g = (...nume: string[]) => nume.map((n) => `[data-ghid="${n}"]`)

export const GHID: { grup: string; intrebari: Intrebare[] }[] = [
  {
    grup: 'Momente',
    intrebari: [
      { intrebare: 'Cum pornesc un moment?', pagina: 'lumini', fila: 'momente', tinte: g('momente'),
        raspuns: 'Clic pe moment sau tastele 1–9. Se schimbă doar mișcarea și culorile; prisma, gobo și restul rămân cum le-ai pus.' },
      { intrebare: 'Cum salvez în moment ce e acum pe lumini?', pagina: 'lumini', fila: 'momente', tinte: g('editare'),
        raspuns: 'Apasă „Editează momentele”, apoi „Salvează în moment” și alege momentul. Intră mișcarea și culorile, cu vitezele lor; prisma, gobo și restul nu.' },
      { intrebare: 'Cum schimb culorile sau mișcarea unui moment?', pagina: 'lumini', fila: 'momente', tinte: g('editare'),
        raspuns: 'În „Editează momentele”, pe fiecare moment: paleta schimbă culorile, iar săgețile mișcarea și variantele ei. Se schimbă doar ce alegi acolo.' },
      { intrebare: 'Cum șterg sau mut un moment?', pagina: 'lumini', fila: 'momente', tinte: g('editare'),
        raspuns: 'În „Editează momentele”: × îl șterge (ai câteva secunde pentru „Anulează”), iar ca să-l muți îl tragi cu mouse-ul în alt loc.' },
      { intrebare: 'Pot să las un moment să meargă singur?', pagina: 'lumini', fila: 'momente', tinte: g('momente'),
        raspuns: 'Da, cât vrei: mișcarea și culorile se repetă fără oprire. Dacă nu atinge nimeni laptopul 10 minute, la fiecare 4 minute trece la altă mișcare potrivită momentului, ca să nu fie mereu la fel.' },
    ],
  },
  {
    grup: 'BPM și Tap',
    intrebari: [
      { intrebare: 'Ce e BPM-ul și ce face?', pagina: 'lumini', tinte: g('tap'),
        raspuns: 'BPM e ritmul piesei, în bătăi pe minut: o piesă de club are cam 125–130, o manea cam 95–105, un dans lent cam 70. Pe BPM merg Pulsația (câte o pulsație pe bătaie), Blitz pe tempo și secvențele Q W E R (cât ține fiecare pas), plus mișcarea, culorile și luminile, dacă le spui să meargă pe bătăi.' },
      { intrebare: 'Cum pun BPM-ul?', pagina: 'lumini', tinte: g('tap'),
        raspuns: 'Sub filele din stânga, la BPM: scrie numărul sau potrivește-l cu − și + (ținute apăsat, merg tot mai repede). Aproximativ e destul. Se ține minte și după repornire, iar schimbarea nu face luminile să sară, doar le schimbă viteza.' },
      { intrebare: 'Când și cum dau Tap?', pagina: 'lumini', tinte: g('tap'),
        raspuns: 'Tap e doar un fel mai rapid de a afla BPM-ul, fără să-l știi: pornește piesa și apasă Tap (sau tasta T) de 3–4 ori, pe bătaia pe care ai da din cap. După primele apăsări scrie „Încă…”; apoi BPM-ul apare singur în câmp.' },
      { intrebare: 'BPM scris de mână sau Tap?', pagina: 'lumini', tinte: g('tap'),
        raspuns: 'De obicei ajunge BPM-ul scris aproximativ, când începe alt gen de muzică. Tap face în plus un lucru: pune bătaia fix pe muzică. Cu BPM-ul scris, viteza e bună, dar pulsația poate cădea puțin între bătăi; dacă vrei să cadă fix, dă Tap pe refren.' },
      { intrebare: 'Cum fac mișcarea sau culorile să meargă pe bătăi?', pagina: 'lumini', fila: 'miscare', tinte: g('tap'),
        raspuns: 'În fila Mișcare, Culori sau Lumini, jos, alege la câte bătăi merge: de exemplu „o tură la 8 bătăi” sau „o schimbare la 4 bătăi”. De atunci ține pasul cu BPM-ul, și când îl schimbi.' },
    ],
  },
  {
    grup: 'În timpul petrecerii',
    intrebari: [
      { intrebare: 'Cum dau strobo sau blitz?', pagina: 'lumini', tinte: g('tinut'),
        raspuns: 'Cu tastele: ține Space pentru strobo, Shift pentru strobo alb, Ctrl pentru blitz; merg doar cât ții apăsat. Cu clic pe buton, efectul rămâne pornit până la al doilea clic (sau Esc).' },
      { intrebare: 'Cum dau pulsație pe refren?', pagina: 'lumini', tinte: g('pulsatie'),
        raspuns: 'Ține apăsat Alt (sau dă clic pe Pulsație, ca să rămână pornită): lumina crește și scade pe fiecare bătaie, în culorile și mișcarea de acum. Pune întâi BPM-ul piesei (sau dă Tap), ca pulsația să meargă pe ritmul ei. Merge și pe wash.' },
      { intrebare: 'Strobo merge prea repede. Cum îl încetinesc?', pagina: 'lumini', fila: 'lumini', tinte: g('strobo', 'tinut'),
        raspuns: 'În fila Lumini, cursorul Strobo: în prima jumătate clipește rar, cât scrie sub el (de la o clipire pe secundă). Blitzul are și el cursorul lui.' },
      { intrebare: 'Cum fac un joc de strobo și blitz fără să stau pe tastatură?', pagina: 'lumini', tinte: g('secvente'),
        raspuns: 'Folosește secvențele: Q, W, E, R sau clic pe ele. Merg singure pe tempoul bătut cu T (de exemplu blitz, apoi strobo alb, apoi strobo) și se opresc la final. A doua apăsare sau Esc le oprește.' },
      { intrebare: 'Cum schimb pașii unei secvențe?', pagina: 'lumini', fila: 'momente', tinte: g('secvente'),
        raspuns: 'Apasă „Editează momentele”, apoi clic pe secvență: alegi efectul și câte măsuri ține fiecare pas, adaugi sau scoți pași.' },
      { intrebare: 'Cum sting tot, repede?', tinte: g('blackout'),
        raspuns: 'Blackout: totul se stinge, mișcările stau pe pauză și beam-urile se așază drepte. „Aprinde la loc” le întoarce exact unde erau.' },
      { intrebare: 'Cum aduc beam-urile în față, pe ring?', pagina: 'lumini', tinte: g('reseteaza'),
        raspuns: '„Resetează pozițiile” oprește mișcarea și duce toate beam-urile drept în față, jos pe ring.' },
    ],
  },
  {
    grup: 'Mișcări și culori',
    intrebari: [
      { intrebare: 'Cum aleg o mișcare?', pagina: 'lumini', fila: 'miscare', tinte: g('miscari'),
        raspuns: 'În fila Mișcare alegi una din listă, apoi viteza și mărimea. „Pe loc” oprește mișcarea.' },
      { intrebare: 'Ce înseamnă Împreună, Alternativ, Oglindă...?', pagina: 'lumini', fila: 'miscare', tinte: g('moduri', 'miscari'),
        raspuns: 'Cum merg beam-urile unul față de altul în aceeași mișcare. Le găsești sub reglaje, la mișcările BeamDeck (nu și la cele clasice).' },
      { intrebare: 'Cum schimb culoarea tuturor?', pagina: 'lumini', tinte: g('culori'),
        raspuns: 'Clic pe o culoare din dreapta. Dacă mergea un joc de culori, se oprește.' },
      { intrebare: 'Cum pun două culori în același fascicul?', pagina: 'lumini', fila: 'culori', tinte: g('jumatati', 'jocuri-culori'),
        raspuns: 'În fila Culori pornești un joc de culori și apeși „Jumătăți”.' },
      { intrebare: 'Unde sunt Curcubeu și „Toate culorile, lent”?', pagina: 'lumini', fila: 'culori', tinte: g('preferate'),
        raspuns: 'Sus în fila Culori, cele două butoane mari. Fiecare are viteza lui, care se ține minte.' },
      { intrebare: 'Culorile nu sunt cele de pe buton. Ce fac?', pagina: 'aparate', tinte: g('calibrare', 'nav-aparate'),
        raspuns: 'Pe pagina de teste: alege un beam, apoi canalul Culoare. Muți cursorul până beam-ul arată o culoare curată și apeși pe numele ei; × dacă nu există pe roată. „Salvează culorile” și toate butoanele folosesc de acum valorile tale.' },
      { intrebare: 'Cum îndrept beam-urile cu mâna?', pagina: 'lumini', tinte: g('directie'),
        raspuns: 'Trage punctul din Direcție. Se prinde singur de mijloc; cu Alt ținut se mută liber, iar cu săgețile face pași mici.' },
      { intrebare: 'Cum aleg ce beam-uri comand?', pagina: 'lumini', tinte: g('beamuri'),
        raspuns: 'Cu butoanele Beam 1–4 de sub simulator: unul, câteva sau Toate. Culoarea, direcția și fasciculul se schimbă doar la cele alese.' },
    ],
  },
  {
    grup: 'Înainte de eveniment',
    intrebari: [
      { intrebare: 'Unde spun câte beam-uri am azi și cum stau?', tinte: g('nav-eveniment'),
        raspuns: 'Pagina „Setup eveniment”, la „Aparatele de azi”: câte beam-uri folosești (până la 8), adresele lor, pe schelă sau pe case, și până unde au voie să se miște.' },
      { intrebare: 'Azi nu folosesc beam-urile. Le pot ascunde?', pagina: 'eveniment', tinte: g('grup-beam', 'nav-eveniment'),
        raspuns: 'Da: în „Setup eveniment”, pe cardul lor, oprește „Folosite azi”. Nu mai primesc nimic și dispar din Control live și din simulator; le pornești la loc de acolo.' },
      { intrebare: 'Cum schimb adresa unui beam?', pagina: 'eveniment', tinte: g('adrese', 'nav-eveniment'),
        raspuns: 'În „Setup eveniment”, la Adrese DMX: pui aceeași adresă ca pe ecranul beam-ului. „Găsește-l” îl face să clipească alb 3 secunde, ca să vezi care e. Dacă două beam-uri își calcă canalele, rândul se face roșu.' },
      { intrebare: 'Cum folosesc wash-ul?', pagina: 'lumini', fila: 'wash', tinte: g('wash', 'grup-wash'),
        raspuns: 'Pornește-l în „Setup eveniment”, pe cardul Wash („Folosite azi”), cu aceeași adresă ca pe ecranul lui (modul „6 canale 2”). În Control live are fila lui: implicit ia culoarea beam-ului de lângă el; poți alege și o culoare fixă și intensitatea. Strobo, blitz, Blackout și secvențele merg și pe el, iar momentele țin minte culoarea lui.' },
      { intrebare: 'Cum spun programului în ce ordine sunt aparatele pe schelă?', pagina: 'eveniment', tinte: g('schela', 'nav-eveniment'),
        raspuns: 'În „Setup eveniment”, la „Pe schelă”: trage aparatele cu mouse-ul în ordinea în care le-ai montat, privite din sală (sau mută-le cu săgețile). Mișcările, pozițiile fixe, jocurile și blitz-ul pe perechi țin cont de locul real; simulatorul le desenează la fel. Ordinea rămâne și la „Eveniment nou”.' },
      { intrebare: 'Ce face Blinder?', pagina: 'lumini', tinte: g('blinder'),
        raspuns: 'Pune wash-ul pe alb, la maxim, cât ții tasta B: pentru momentele în care vrei să orbești sala (un drop, intrarea mirilor). Cu clic rămâne pornit până la al doilea clic. Apare doar când wash-ul e folosit azi.' },
      { intrebare: 'Ce e modul demo? Cum adaug licența?', pagina: 'eveniment', tinte: g('licenta', 'licenta-info'),
        raspuns: 'Fără licență, programul merge în modul demo: poți încerca tot, dar luminile reale nu primesc nimic (sus scrie „MOD DEMO”). În Setup eveniment → Adaugă aparate scrie codul de licență și apasă „Activează licența” (cu internet, se activează pe loc; fără internet, alege și fișierul de licență de pe pagina licenței tale). Aparatele tale apar singure, iar reglajele rămân. Licența o vezi în DMX și teste.' },
      { intrebare: 'Cum scot licența de pe un calculator?', pagina: 'aparate', tinte: g('licenta-info'),
        raspuns: 'În DMX și teste → Licența apasă „Scoate licența de pe acest calculator” și confirmă. Programul trece în modul demo (nu mai comandă luminile), reglajele rămân, iar locul calculatorului se eliberează (cu internet), ca s-o poți activa pe altul. O pui la loc oricând cu codul.' },
      { intrebare: 'Beam-ul are mai multe gobo-uri decât butoanele. Cum le aflu?', pagina: 'aparate', tinte: g('nav-aparate'),
        raspuns: 'În DMX și teste → Testează un beam, alege beam-ul și canalul Gobo. Sub cursor scrie câte gobo-uri știe configurația. Mergi cu cursorul (sau cu +5) mai departe de ultimul; la fiecare gobo nou apasă „Gobo nou aici” și scrie cum arată. Lista intră în raportul copiat, ca să se adauge în configurație.' },
      { intrebare: 'Am un aparat nou, fără configurație. Cum aflu ce face?', pagina: 'aparate', tinte: g('necunoscut'),
        raspuns: 'Fila Aparat necunoscut e doar pentru dezvoltare: servește strict la crearea configurațiilor, nu la evenimente. În DMX și teste → Aparat necunoscut scrie adresa aparatului și câte canale are, apoi Pornește. Mișcă pe rând fiecare canal; când aparatul face ceva (o culoare, un gobo), apasă „Notează” și scrie ce vezi. La final, „Salvează notițele”: fișierul din Documente\\BeamDeck-notite, cu poze, se trimite ca să se facă configurația.' },
      { intrebare: 'Cum pun logo-ul firmei mele?', pagina: 'aparate', tinte: g('personalizare'),
        raspuns: 'În DMX și teste → Personalizare apasă „Alege logo-ul” (PNG, JPG sau SVG, cel mai bine pe fond transparent). Apare sus, lângă BeamDeck. Îl schimbi sau îl scoți tot de acolo.' },
      { intrebare: 'Cum verific cutia DMX și beam-urile?', tinte: g('nav-aparate'),
        raspuns: 'Pagina „DMX și teste”: ce cutie a găsit programul, aprinderea lămpilor și testul pe fiecare beam.' },
      { intrebare: 'Laptopul e slab. Pot ascunde simulatorul?', tinte: g('simulator'),
        raspuns: 'Da: butonul Simulator, din dreapta sus. Luminile merg la fel, doar desenul 3D nu se mai face, iar reglajele primesc tot ecranul.' },
      { intrebare: 'Unde sunt pozițiile fixe (Focus, Sus, în X)?', pagina: 'lumini', tinte: g('pozitii'),
        raspuns: 'Sub Direcție, în dreapta: Focus, Sus, Față, Jos, variantele în X și Lumina pe ring (cu difuz). Mișcarea se oprește; un moment o pornește din nou.' },
      { intrebare: 'Cum pun programul pe tot ecranul?', tinte: g('ecran'),
        raspuns: 'Apasă F11 sau butonul cu colțurile, din dreapta sus: dispare bara Windows și rămâne doar BeamDeck. Ieși tot cu F11 sau cu Esc.' },
    ],
  },
]
