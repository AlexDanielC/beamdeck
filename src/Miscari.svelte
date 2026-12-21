<script lang="ts">
  // Toate mișcările: cele BeamDeck (cu desen) și cele clasice, din LumiDMX. Fiecare își ține minte reglajele.
  import Feluri from './Feluri.svelte'
  import Reglaj from './Reglaj.svelte'
  import { MISCARI } from './miscari'
  import { areMod, IMPORT, type DespreImport, type Miscare, type Mod, type Reglaje } from './motor'

  let { miscare, clasice, pune, schimba }: {
    miscare: Miscare; clasice: DespreImport[]; pune: (m: Miscare) => void; schimba: (r: Partial<Reglaje>) => void
  } = $props()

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
    <div class="moduri" data-ghid="moduri" role="group" aria-label="Cum merg beam-urile unul față de altul">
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
