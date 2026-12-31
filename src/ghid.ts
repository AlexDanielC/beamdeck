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
    grup: 'În timpul petrecerii',
    intrebari: [
      { intrebare: 'Cum dau strobo sau blitz?', pagina: 'lumini', tinte: g('tinut'),
        raspuns: 'Cu tastele: ține Space pentru strobo, Shift pentru strobo alb, Ctrl pentru blitz; merg doar cât ții apăsat. Cu clic pe buton, efectul rămâne pornit până la al doilea clic (sau Esc).' },
      { intrebare: 'Cum dau pulsație pe refren?', pagina: 'lumini', tinte: g('pulsatie'),
        raspuns: 'Ține apăsat Alt (sau dă clic pe Pulsație, ca să rămână pornită): lumina crește și scade pe fiecare bătaie, în culorile și mișcarea de acum. Bate întâi Tap pe piesă, ca pulsația să cadă pe muzică. Merge și pe wash.' },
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
      { intrebare: 'Cum potrivesc viteza cu melodia?', pagina: 'lumini', fila: 'miscare', tinte: g('tap'),
        raspuns: 'Jos, sub file, la BPM: scrie BPM-ul piesei sau potrivește-l cu − și + (ținute, merg repede), aproximativ e destul. Sau apasă Tap (tasta T) de 3–4 ori pe bătaie; Tap pune și bătaia fix pe muzică. Apoi, în Mișcare, Culori sau Lumini, alege la câte bătăi merge. Pulsația, Blitz pe tempo și secvențele merg singure pe BPM.' },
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
