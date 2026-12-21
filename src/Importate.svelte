<script lang="ts">
  // Mișcările aduse dintr-un proiect LumiDMX, cu numele și timpii lor.
  import Feluri from './Feluri.svelte'
  import Reglaj from './Reglaj.svelte'
  import { IMPORT, type DespreImport, type Miscare, type Reglaje } from './motor'

  let { miscare, importate, pune, schimba, alegeFisier, eroare }: {
    miscare: Miscare; importate: DespreImport[]; pune: (m: Miscare) => void; schimba: (r: Partial<Reglaje>) => void
    alegeFisier: () => void; eroare: string
  } = $props()

  const feluri = $derived(importate.map((m) => ({ fel: IMPORT + m.nume, nume: m.nume })))
  const aleasa = $derived(importate.find((m) => IMPORT + m.nume === miscare.fel))
  const pornita = $derived(miscare.pornita && !!aleasa)
  const r = $derived(aleasa ? miscare.reglaje[miscare.fel] : undefined)
  // Viteza și mărimea, în procente din original: 100% = exact ca în LumiDMX.
  const original = $derived(aleasa ? 60 / aleasa.durata : 1)
</script>

{#if importate.length}
  <div class="lista">
    <Feluri eticheta="Mișcări importate" feluri={feluri} coloane={7} compact ales={pornita ? miscare.fel : null}
      alege={(f) => pune(f ? { ...miscare, pornita: true, fel: f } : { ...miscare, pornita: false })} />
  </div>
  <fieldset class="reglaje" disabled={!pornita || !r}>
    <Reglaj nume="Viteză" valoare={r?.viteza ?? original} min={original / 4} max={Math.min(60, original * 4)} fin
      arata={(v) => `${Math.round((v / original) * 100)}% din original`} schimba={(viteza) => schimba({ viteza })} />
    <Reglaj nume="Mărime" valoare={r?.marime ?? 100} min={25} max={200} pas={5}
      arata={(v) => `${v}% din original`} schimba={(marime) => schimba({ marime })} />
    <p class="ajutor">Pornesc din locul în care erau programate. Direcția mută toată figura.</p>
  </fieldset>
{:else}
  <div class="gol">
    <p>Adu mișcările dintr-un proiect LumiDMX (fișier <b>.x1</b>): fiecare beam își păstrează drumul și timpii,
      doar că merge mai lin. Proiectul rămâne doar pe acest calculator.</p>
    <button class="buton" onclick={alegeFisier}>Alege proiectul LumiDMX</button>
    {#if eroare}<p class="eroare-text" role="alert">{eroare}</p>{/if}
  </div>
{/if}

<style>
  .reglaje { align-items: center; }
  .ajutor { color: var(--text-2); }
  .gol { display: flex; flex-direction: column; align-items: flex-start; gap: 10px; max-width: 640px; padding-top: 6px; color: var(--text-2); }
  .gol b { color: var(--text); }
  .buton { padding: 7px 14px; border-radius: 8px; background: var(--panou-2); color: var(--text); font-weight: 600; }
  .buton:hover { background: var(--linie); }
  .eroare-text { color: var(--rau); }
</style>
