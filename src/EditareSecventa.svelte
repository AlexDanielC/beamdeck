<script lang="ts">
  // Pașii unei secvențe, în modul Editare: efectul și câte măsuri ține fiecare. Se salvează pe loc.
  import { MASURI, NUME_EFECT, PASI_MAX, type Efect, type PasEfect, type Secventa } from './motor'

  let { secventa, pune, inchide }: { secventa: Secventa; pune: (pasi: PasEfect[]) => void; inchide: () => void } = $props()

  const EFECTE = Object.keys(NUME_EFECT) as Efect[]
  const schimba = (k: number, x: Partial<PasEfect>) => pune(secventa.pasi.map((p, j) => (j === k ? { ...p, ...x } : p)))
  const total = $derived(secventa.pasi.reduce((s, p) => s + p.masuri, 0))
</script>

<section class="editor" aria-label="Pașii secvenței {secventa.nume}">
  <header>
    <h3>{secventa.nume} <span>{total} {total === 1 ? 'măsură' : 'măsuri'} în total, apoi revine momentul</span></h3>
    <button class="gata" onclick={inchide}>Gata</button>
  </header>
  <ol>
    {#each secventa.pasi as p, k (k)}
      <li>
        <span class="nr">{k + 1}</span>
        <select aria-label="Efectul pasului {k + 1}" value={p.efect} onchange={(e) => schimba(k, { efect: e.currentTarget.value as Efect })}>
          {#each EFECTE as e (e)}<option value={e}>{NUME_EFECT[e]}</option>{/each}
        </select>
        <select aria-label="Câte măsuri ține pasul {k + 1}" value={p.masuri} onchange={(e) => schimba(k, { masuri: +e.currentTarget.value })}>
          {#each MASURI as m (m)}<option value={m}>{m} {m === 1 ? 'măsură' : 'măsuri'}</option>{/each}
        </select>
        {#if secventa.pasi.length > 1}
          <button class="scoate" aria-label="Scoate pasul {k + 1}" title="Scoate pasul" onclick={() => pune(secventa.pasi.filter((_, j) => j !== k))}>×</button>
        {/if}
      </li>
    {/each}
    {#if secventa.pasi.length < PASI_MAX}
      <li><button class="adauga" onclick={() => pune([...secventa.pasi, { efect: 'strobo', masuri: 4 }])}>+ Pas</button></li>
    {/if}
  </ol>
</section>

<style>
  .editor { padding: 10px 12px; border-radius: 12px; background: var(--panou); box-shadow: inset 0 0 0 2px var(--accent); }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 8px; }
  h3 { margin: 0; font-size: 15px; }
  h3 span { margin-left: 8px; font-weight: 400; font-size: 13px; color: var(--text-2); }
  ol { display: flex; flex-wrap: wrap; gap: 8px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 6px; padding: 4px 6px; border-radius: 10px; background: var(--panou-2); }
  .nr { width: 20px; text-align: center; font-weight: 700; color: var(--text-2); }
  select { padding: 5px 6px; border-radius: 7px; border: 1px solid var(--linie); background: var(--fund); color: var(--text); font: inherit; font-size: 13px; }
  .scoate { width: 26px; height: 26px; border-radius: 7px; background: none; color: var(--text-2); font-size: 18px; line-height: 1; }
  .scoate:hover { background: var(--linie); color: var(--text); }
  .adauga, .gata { padding: 6px 12px; border-radius: 8px; background: var(--panou-2); font-weight: 600; }
  .adauga { background: none; }
  .gata { background: var(--accent); color: var(--pe-accent); }
</style>
