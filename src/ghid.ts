// Ajutorul din program: întrebări scurte; un clic duce la butonul despre care e vorba și îl face să clipească.
export type Pagina = 'lumini' | 'eveniment' | 'aparate'
export type Fila = 'momente' | 'miscare' | 'culori' | 'lumini'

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
        raspuns: 'Intră în Editare (cu PIN-ul), apasă „Salvează în moment” și alege momentul. Intră doar mișcarea și culorile.' },
      { intrebare: 'Cum șterg, mut sau redenumesc un moment?', pagina: 'lumini', fila: 'momente', tinte: g('editare'),
        raspuns: 'În Editare: × îl șterge (ai câteva secunde pentru „Anulează”), creionul îi schimbă numele, iar ca să-l muți îl tragi cu mouse-ul în alt loc.' },
      { intrebare: 'Ce face un moment lăsat singur?', pagina: 'lumini', fila: 'momente', tinte: g('momente'),
        raspuns: 'Dacă nu atinge nimeni laptopul 10 minute, momentul trece rar prin variantele lui de mișcare, câte 4 minute fiecare. Variantele le alegi în Editare.' },
      { intrebare: 'Ce e Editarea și de ce cere PIN?', pagina: 'lumini', fila: 'momente', tinte: g('editare'),
        raspuns: 'Fără Editare merge tot, doar momentele nu se pot strica din greșeală. Editarea se deschide cu un PIN de 4 cifre, ales prima dată; tot acolo îl poți schimba.' },
    ],
  },
  {
    grup: 'În timpul petrecerii',
    intrebari: [
      { intrebare: 'Cum dau strobo sau blitz?', pagina: 'lumini', tinte: g('tinut'),
        raspuns: 'Ține apăsat Space pentru strobo, Shift pentru strobo alb și Ctrl pentru blitz. Merg doar cât ții apăsat.' },
      { intrebare: 'Cum sting tot, repede?', tinte: g('blackout'),
        raspuns: 'Blackout: totul se stinge, mișcările stau pe pauză și beam-urile se așază drepte. „Aprinde la loc” le întoarce exact unde erau.' },
      { intrebare: 'Cum aduc beam-urile în față, pe ring?', pagina: 'lumini', tinte: g('reseteaza'),
        raspuns: '„Resetează pozițiile” oprește mișcarea și duce toate beam-urile drept în față, jos pe ring.' },
      { intrebare: 'Cum potrivesc viteza cu melodia?', pagina: 'lumini', fila: 'miscare', tinte: g('tap'),
        raspuns: 'Apasă Tap (sau tasta T) de câteva ori în ritmul melodiei, apoi alege la câte bătăi merge.' },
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
        raspuns: 'Pagina „Evenimentul de azi”: câte beam-uri folosești, pe schelă sau pe case, și până unde au voie să se miște.' },
      { intrebare: 'Cum verific cutia DMX și beam-urile?', tinte: g('nav-aparate'),
        raspuns: 'Pagina „Cutie și test”: ce cutie a găsit programul, aprinderea lămpilor și testul pe fiecare beam.' },
    ],
  },
]
