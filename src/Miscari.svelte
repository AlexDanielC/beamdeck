<script lang="ts">
  // Mișcările beam-urilor. Fiecare își ține minte reglajele.
  import Feluri from './Feluri.svelte'
  import Reglaj from './Reglaj.svelte'
  import type { Fel, Miscare, Reglaje } from './motor'

  let { miscare, pune, schimba }: {
    miscare: Miscare; pune: (m: Miscare) => void; schimba: (r: Partial<Reglaje>) => void
  } = $props()

  const MISCARI: { fel: Fel; nume: string; desen: string }[] = [
    { fel: 'cerc', nume: 'Cerc', desen: 'M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16' },
    { fel: 'opt', nume: 'Opt', desen: 'M12 12C9 7 3 7 3 12s6 5 9 0s9-5 9 0s-6 5-9 0' },
    { fel: 'val', nume: 'Val', desen: 'M2 12c2.5-7 5-7 7 0s4.5 7 7 0s3.5-7 6 0' },
    { fel: 'lateral', nume: 'Stânga–dreapta', desen: 'M3 12h18M7 8l-4 4l4 4M17 8l4 4l-4 4' },
    { fel: 'vertical', nume: 'Sus–jos', desen: 'M12 3v18M8 7l4-4l4 4M8 17l4 4l4-4' },
    { fel: 'evantai', nume: 'Evantai', desen: 'M12 20L3 6M12 20L9 4M12 20L15 4M12 20L21 6' },
    { fel: 'foarfeca', nume: 'Foarfecă', desen: 'M5 20L19 4M19 20L5 4' },
    { fel: 'plimbare', nume: 'Plimbare', desen: 'M3 17c2-9 6-9 7-3s5 7 5 0s-5-7-3-9s8-1 9 6' },
  ]
  const r = $derived(miscare.reglaje[miscare.fel]!)
</script>

<Feluri eticheta="Mișcare" oprit="Pe loc" feluri={MISCARI} ales={miscare.pornita ? miscare.fel : null}
  alege={(fel) => pune(fel ? { ...miscare, pornita: true, fel } : { ...miscare, pornita: false })} />
<fieldset class="reglaje" disabled={!miscare.pornita}>
  <Reglaj nume="Viteză" valoare={r.viteza} min={0.5} max={60} fin
    arata={(v) => `${v.toLocaleString('ro', { maximumFractionDigits: 1 })} ture/min`} schimba={(viteza) => schimba({ viteza })} />
  <Reglaj nume="Mărime" valoare={r.marime} min={1} max={60} arata={(v) => `${v}°`} schimba={(marime) => schimba({ marime })} />
  <Reglaj nume="Diferență între beam-uri" valoare={Math.round(r.decalaj * 100)}
    arata={(v) => (v === 0 || (v === 100 && miscare.fel !== 'plimbare') ? 'deloc' : `${v}%`)} schimba={(v) => schimba({ decalaj: v / 100 })} />
</fieldset>
