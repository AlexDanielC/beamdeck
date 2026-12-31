<script lang="ts">
  // Panoul de jos: momentele, mișcările, jocurile de culori și de lumini, plus ritmul comun.
  import JocuriCulori from './JocuriCulori.svelte'
  import JocuriLumini from './JocuriLumini.svelte'
  import Miscari from './Miscari.svelte'
  import Momente, { type ActiuniMomente } from './Momente.svelte'
  import Wash from './Wash.svelte'
  import { onMount } from 'svelte'
  import { IMPORT, puneTempo, schimbaTempo, type DespreImport, type Jocuri, type Miscare, type Moment, type Profil, type Reglaje, type StareWash } from './motor'

  type Strat = 'miscare' | 'culori' | 'lumini'
  let { profil, miscare, jocuri, clasice, momente, moment, puneMiscarea, puneJocurile, actiuni, wash, puneWash, editare = $bindable(), fila = $bindable(), strat = $bindable() }: {
    profil: Profil; miscare: Miscare; jocuri: Jocuri; clasice: DespreImport[]; momente: Moment[]; moment: number | null
    puneMiscarea: (m: Miscare) => void; puneJocurile: (j: Jocuri) => void
    actiuni: ActiuniMomente; editare: boolean
    /** Wash-ul, doar dacă e folosit azi. */
    wash: StareWash | null; puneWash: (w: StareWash) => void
    /** Fila deschisă: momentele, unul dintre straturi sau wash-ul. */
    fila: 'momente' | 'straturi' | 'wash'; strat: Strat
  } = $props()

  const STRATURI: Record<Strat, { nume: string; pas: string; batai: number[]; initial: number; max: number }> = {
    miscare: { nume: 'Mișcare', pas: 'o tură la', batai: [2, 4, 8, 16], initial: 8, max: 60 },
    culori: { nume: 'Culori', pas: 'o schimbare la', batai: [1, 2, 4, 8], initial: 4, max: 180 },
    lumini: { nume: 'Lumini', pas: 'un pas la', batai: [0.5, 1, 2, 4], initial: 1, max: 300 },
  }
  const NUME = Object.keys(STRATURI) as Strat[]

  const importata = $derived(miscare.fel.startsWith(IMPORT))
  const r = $derived(miscare.reglaje[miscare.fel])
  const reglaje = (x: Partial<Reglaje>): Miscare => ({ ...miscare, reglaje: { ...miscare.reglaje, [miscare.fel]: { ...r!, ...x } } })
  const pornit = $derived<Record<Strat, boolean>>({ miscare: miscare.pornita, culori: jocuri.culori.pornit, lumini: jocuri.lumini.pornit })
  const viteza = $derived<Record<Strat, number>>({ miscare: r?.viteza ?? 0, culori: jocuri.culori.viteza, lumini: jocuri.lumini.viteza })
  /** Mișcările clasice sunt lungi: o tură ține mai multe bătăi. */
  const batai = (s: Strat) => (s === 'miscare' && importata ? [8, 16, 32, 64] : STRATURI[s].batai)
  const initial = (s: Strat) => (s === 'miscare' && importata ? 32 : STRATURI[s].initial)

  function puneViteze(v: Partial<Record<Strat, number>>) {
    if (v.miscare) puneMiscarea(reglaje({ viteza: v.miscare }))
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

  // ---------- Ritmul melodiei, același pentru tot ----------
  let apasari = $state.raw<number[]>([])
  /** BPM-ul piesei: din Tap sau scris de mână; se ține minte. Motorul pornește tot de la 128. */
  const BPM_MIN = 40, BPM_MAX = 250
  const bpmBun = (v: number) => Math.min(BPM_MAX, Math.max(BPM_MIN, v))
  let tempo = $state(bpmBun(Number(localStorage.getItem('tempo')) || 128))
  $effect(() => localStorage.setItem('tempo', String(tempo)))
  onMount(() => { schimbaTempo(tempo) })
  /** După primele apăsări de Tap: încă nu ajung pentru un ritm. */
  let maiApasa = $state(false)
  let ceasTap: ReturnType<typeof setTimeout> | undefined
  const merge = (s: Strat, n: number) => tempo / n <= STRATURI[s].max
  /** La câte bătăi merge acum; nimic dacă viteza a fost aleasă de mână. */
  const peBatai = (s: Strat) => batai(s).find((n) => tempo && Math.abs(viteza[s] - tempo / n) < 0.01)
  function tap() {
    const acum = performance.now()
    const vechi = apasari.length && acum - apasari[apasari.length - 1] < 2000 ? apasari : []
    // Cele care merg deja în ritm îl urmează; stratul deschis intră și el.
    const urmeaza = NUME.filter((s) => pornit[s]).map((s) => [s, peBatai(s) ?? (fila === 'straturi' && s === strat ? initial(s) : 0)] as const)
    apasari = [...vechi, acum].slice(-9)
    // Primele două apăsări nu ajung pentru un ritm sigur.
    clearTimeout(ceasTap)
    maiApasa = apasari.length < 3
    if (maiApasa) { ceasTap = setTimeout(() => (maiApasa = false), 2000); return }
    tempo = bpmBun(60000 / ((acum - apasari[0]) / (apasari.length - 1)))
    // Secvențele de efecte merg și ele pe tempoul ăsta, cu bătaia pe ultima apăsare.
    puneTempo(tempo)
    const v: Partial<Record<Strat, number>> = {}
    for (const [s, n] of urmeaza) if (n) v[s] = tempo / (merge(s, n) ? n : batai(s)[3])
    puneViteze(v)
  }
  /** BPM scris de mână (sau cu − și +): straturile care mergeau pe bătăi țin pasul cu el. */
  function puneBpm(v: number) {
    if (!Number.isFinite(v)) return
    const nou = bpmBun(Math.round(v))
    if (nou === tempo) return
    const urmeaza = NUME.filter((s) => pornit[s]).map((s) => [s, peBatai(s) ?? 0] as const)
    tempo = nou
    schimbaTempo(nou)
    const viteze: Partial<Record<Strat, number>> = {}
    for (const [s, n] of urmeaza) if (n) viteze[s] = tempo / (merge(s, n) ? n : batai(s)[3])
    puneViteze(viteze)
  }
  // Ținut apăsat, − și + merg singure, tot mai repede.
  let ceasBpm: ReturnType<typeof setTimeout> | undefined
  function tineBpm(pas: number, intarziere = 400) {
    puneBpm(tempo + pas)
    ceasBpm = setTimeout(() => tineBpm(pas, 70), intarziere)
  }
  const lasaBpm = () => clearTimeout(ceasBpm)

  function tasta(e: KeyboardEvent) {
    // Nu când se scrie numele unui moment.
    if (e.target instanceof HTMLInputElement && e.target.type !== 'range' && e.target.type !== 'checkbox') return
    if (e.key.toLowerCase() === 't' && !e.repeat && !e.ctrlKey && !e.altKey && !e.metaKey) tap()
  }
</script>

<svelte:window onkeydown={tasta} />

<section class="panou">
  <div class="straturi" role="tablist" aria-label="Ce reglezi">
    <button role="tab" aria-selected={fila === 'momente'} class:merge={moment !== null} onclick={() => (fila = 'momente')}>
      <span>Momente</span>
    </button>
    {#each NUME as s (s)}
      <button role="tab" aria-selected={fila === 'straturi' && strat === s} class:merge={pornit[s]} onclick={() => { fila = 'straturi'; strat = s }}>
        <span>{STRATURI[s].nume}</span>
      </button>
    {/each}
    {#if wash}
      <button role="tab" aria-selected={fila === 'wash'} onclick={() => (fila = 'wash')}><span>Wash</span></button>
    {/if}
    <div class="bpm" data-ghid="tap">
      <span class="eticheta" title="Bătăi pe minut: ritmul piesei, pentru Pulsație, Blitz pe tempo, secvențe și straturile pe bătăi">BPM</span>
      <div class="numar">
        <button aria-label="BPM mai mic" disabled={tempo <= BPM_MIN} onpointerdown={(e) => { if (e.button === 0) tineBpm(-1) }}
          onpointerup={lasaBpm} onpointerleave={lasaBpm} onclick={(e) => { if (e.detail === 0) puneBpm(tempo - 1) }}>−</button>
        <input type="number" min={BPM_MIN} max={BPM_MAX} value={Math.round(tempo)} aria-label="BPM"
          onchange={(e) => { puneBpm(e.currentTarget.valueAsNumber); e.currentTarget.value = String(Math.round(tempo)) }} />
        <button aria-label="BPM mai mare" disabled={tempo >= BPM_MAX} onpointerdown={(e) => { if (e.button === 0) tineBpm(1) }}
          onpointerup={lasaBpm} onpointerleave={lasaBpm} onclick={(e) => { if (e.detail === 0) puneBpm(tempo + 1) }}>+</button>
      </div>
      <button class="tap" class:mai={maiApasa} title="Apasă de 3–4 ori în ritmul piesei (sau tasta T)"
        onpointerdown={(e) => { if (e.button === 0) tap() }} onclick={(e) => { if (e.detail === 0) tap() }}>{maiApasa ? 'Încă…' : 'Tap'}</button>
    </div>
  </div>
  <div class="continut" data-ghid={fila === 'momente' ? undefined : { miscare: 'miscari', culori: 'jocuri-culori', lumini: 'jocuri-lumini' }[strat]}>
    {#if fila === 'momente'}
      <Momente {profil} {momente} activ={moment} {clasice} {actiuni} bind:editare />
    {:else if fila === 'wash'}
      {#if wash}<Wash {profil} {wash} pune={puneWash} />{/if}
    {:else}
    {#if strat === 'miscare'}
      <Miscari {miscare} {clasice} pune={puneMiscarea} schimba={(x) => puneMiscarea(reglaje(x))} />
    {:else if strat === 'culori'}
      <JocuriCulori {profil} joc={jocuri.culori} pune={(culori) => puneJocurile({ ...jocuri, culori })} preferate />
    {:else}
      <JocuriLumini joc={jocuri.lumini} strobo={jocuri.strobo} blitz={jocuri.blitz} pune={(lumini) => puneJocurile({ ...jocuri, lumini })}
        puneStrobo={(strobo) => puneJocurile({ ...jocuri, strobo })} puneBlitz={(blitz) => puneJocurile({ ...jocuri, blitz })} />
    {/if}
    <div class="jos">
          <span class="tempo">Pe BPM, {STRATURI[strat].pas}</span>
          <div class="batai" role="group" aria-label="La câte bătăi">
            {#each batai(strat) as n (n)}
              <button aria-pressed={peBatai(strat) === n} disabled={!pornit[strat] || !merge(strat, n)}
                onclick={() => puneViteze({ [strat]: tempo / n })}>{n === 0.5 ? '½' : n}</button>
            {/each}
          </div>
          <span>bătăi</span>
        <span class="spatiu"></span>
        {#if strat === 'miscare'}
          <button class="buton" disabled={!pornit[strat]} onclick={initiale}>Valori inițiale</button>
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .panou { display: grid; grid-template-columns: 112px minmax(0, 1fr); gap: 12px; padding: 8px 12px 8px 8px; border-radius: 12px; background: var(--panou); }
  .straturi { display: flex; flex-direction: column; gap: 4px; padding: 4px; border-radius: 10px; background: var(--fund); }
  .straturi > button { flex: 1; min-height: 30px; }
  .bpm { display: flex; flex-direction: column; gap: 4px; margin-top: 4px; padding-top: 6px; border-top: 1px solid var(--linie); }
  .bpm .eticheta { display: block; font-size: 11px; font-weight: 700; letter-spacing: 0.06em; color: var(--text-2); text-align: center; cursor: help; }
  .numar { display: flex; align-items: center; border-radius: 7px; background: var(--panou-2); }
  .numar button { flex: none; width: 26px; height: 30px; font-size: 16px; color: var(--text-2); touch-action: none; }
  .numar button:hover:not(:disabled) { color: var(--text); }
  .numar button:disabled { opacity: 0.35; }
  .numar input { width: 100%; min-width: 0; height: 30px; border: 0; background: none; color: var(--text); font: inherit; font-weight: 700; text-align: center; font-variant-numeric: tabular-nums; appearance: textfield; -moz-appearance: textfield; }
  .numar input::-webkit-inner-spin-button, .numar input::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
  .bpm .tap { min-width: 0; justify-content: center; padding: 7px 4px; background: var(--panou-2); color: var(--text); }
  .bpm .tap:active { background: var(--accent); color: var(--pe-accent); }
  .straturi .numar button { justify-content: center; padding: 0; }
  .tap.mai { background: color-mix(in srgb, var(--accent) 35%, var(--panou-2)); }
  .straturi button { display: flex; align-items: center; justify-content: space-between; gap: 6px; min-width: 0; padding: 0 10px; border-radius: 7px; font-weight: 600; color: var(--text-2); }
  /* Numele lung al proiectului încape pe două rânduri. */
  .straturi span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; line-height: 1.15; text-align: left; }
  .straturi button:hover { color: var(--text); }
  .straturi button[aria-selected='true'] { background: var(--panou-2); color: var(--text); }
  .straturi .merge::after { content: ''; flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .continut { display: flex; flex-direction: column; gap: 8px; min-height: 249px; min-width: 0; }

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
</style>
