// Numele și desenele mișcărilor BeamDeck, folosite de lista de mișcări și de momente.
import { IMPORT, type Fel } from './motor'

export const MISCARI: { fel: Fel; nume: string; desen: string }[] = [
  { fel: 'spre_centru', nume: 'Spre centru', desen: 'M4 5l6 14M20 5l-6 14M12 5v14' },
  { fel: 'cerc', nume: 'Cerc', desen: 'M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16' },
  { fel: 'opt', nume: 'Opt', desen: 'M12 12C9 7 3 7 3 12s6 5 9 0s9-5 9 0s-6 5-9 0' },
  { fel: 'clepsidra', nume: 'Clepsidră', desen: 'M5 4h14L5 20h14z' },
  { fel: 'stea', nume: 'Stea', desen: 'M12 3l5.3 17L3.4 9.4h17.2L6.7 20z' },
  { fel: 'zig_zag', nume: 'Zig-zag', desen: 'M4 4l16 4L4 12l16 4L4 20' },
  { fel: 'val', nume: 'Val', desen: 'M2 12c1.5-6 3-6 4.5 0s3 6 4.5 0s3-6 4.5 0s3 6 4.5 0' },
  { fel: 'lateral', nume: 'Stânga–dreapta', desen: 'M3 12h18M7 8l-4 4l4 4M17 8l4 4l-4 4' },
  { fel: 'vertical', nume: 'Sus–jos', desen: 'M12 3v18M8 7l4-4l4 4M8 17l4 4l4-4' },
  { fel: 'evantai', nume: 'Evantai', desen: 'M12 20L3 6M12 20L9 4M12 20L15 4M12 20L21 6' },
  { fel: 'foarfeca', nume: 'Foarfecă', desen: 'M5 20L19 4M19 20L5 4' },
  { fel: 'tot_ringul', nume: 'Tot ringul', desen: 'M4 6l7 3l-5 6l9-2l-2 7l5-9l-8-4l7-2' },
  { fel: 'plimbare', nume: 'Plimbare', desen: 'M3 17c2-9 6-9 7-3s5 7 5 0s-5-7-3-9s8-1 9 6' },
]

/** Numele unei mișcări, după cheia ei; nimic = „Pe loc”. */
export const numeMiscare = (fel: string | null) =>
  fel === null ? 'Pe loc' : fel.startsWith(IMPORT) ? fel.slice(IMPORT.length) : (MISCARI.find((m) => m.fel === fel)?.nume ?? fel)
