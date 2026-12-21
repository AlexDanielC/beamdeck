<script lang="ts">
  // Panoul de jos: mișcările, cele importate, jocurile de culori și de lumini, plus ritmul comun.
  import Importate from './Importate.svelte'
  import JocuriCulori from './JocuriCulori.svelte'
  import JocuriLumini from './JocuriLumini.svelte'
  import Miscari from './Miscari.svelte'
  import { IMPORT, type DespreImport, type Jocuri, type Miscare, type Profil, type Reglaje } from './motor'

  let { profil, miscare, jocuri, proiect, importate, puneMiscarea, puneJocurile, importa }: {
    profil: Profil; miscare: Miscare; jocuri: Jocuri; proiect: string; importate: DespreImport[]
    puneMiscarea: (m: Miscare) => void; puneJocurile: (j: Jocuri) => void
    /** Aduce mișcările din proiectul LumiDMX; întoarce textul erorii, gol dacă a mers. */
    importa: (f: File) => Promise<string>
  } = $props()

  type Strat = 'miscare' | 'importate' | 'culori' | 'lumini'
  const STRATURI: Record<Strat, { nume: string; pas: string; batai: number[]; initial: number; max: number }> = {
    miscare: { nume: 'Mișcare', pas: 'o tură la', batai: [2, 4, 8, 16], initial: 8, max: 60 },
    importate: { nume: 'LumiDMX', pas: 'o tură la', batai: [8, 16, 32, 64], initial: 32, max: 60 },
    culori: { nume: 'Culori', pas: 'o schimbare la', batai: [1, 2, 4, 8], initial: 4, max: 180 },
    lumini: { nume: 'Lumini', pas: 'un pas la', batai: [0.5, 1, 2, 4], initial: 1, max: 300 },
  }
  const NUME = Object.keys(STRATURI) as Strat[]
  let strat = $state<Strat>('miscare')
  const numeStrat = (s: Strat) => (s === 'importate' && proiect ? proiect : STRATURI[s].nume)

  const importata = $derived(miscare.fel.startsWith(IMPORT))
  const r = $derived(miscare.reglaje[miscare.fel])
  const reglaje = (x: Partial<Reglaje>): Miscare => ({ ...miscare, reglaje: { ...miscare.reglaje, [miscare.fel]: { ...r!, ...x } } })
  const pornit = $derived<Record<Strat, boolean>>({
    miscare: miscare.pornita && !importata, importate: miscare.pornita && importata,
    culori: jocuri.culori.pornit, lumini: jocuri.lumini.pornit,
  })
  const viteza = $derived<Record<Strat, number>>({
    miscare: r?.viteza ?? 0, importate: r?.viteza ?? 0, culori: jocuri.culori.viteza, lumini: jocuri.lumini.viteza,
  })

  function puneViteze(v: Partial<Record<Strat, number>>) {
    const m = v.miscare ?? v.importate
    if (m) puneMiscarea(reglaje({ viteza: m }))
    if (v.culori || v.lumini) puneJocurile({
      ...jocuri,
      culori: { ...jocuri.culori, viteza: v.culori ?? jocuri.culori.viteza },
      lumini: { ...jocuri.lumini, viteza: v.lumini ?? jocuri.lumini.viteza },
    })
  }
  function initiale() {
    const rest = { ...miscare.reglaje }
    delete rest[miscare.fel]
    puneMiscarea({ ...miscare, reglaje: rest })
  }

  // ---------- Proiectul LumiDMX ----------
  let fisier = $state<HTMLInputElement>()
  let eroare = $state('')
  async function alesFisier() {
    const f = fisier?.files?.[0]
    if (fisier) fisier.value = ''
    if (f) eroare = await importa(f)
  }

  // ---------- Ritmul melodiei, același pentru tot ----------
  let apasari = $state.raw<number[]>([])
  let tempo = $state(0)
  const merge = (s: Strat, n: number) => tempo / n <= STRATURI[s].max
  /** La câte bătăi merge acum; nimic dacă viteza a fost aleasă de mână. */
  const peBatai = (s: Strat) => STRATURI[s].batai.find((n) => tempo && Math.abs(viteza[s] - tempo / n) < 0.01)
  function tap() {
    const acum = performance.now()
    const vechi = apasari.length && acum - apasari[apasari.length - 1] < 2000 ? apasari : []
    // Cele care merg deja în ritm îl urmează; stratul deschis intră și el.
    const urmeaza = NUME.filter((s) => pornit[s]).map((s) => [s, peBatai(s) ?? (s === strat ? STRATURI[s].initial : 0)] as const)
    apasari = [...vechi, acum].slice(-9)
    // Primele două apăsări nu ajung pentru un ritm sigur.
    if (apasari.length < 3) return
    tempo = 60000 / ((acum - apasari[0]) / (apasari.length - 1))
    const v: Partial<Record<Strat, number>> = {}
    for (const [s, n] of urmeaza) if (n) v[s] = tempo / (merge(s, n) ? n : STRATURI[s].batai[3])
    puneViteze(v)
  }
  function tasta(e: KeyboardEvent) {
    if (e.key.toLowerCase() === 't' && !e.repeat && !e.ctrlKey && !e.altKey && !e.metaKey) tap()
  }
</script>

<svelte:window onkeydown={tasta} />
<input bind:this={fisier} type="file" accept=".x1" hidden onchange={alesFisier} />

<section class="panou">
  <div class="straturi" role="tablist" aria-label="Ce reglezi">
    {#each NUME as s (s)}
      <button role="tab" aria-selected={strat === s} class:merge={pornit[s]} title={numeStrat(s)} onclick={() => (strat = s)}>
        <span>{numeStrat(s)}</span>
      </button>
    {/each}
  </div>
  <div class="continut">
    {#if strat === 'miscare'}
      <Miscari {miscare} pune={puneMiscarea} schimba={(x) => puneMiscarea(reglaje(x))} />
    {:else if strat === 'importate'}
      <Importate {miscare} {importate} {eroare} pune={puneMiscarea} schimba={(x) => puneMiscarea(reglaje(x))}
        alegeFisier={() => fisier?.click()} />
    {:else if strat === 'culori'}
      <JocuriCulori {profil} joc={jocuri.culori} pune={(culori) => puneJocurile({ ...jocuri, culori })} />
    {:else}
      <JocuriLumini joc={jocuri.lumini} strobo={jocuri.strobo} blitz={jocuri.blitz} pune={(lumini) => puneJocurile({ ...jocuri, lumini })}
        puneStrobo={(strobo) => puneJocurile({ ...jocuri, strobo })} puneBlitz={(blitz) => puneJocurile({ ...jocuri, blitz })} />
    {/if}
    {#if strat !== 'importate' || importate.length}
      <div class="jos">
        <button class="tap" onpointerdown={(e) => { if (e.button === 0) tap() }} onclick={(e) => { if (e.detail === 0) tap() }}>Tap</button>
        {#if tempo}
          <span class="tempo">{Math.round(tempo)} bătăi/min, {STRATURI[strat].pas}</span>
          <div class="batai" role="group" aria-label="La câte bătăi">
            {#each STRATURI[strat].batai as n (n)}
              <button aria-pressed={peBatai(strat) === n} disabled={!pornit[strat] || !merge(strat, n)}
                onclick={() => puneViteze({ [strat]: tempo / n })}>{n === 0.5 ? '½' : n}</button>
            {/each}
          </div>
          <span>bătăi</span>
        {:else}
          <span>{apasari.length ? 'Mai apasă, în ritm' : 'Apasă în ritmul melodiei, cu mouse-ul sau tasta T'}</span>
        {/if}
        <span class="spatiu"></span>
        {#if strat === 'importate'}
          {#if eroare}<span class="eroare-text" role="alert">{eroare}</span>{/if}
          <button class="buton" title="Înlocuiește mișcările importate cu cele din alt proiect" onclick={() => fisier?.click()}>Alt proiect</button>
        {/if}
        {#if strat === 'miscare' || strat === 'importate'}
          <button class="buton" disabled={!pornit[strat]} onclick={initiale}>Valori inițiale</button>
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .panou { display: grid; grid-template-columns: 112px minmax(0, 1fr); gap: 12px; padding: 8px 12px 8px 8px; border-radius: 12px; background: var(--panou); }
  .straturi { display: grid; gap: 4px; padding: 4px; border-radius: 10px; background: var(--fund); }
  .straturi button { display: flex; align-items: center; justify-content: space-between; gap: 6px; min-width: 0; padding: 0 10px; border-radius: 7px; font-weight: 600; color: var(--text-2); }
  /* Numele lung al proiectului încape pe două rânduri. */
  .straturi span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; line-height: 1.15; text-align: left; }
  .straturi button:hover { color: var(--text); }
  .straturi button[aria-selected='true'] { background: var(--panou-2); color: var(--text); }
  .straturi .merge::after { content: ''; flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .continut { display: flex; flex-direction: column; gap: 8px; min-height: 184px; min-width: 0; }

  .jos { display: flex; align-items: center; gap: 10px; min-height: 34px; margin-top: auto; color: var(--text-2); }
  .spatiu { flex: 1; }
  .tap, .buton { padding: 6px 14px; border-radius: 8px; background: var(--panou-2); color: var(--text); font-weight: 600; }
  .tap { min-width: 84px; touch-action: none; }
  .tap:active { background: var(--accent); color: var(--pe-accent); }
  .buton:enabled:hover { background: var(--linie); }
  .buton:disabled { opacity: 0.4; }
  .tempo { font-variant-numeric: tabular-nums; }
  .batai { display: flex; gap: 2px; padding: 3px; border-radius: 8px; background: var(--fund); }
  .batai button { min-width: 34px; padding: 3px 6px; border-radius: 6px; font-weight: 600; }
  .batai button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  .batai button:disabled { opacity: 0.35; }
  .eroare-text { color: var(--rau); }
</style>
