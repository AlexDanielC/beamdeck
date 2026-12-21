<script lang="ts">
  // Toate mișcările: cele BeamDeck (cu desen) și cele clasice, din LumiDMX. Fiecare își ține minte reglajele.
  import Feluri from './Feluri.svelte'
  import Reglaj from './Reglaj.svelte'
  import { areMod, IMPORT, type DespreImport, type Fel, type Miscare, type Mod, type Reglaje } from './motor'

  let { miscare, clasice, pune, schimba }: {
    miscare: Miscare; clasice: DespreImport[]; pune: (m: Miscare) => void; schimba: (r: Partial<Reglaje>) => void
  } = $props()

  const MISCARI: { fel: Fel; nume: string; desen: string }[] = [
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
  const MODURI: { mod: Mod; nume: string; ajutor: string }[] = [
    { mod: 'impreuna', nume: 'Împreună', ajutor: 'Aceeași figură, fiecare beam pe urma celui dinainte' },
    { mod: 'oglinda', nume: 'Oglindă', ajutor: 'Beam-urile din stânga fac invers față de cele din dreapta' },
    { mod: 'alternativ', nume: 'Alternativ', ajutor: '1 și 3 într-o parte, 2 și 4 în cealaltă' },
    { mod: 'haotic', nume: 'Haotic', ajutor: 'Fiecare beam cu ritmul și sensul lui' },
  ]
  const toate = $derived<{ fel: string; nume: string; desen?: string }[]>([
    ...MISCARI, ...clasice.map((m) => ({ fel: IMPORT + m.nume, nume: m.nume })),
  ])
  const fel = $derived(miscare.fel)
  const clasica = $derived(clasice.find((m) => IMPORT + m.nume === fel))
  const pornita = $derived(miscare.pornita)
  const r = $derived(miscare.reglaje[fel])
  // La cele clasice, viteza și mărimea sunt în procente din original: 100% = exact ca în LumiDMX.
  const original = $derived(clasica ? 60 / clasica.durata : 1)
  const grade = (v: number) => `${v}°`
</script>

<Feluri eticheta="Mișcare" oprit="Pe loc" feluri={toate} coloane={7} compact
  ales={pornita ? fel : null} alege={(f) => pune(f ? { ...miscare, pornita: true, fel: f } : { ...miscare, pornita: false })} />
<fieldset class="reglaje" disabled={!pornita || !r}>
  {#if pornita && fel === 'spre_centru'}
    <Reglaj nume="Cât de strânse" valoare={r?.marime ?? 15} min={1} max={40} arata={grade} schimba={(marime) => schimba({ marime })} />
    <p class="ajutor">Beam-urile din margini bat spre mijlocul scenei. Direcția le mută pe toate.</p>
  {:else if pornita && clasica}
    <Reglaj nume="Viteză" valoare={r?.viteza ?? original} min={original / 4} max={Math.min(60, original * 4)} fin
      arata={(v) => `${Math.round((v / original) * 100)}% din original`} schimba={(viteza) => schimba({ viteza })} />
    <Reglaj nume="Mărime" valoare={r?.marime ?? 100} min={25} max={200} pas={5}
      arata={(v) => `${v}% din original`} schimba={(marime) => schimba({ marime })} />
    <p class="ajutor dupa-doua">Din LumiDMX, mai lină. Direcția o mută toată.</p>
  {:else}
    <Reglaj nume="Viteză" valoare={r?.viteza ?? 6} min={0.5} max={60} fin
      arata={(v) => `${v.toLocaleString('ro', { maximumFractionDigits: 1 })} ture/min`} schimba={(viteza) => schimba({ viteza })} />
    <Reglaj nume="Mărime" valoare={r?.marime ?? 30} min={1} max={60} arata={grade} schimba={(marime) => schimba({ marime })} />
    <Reglaj nume="Între beam-uri" valoare={Math.round((r?.decalaj ?? 0) * 100)}
      arata={(v) => (v === 0 || (v === 100 && fel !== 'plimbare' && fel !== 'tot_ringul') ? 'deloc' : `${v}%`)}
      schimba={(v) => schimba({ decalaj: v / 100 })} />
    <div class="moduri" role="group" aria-label="Cum merg beam-urile unul față de altul">
      {#each MODURI as m (m.mod)}
        <button title={m.ajutor} disabled={!areMod(fel)} aria-pressed={areMod(fel) && r?.mod === m.mod} onclick={() => schimba({ mod: m.mod })}>{m.nume}</button>
      {/each}
    </div>
  {/if}
</fieldset>

<style>
  .reglaje { grid-template-columns: 1fr 1fr 1fr auto; align-items: end; }
  .ajutor { grid-column: 2 / -1; align-self: center; color: var(--text-2); }
  .ajutor.dupa-doua { grid-column: 3 / -1; }
  .moduri { display: flex; gap: 2px; padding: 3px; margin-bottom: 2px; border-radius: 8px; background: var(--fund); }
  .moduri button { padding: 4px 9px; border-radius: 6px; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .moduri button:enabled:hover { color: var(--text); }
  .moduri button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  .moduri button:disabled { opacity: 0.4; cursor: default; }
</style>
