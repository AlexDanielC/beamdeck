<script lang="ts">
  // Mișcările beam-urilor, cu reglajele lor. Fiecare mișcare își ține minte reglajele.
  import Reglaj from './Reglaj.svelte'
  import type { Fel, Miscare, Reglaje } from './motor'

  let { miscare, pune }: { miscare: Miscare; pune: (m: Miscare) => void } = $props()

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
  const BATAI = [2, 4, 8, 16]
  const VMIN = 0.5
  const VMAX = 60

  const r = $derived(miscare.reglaje[miscare.fel]!)
  /** Evantaiul și foarfeca sunt deja simetrice. */
  const cuOglinda = $derived(miscare.fel !== 'evantai' && miscare.fel !== 'foarfeca')
  const schimba = (x: Partial<Reglaje>) => pune({ ...miscare, reglaje: { ...miscare.reglaje, [miscare.fel]: { ...r, ...x } } })
  function initiale() {
    const reglaje = { ...miscare.reglaje }
    delete reglaje[miscare.fel]
    pune({ ...miscare, reglaje })
  }

  // Viteza crește în proporții egale, ca vitezele mici să se poată regla fin.
  const laCursor = (v: number) => (Math.log(Math.max(v, VMIN) / VMIN) / Math.log(VMAX / VMIN)) * 100
  const dinCursor = (p: number) => VMIN * (VMAX / VMIN) ** (p / 100)
  const numar = (v: number) => v.toLocaleString('ro', { maximumFractionDigits: 1 })

  // ---------- Ritmul melodiei ----------
  let apasari = $state.raw<number[]>([])
  let tempo = $state(0)
  const merge = (n: number) => tempo / n <= VMAX
  const peBataie = $derived(BATAI.find((n) => tempo && Math.abs(r.viteza - tempo / n) < 0.01))
  function tap() {
    if (!miscare.pornita) return
    const acum = performance.now()
    const vechi = apasari.length && acum - apasari[apasari.length - 1] < 2000 ? apasari : []
    const n = peBataie ?? 8
    apasari = [...vechi, acum].slice(-9)
    // Primele două apăsări nu ajung pentru un ritm sigur.
    if (apasari.length < 3) return
    tempo = 60000 / ((acum - apasari[0]) / (apasari.length - 1))
    schimba({ viteza: tempo / (merge(n) ? n : 16) })
  }
  function tasta(e: KeyboardEvent) {
    if (e.key.toLowerCase() === 't' && !e.repeat && !e.ctrlKey && !e.altKey && !e.metaKey) tap()
  }
</script>

<svelte:window onkeydown={tasta} />

<section class="miscari">
  <div class="feluri" role="group" aria-label="Mișcare">
    <button aria-pressed={!miscare.pornita} onclick={() => pune({ ...miscare, pornita: false })}>
      <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="2.5" /></svg>Pe loc
    </button>
    {#each MISCARI as m (m.fel)}
      <button aria-pressed={miscare.pornita && miscare.fel === m.fel} onclick={() => pune({ ...miscare, pornita: true, fel: m.fel })}>
        <svg viewBox="0 0 24 24"><path d={m.desen} /></svg>{m.nume}
      </button>
    {/each}
  </div>

  <fieldset disabled={!miscare.pornita}>
    <div class="reglaje">
      <Reglaj nume="Viteză" valoare={laCursor(r.viteza)} pas={0.5} arata={() => `${numar(r.viteza)} ture/min`}
        schimba={(p) => schimba({ viteza: dinCursor(p) })} />
      <Reglaj nume="Mărime" valoare={r.marime} min={1} max={60} arata={(v) => `${v}°`} schimba={(marime) => schimba({ marime })} />
      <Reglaj nume="Diferență între beam-uri" valoare={Math.round(r.decalaj * 100)}
        arata={(v) => (v === 0 || (v === 100 && miscare.fel !== 'plimbare') ? 'deloc' : `${v}%`)} schimba={(v) => schimba({ decalaj: v / 100 })} />
    </div>
    <div class="jos">
      <button class="tap" onpointerdown={(e) => { if (e.button === 0) tap() }} onclick={(e) => { if (e.detail === 0) tap() }}>Tap</button>
      {#if tempo}
        <span class="tempo">{Math.round(tempo)} bătăi/min, o tură la</span>
        <div class="batai" role="group" aria-label="O tură la câte bătăi">
          {#each BATAI as n (n)}
            <button aria-pressed={peBataie === n} disabled={!merge(n)} onclick={() => schimba({ viteza: tempo / n })}>{n}</button>
          {/each}
        </div>
        <span>bătăi</span>
      {:else}
        <span>{apasari.length ? 'Mai apasă, în ritm' : 'Apasă în ritmul melodiei, cu mouse-ul sau tasta T'}</span>
      {/if}
      <span class="spatiu"></span>
      {#if cuOglinda}
        <label title="Beam-urile din stânga fac invers față de cele din dreapta">
          <input type="checkbox" checked={r.oglinda} onchange={(e) => schimba({ oglinda: e.currentTarget.checked })} />Oglindă
        </label>
      {/if}
      <button class="initiale" onclick={initiale}>Valori inițiale</button>
    </div>
  </fieldset>
</section>

<style>
  .miscari { padding: 8px 12px 10px; border-radius: 12px; background: var(--panou); }
  .feluri { display: grid; grid-template-columns: repeat(9, 1fr); gap: 4px; }
  .feluri button { display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 6px 2px; border-radius: 8px; font-size: 13px; font-weight: 600; color: var(--text-2); white-space: nowrap; }
  .feluri button:hover { background: var(--panou-2); }
  .feluri button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  svg { width: 24px; height: 24px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  circle { fill: currentColor; }

  fieldset { border: 0; padding: 0; min-width: 0; transition: opacity 0.12s; }
  fieldset:disabled { opacity: 0.4; }
  .reglaje { display: grid; grid-template-columns: repeat(3, 1fr); gap: 24px; margin-top: 8px; }
  .jos { display: flex; align-items: center; gap: 10px; min-height: 34px; margin-top: 4px; color: var(--text-2); }
  .spatiu { flex: 1; }
  .tap, .initiale { padding: 6px 14px; border-radius: 8px; background: var(--panou-2); color: var(--text); font-weight: 600; }
  .tap { min-width: 84px; touch-action: none; }
  .tap:active { background: var(--accent); color: var(--pe-accent); }
  button:enabled.initiale:hover { background: var(--linie); }
  .tempo { font-variant-numeric: tabular-nums; }
  .batai { display: flex; gap: 2px; padding: 3px; border-radius: 8px; background: var(--fund); }
  .batai button { min-width: 34px; padding: 3px 6px; border-radius: 6px; font-weight: 600; }
  .batai button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  .batai button:disabled { opacity: 0.35; }
  label { display: flex; align-items: center; gap: 8px; cursor: pointer; color: var(--text); }
  label input { width: 18px; height: 18px; margin: 0; accent-color: var(--accent); }
</style>
