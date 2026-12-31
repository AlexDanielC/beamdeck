// Legătura cu motorul din Rust. Tipurile corespund celor din motor/src.
import { Channel, invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { GOBOURI_STANDARD } from './desene'

export interface Valoare { nume: string; interval: [number, number] }
export type TipAparat = 'beam' | 'wash'
/** Un grup de aparate de același fel, după configurația lui. */
export interface DespreGrup {
  id: string; nume: string; tip: TipAparat; pentru: string | null; folosit: boolean
  /** Câte canale DMX are fiecare aparat; modul care trebuie ales pe aparat, dacă are mai multe. */
  canale: number; mod_dmx: string | null
}
/** Un aparat pe schelă: din ce grup e și al câtelea din grup. */
export interface LocAparat { grup: string; i: number }
export interface StareWash {
  adrese: number[]
  /** Câte sunt folosite azi, de la primul. */
  active: number
  /** Culoarea aleasă; nimic = urmează beam-ul de lângă el. */
  culoare: [number, number, number] | null
  /** 0–1 */
  intensitate: number
}
export interface StareInstalatie {
  grupuri: DespreGrup[]
  /** Aparatele folosite azi, de la stânga la dreapta, privite din sală. */
  asezare: LocAparat[]
  wash: StareWash | null
}
/** Desenul unui gobo: al configurației (după pozele aparatelor clientului) sau unul standard. */
export const desenGobo = (p: Profil, i: number) => p.gobouri[i]?.desen ?? GOBOURI_STANDARD[i % GOBOURI_STANDARD.length]
export interface Profil {
  id: string
  nume: string
  tip: TipAparat
  pentru: string | null
  confirmat: boolean
  canale: number
  pan_grade: number
  pan_fata: number
  tilt_grade: number
  harta: Record<'culoare' | 'shutter' | 'dimmer' | 'gobo' | 'prisma' | 'prisma_rotire' | 'frost' | 'focus' | 'pan' | 'pan_fin' | 'tilt' | 'tilt_fin', number>
  shutter: Record<'inchis' | 'strobo' | 'deschis', [number, number]>
  culori: (Valoare & { hex: string })[]
  /** Roata de culori care se rotește singură. */
  roata: [number, number]
  gobouri: (Valoare & { tremurat: [number, number]; desen?: string })[]
  prisma: Record<'fara' | 'cu' | 'fixa' | 'spre_stanga' | 'spre_dreapta', [number, number]>
  frost: Record<'fara' | 'cu', [number, number]>
  functii: { canal: number; nume: string; intervale: Valoare[] }[]
}
export interface Aparat {
  adresa: number; culoare: number; intensitate: number; lateral: number; inaltime: number
  /** 0 = fără, apoi numărul din lista profilului, de la 1. */
  gobo: number; tremurat: boolean; prisma: boolean
  /** -1 = rapid spre stânga, 0 = fixă, 1 = rapid spre dreapta. */
  rotire: number; frost: boolean; focus: number
}
export interface JocCulori {
  pornit: boolean; fel: 'toate' | 'alternativ' | 'alearga' | 'roata' | 'curcubeu'
  /** Culori întregi (indexuri din profil). */
  culori: number[]
  /** Jumătăți de roată: k = între culoarea k și k+1 din profil. */
  jumatati: number[]
  pe_jumatati: boolean
  /** Se stinge puțin cât se schimbă culoarea, ca trecerea să nu se vadă. */
  lin: boolean
  viteza: number
}
export interface JocLumini { pornit: boolean; fel: 'pe_rand' | 'alternativ' | 'pulsatie' | 'aleatoriu'; viteza: number; adancime: number }
export interface Jocuri { culori: JocCulori; lumini: JocLumini; strobo: number; blitz: number }
export type Fel = 'spre_centru' | 'cerc' | 'opt' | 'clepsidra' | 'stea' | 'zig_zag' | 'val' | 'lateral' | 'vertical'
  | 'evantai' | 'foarfeca' | 'tot_ringul' | 'plimbare'
export type Mod = 'impreuna' | 'oglinda' | 'alternativ' | 'haotic'
/** La mișcările importate, mărimea e în procente din original. */
export interface Reglaje { viteza: number; marime: number; decalaj: number; mod: Mod }
/** Mișcările clasice (din LumiDMX) au cheia `import:` + numele lor. */
export const IMPORT = 'import:'
/** Evantaiul și foarfeca sunt deja simetrice, iar spre centru stă pe loc. */
export const areMod = (f: string) => !['spre_centru', 'evantai', 'foarfeca'].includes(f) && !f.startsWith(IMPORT)
/** O mișcare fără reglaje primește de la motor valorile inițiale. */
export interface Miscare { pornita: boolean; fel: string; reglaje: Partial<Record<string, Reglaje>> }
export interface DespreImport { nume: string; durata: number }
export interface Moment {
  nume: string
  /** Nimic = pe loc. */
  miscare: string | null
  reglaje: Reglaje | null
  /** Jocul de culori; când e oprit, toate beam-urile primesc culoarea simplă. */
  culori: JocCulori; culoare: number
  /** Mișcările prin care trece singur, rar, când nu atinge nimeni laptopul. */
  variante: string[]
  /** Schimbat de utilizator; altfel vine mereu din versiunea curentă. */
  modificat: boolean
  /** Culoarea wash-ului în moment; nimic = urmează beam-urile. */
  wash?: [number, number, number] | null
}
export interface Stare {
  aparate: Aparat[]; miscare: Miscare; jocuri: Jocuri; stins: boolean; eveniment: Eveniment
  /** Mișcările clasice, din LumiDMX, incluse în program. */
  importate: DespreImport[]
  momente: Moment[]
  /** Momentul pornit ultima dată. */
  moment: number | null
  /** Lista de momente a fost schimbată de utilizator (ordine, șterse, noi). */
  momente_proprii: boolean
  /** Efectul pornit cu clic: merge până la al doilea clic. */
  fixat: Efect | null
  secvente: Secventa[]
}

export type Efect = 'strobo' | 'alb' | 'blitz' | 'blitz_tempo' | 'pulsatie'
export const NUME_EFECT: Record<Efect, string> = { strobo: 'Strobo', alb: 'Strobo alb', blitz: 'Blitz', blitz_tempo: 'Blitz pe tempo', pulsatie: 'Pulsație' }
/** Un pas: un efect ținut câteva măsuri (o măsură = 4 bătăi). */
export interface PasEfect { efect: Efect; masuri: number }
export interface Secventa { nume: string; pasi: PasEfect[]; modificata: boolean }
export const MASURI = [1, 2, 4, 8, 16]
export const PASI_MAX = 8
/** Secvența care merge: pasul la care a ajuns și cât din ea a trecut (0–1). */
export interface Rulare { care: number; pas: number; progres: number }

/** Direcții din sală: lateral 0 = în față, plus = dreapta; înălțime 0 = jos, 90 = orizontal, 180 = sus. */
export interface Zona { stanga: number; dreapta: number; jos: number; sus: number }
export interface Montaj { pe_case: boolean; intoarce: boolean; corectie: [number, number]; zona: Zona | null }
export interface Eveniment { active: number; montaje: Montaj[] }
/** Eveniment nou: montajul, limitele și alinierea se șterg; câte beam-uri folosești rămâne. */
export const evenimentNou = (cate: number, active: number): Eveniment => ({
  active,
  montaje: Array.from({ length: cate }, () => ({ pe_case: false, intoarce: false, corectie: [0, 0], zona: null })),
})
/** Înălțimile la care ajunge un beam, după cum e montat. */
export const inaltimi = (p: Profil, peCase: boolean): [number, number] =>
  peCase ? [180 - p.tilt_grade / 2, 180] : [0, p.tilt_grade / 2]

export interface Preferinta { port: string | null; tip: 'simpla' | 'pro' | null }
export interface StareCutie {
  fel: '' | 'lipsa' | 'conectata' | 'ocupata' | 'eroare' | 'nesuportata'
  port: string | null
  tip: Preferinta['tip']
  detalii: string
  porturi: { nume: string; descriere: string; probabil: boolean }[]
}
export const textCutie = (c: StareCutie) => ({
  '': 'Caut cutia DMX', lipsa: 'Cutia DMX nu e conectată', conectata: 'Cutia DMX e conectată',
  ocupata: 'Cutia DMX e folosită de alt program', eroare: 'Cutia DMX nu răspunde', nesuportata: 'Cutie DMX necunoscută',
})[c.fel]

/** Ce face un beam, citit din semnalul DMX real, nu din butoane. */
export interface Lumina {
  lateral: number; inaltime: number; hex: string
  /** A doua culoare, când roata stă între două culori. */
  hex2: string | null
  /** Roata se rotește singură prin toate culorile: câte culori pe secundă; 0 = nu. */
  roata: number
  intensitate: number
  /** De câte ori clipește pe secundă; 0 = deloc. */
  strobo: number
  gobo: number; tremurat: boolean; prisma: boolean; rotire: number; frost: boolean
}

/** Licența: firma și aparatele din ea. */
export interface DespreLicenta { firma: string; cod: string; calculatoare: number; emisa: string; aparate: string[] }
/** Verifică licența (fișierul și codul ei); erorile vin în română, pentru om. */
export const adaugaLicenta = (continut: string, cod: string) => invoke<DespreLicenta>('adauga_licenta', { continut, cod })
/** Scoate licența de pe acest calculator: programul trece în modul demo. */
export const scoateLicenta = () => invoke<string | null>('scoate_licenta')
/** Activarea cu codul, prin internet (serverul de licențe trimite licența semnată). */
export const activeazaLicenta = (cod: string) => invoke<DespreLicenta>('activeaza_licenta', { cod })
/** Aparat necunoscut: valorile canalelor de la adresa dată pleacă spre cutie așa cum sunt. */
export const puneNecunoscut = (adresa: number, valori: number[]) => invoke('pune_necunoscut', { adresa, valori })
export const opresteNecunoscut = () => invoke('opreste_necunoscut')
/** Scrie notițele în Documente\BeamDeck-notite; întoarce calea fișierului. */
export const salveazaNotite = (nume: string, text: string) => invoke<string>('salveaza_notite', { nume, text })

export async function porneste(laCadru: (cadru: Uint8Array) => void) {
  const canal = new Channel<ArrayBuffer | number[]>()
  canal.onmessage = (m) => laCadru(m instanceof ArrayBuffer ? new Uint8Array(m) : Uint8Array.from(m))
  return invoke<{ profil: Profil; stare: Stare; cutie: StareCutie; culori_manual: Profil['culori']; instalatie: StareInstalatie
    demo: boolean; licenta: DespreLicenta | null; eroare_licenta: string | null }>('porneste', { canal })
}
export const aplica = (care: number[], schimbare: Partial<Omit<Aparat, 'adresa'>>) =>
  invoke<Stare>('aplica', { care, schimbare })
export const misca = (miscare: Miscare) => invoke<Stare>('misca', { miscare })
export const joaca = (jocuri: Jocuri) => invoke<Stare>('joaca', { jocuri })
export const tine = (strobo: boolean, alb: boolean, blitz: boolean) => invoke('tine', { strobo, alb, blitz })
/** Pulsația pe bătăile piesei, cât e ținută. */
export const tinePulsatie = (da: boolean) => invoke('tine_pulsatie', { da })
export const reseteazaPozitiile = () => invoke<Stare>('reseteaza_pozitiile')
/** Pozițiile fixe din LumiDMX, în ordinea din motor (POZITII_FIXE). */
export const POZITII_FIXE = ['Focus', 'Sus', 'Față', 'Jos', 'Sus în X', 'Față în X', 'Jos în X', 'Lumina pe ring']
export const pozitieFixa = (care: number) => invoke<Stare>('pozitie_fixa', { care })
export const alegeMoment = (i: number) => invoke<Stare>('alege_moment', { i })
/** Aspectul se ia de la beam-ul `din`; `unde` = null face un moment nou. */
export const salveazaMoment = (unde: number | null, din: number) => invoke<Stare>('salveaza_moment', { unde, din })
export const redenumesteMoment = (i: number, nume: string) => invoke<Stare>('redenumeste_moment', { i, nume })
export const stergeMoment = (i: number) => invoke<[Stare, Moment | null]>('sterge_moment', { i })
export const insereazaMoment = (i: number, moment: Moment) => invoke<Stare>('insereaza_moment', { i, moment })
export const mutaMoment = (din: number, la: number) => invoke<Stare>('muta_moment', { din, la })
export const puneCuloriMoment = (i: number, culori: JocCulori, culoare: number) => invoke<Stare>('pune_culori_moment', { i, culori, culoare })
export const puneVariante = (i: number, variante: string[]) => invoke<Stare>('pune_variante', { i, variante })
export const citesteStarea = () => invoke<Stare>('stare')
export const fixeaza = (efect: Efect | null) => invoke<Stare>('fixeaza', { efect })
export const pornesteSecventa = (i: number) => invoke<Stare>('porneste_secventa', { i })
export const opresteEfectele = () => invoke<Stare>('opreste_efectele')
export const puneTempo = (batai: number) => invoke('pune_tempo', { batai })
/** BPM-ul scris de mână: doar viteza, bătaia rămâne pe loc. */
export const schimbaTempo = (batai: number) => invoke('schimba_tempo', { batai })
export const rulare = () => invoke<Rulare | null>('rulare')
export const puneSecventa = (i: number, pasi: PasEfect[]) => invoke<Stare>('pune_secventa', { i, pasi })
/** Fără argument comută; întoarce dacă fereastra a rămas pe tot ecranul. */
export const ecranComplet = (da?: boolean) => invoke<boolean>('ecran_complet', { da: da ?? null })

export const stinge = (stins: boolean) => invoke<Stare>('stinge', { stins })

export const puneEveniment = (eveniment: Eveniment) => invoke<Stare>('pune_eveniment', { eveniment })
export const arata = (care: number[], punct: [number, number] | null) => invoke('arata', { care, punct })
export const ascultaCutia = (f: (c: StareCutie) => void) => listen<StareCutie>('cutie', (e) => f(e.payload))
export const alegeCutia = (preferinta: Preferinta) => invoke('alege_cutia', { preferinta })
export const listaUsb = () => invoke<string[]>('lista_usb')
export const pornesteTest = (care: number) => invoke<number[] | null>('porneste_test', { care })
/** Bifa „folosit azi”: un grup nefolosit nu trimite nimic și dispare din Control live. */
export const foloseste = (configuratie: string, da: boolean) => invoke<StareInstalatie>('foloseste', { configuratie, da })
export const citesteInstalatia = () => invoke<StareInstalatie>('stare_instalatie')
export const puneWash = (wash: StareWash) => invoke<StareInstalatie>('pune_wash', { wash })
/** Wash-ul pe alb, la maxim, cât e ținut; fereastra confirmă din când în când. */
export const blinder = (da: boolean) => invoke('blinder', { da })
export const puneAsezare = (asezare: LocAparat[]) => invoke<StareInstalatie>('pune_asezare', { asezare })
/** Ca „Găsește-l”, pentru un aparat din orice grup. */
export const gasesteIn = (configuratie: string, care: number) => invoke('gaseste_in', { configuratie, care })
export const puneAdresele = (adrese: number[]) => invoke<Stare>('pune_adresele', { adrese })
/** Beam-ul clipește alb 3 secunde, celelalte se sting: ca să vezi la montaj care e. */
export const gaseste = (care: number) => invoke('gaseste', { care })
/** Beam-urile care calcă peste canalele unuia dinaintea lor (la fel ca în motor): ele nu primesc nimic. */
export const suprapuse = (adrese: number[], canale: number) =>
  adrese.map((a, i) => adrese.slice(0, i).findIndex((b) => Math.abs(a - b) < canale))
export const canalTest = (canal: number, valoare: number) => invoke('canal_test', { canal, valoare })
/** Valoarea găsită pe beam-ul real pentru fiecare culoare din manual, în ordinea lui; null = nu există pe roată. */
export const calibreazaCulori = (valori: (number | null)[]) =>
  invoke<{ profil: Profil; stare: Stare }>('calibreaza_culori', { valori })
export const culoriDinManual = () => invoke<{ profil: Profil; stare: Stare }>('culori_din_manual')
export const opresteTest = () => invoke('opreste_test')
export const lampa = (care: number[], aprinde: boolean) => invoke('lampa', { care, aprinde })

export interface LuminaWash {
  hex: string
  /** 0–1 */
  intensitate: number
  /** De câte ori clipește pe secundă; 0 = deloc. */
  strobo: number
}
/** Ce trimite un wash, citit din semnal (canalele lui DespreGrup.canale, ca în configurație: dimmer, shutter, durata, roșu, verde, albastru). */
export function citesteWash(cadru: Uint8Array, adresa: number): LuminaWash {
  const v = (canal: number) => cadru[adresa - 1 + canal - 1] ?? 0
  const [r, g, b] = [v(4), v(5), v(6)]
  const s = v(2)
  // Shutter: 6–10 închis, 11–250 strobo (lent → 30 pe secundă), restul deschis.
  const inchis = s >= 6 && s <= 10
  const strobo = s >= 11 && s <= 250 ? Math.min(12, 1 + (29 * (s - 11)) / 239) : 0
  const max = Math.max(r, g, b)
  const hex = '#' + [r, g, b].map((x) => Math.round(max ? (x / max) * 255 : 0).toString(16).padStart(2, '0')).join('')
  return { hex, intensitate: inchis ? 0 : (v(1) / 255) * (max / 255), strobo }
}

export function citeste(cadru: Uint8Array, p: Profil, adresa: number, m: Montaj): Lumina {
  const v = (canal: number) => cadru[adresa - 1 + canal - 1] ?? 0
  const h = p.harta
  const deschis = v(h.shutter) >= p.shutter.deschis[0]
  const intre = (x: number, i: [number, number]) => x >= i[0] && x <= i[1]
  const parte = (x: number, i: [number, number]) => (x - i[0]) / (i[1] - i[0])
  const strobo = intre(v(h.shutter), p.shutter.strobo)
  const c = v(h.culoare)
  const k = p.culori.findIndex((x) => intre(c, x.interval))
  // Între două culori întregi roata arată câte o jumătate din fiecare.
  const dupa = k < 0 ? p.culori.findIndex((x) => x.interval[0] > c) : -1
  const culoare = k >= 0 ? p.culori[k] : dupa > 0 ? p.culori[dupa - 1] : undefined
  const hex2 = k < 0 && dupa > 0 ? p.culori[dupa].hex : null
  const gobo = p.gobouri.findIndex((g) => intre(v(h.gobo), g.interval) || intre(v(h.gobo), g.tremurat)) + 1
  const rot = v(h.prisma_rotire)
  // Drumul invers față de motor: din unghiurile aparatului în direcția din sală.
  let pan = ((v(h.pan) * 256 + v(h.pan_fin)) / 65535) * p.pan_grade - p.pan_fata
  let tilt = ((v(h.tilt) * 256 + v(h.tilt_fin)) / 65535) * p.tilt_grade - p.tilt_grade / 2
  if (m.intoarce) pan = -pan
  if (m.pe_case) { pan = -pan; tilt = 180 - tilt }
  return {
    lateral: pan - m.corectie[0],
    inaltime: tilt - m.corectie[1],
    hex: culoare?.hex ?? '#ffffff',
    hex2,
    roata: intre(c, p.roata) ? 0.3 + 2.7 * parte(c, p.roata) : 0,
    intensitate: deschis || strobo ? v(h.dimmer) / 255 : 0,
    strobo: strobo ? 2 + 10 * parte(v(h.shutter), p.shutter.strobo) : 0,
    gobo,
    tremurat: gobo > 0 && intre(v(h.gobo), p.gobouri[gobo - 1].tremurat),
    prisma: intre(v(h.prisma), p.prisma.cu),
    rotire: intre(rot, p.prisma.spre_stanga) ? parte(rot, p.prisma.spre_stanga) - 1
      : intre(rot, p.prisma.spre_dreapta) ? parte(rot, p.prisma.spre_dreapta) : 0,
    frost: intre(v(h.frost), p.frost.cu),
  }
}
