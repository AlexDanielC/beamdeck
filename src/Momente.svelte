<script lang="ts" module>
  import type { JocCulori, Moment } from './motor'

  /** Ce se poate face cu momentele; schimbările de listă merg doar în Editare. */
  export interface ActiuniMomente {
    alege: (i: number) => void
    /** Unde: un moment existent sau `null` pentru unul nou. Întoarce locul momentului salvat. */
    salveaza: (unde: number | null) => Promise<number | null>
    redenumeste: (i: number, nume: string) => void
    sterge: (i: number) => Promise<Moment | null>
    insereaza: (i: number, m: Moment) => void
    muta: (din: number, la: number) => void
    puneVariante: (i: number, variante: string[]) => void
    puneCulori: (i: number, culori: JocCulori, culoare: number) => void
  }
</script>

<script lang="ts">
  // Momentele: un clic (sau tasta 1–9) schimbă mișcarea și culorile.
  // În Editare se salvează, se șterg, se mută și își aleg variantele. Numele se scrie doar la un moment nou.
  import { onDestroy, tick } from 'svelte'
  import JocuriCulori from './JocuriCulori.svelte'
  import { MISCARI, numeMiscare } from './miscari'
  import { IMPORT, type DespreImport, type Profil } from './motor'

  let { profil, momente, activ, clasice, actiuni, editare = $bindable() }: {
    profil: Profil; momente: Moment[]; activ: number | null; clasice: DespreImport[]
    actiuni: ActiuniMomente
    editare: boolean
  } = $props()

  const MAX = 15
  let salvez = $state(false)
  /** Momentul al cărui nume se scrie acum. */
  let numesc = $state<number | null>(null)
  let camp = $state<HTMLInputElement>()
  /** Ce se scrie, separat de stare: nu se pierde când starea vine din nou de la motor. */
  let text = $state('')
  /** Momentul ale cărui variante se aleg acum. */
  let variez = $state<number | null>(null)
  /** Momentul ale cărui culori se aleg acum. */
  let colorez = $state<number | null>(null)
  /** Ultimul moment șters, cât încă se poate pune la loc. */
  let sters = $state.raw<{ m: Moment; i: number } | null>(null)
  let ceasSters: ReturnType<typeof setTimeout> | undefined

  const toateMiscarile = $derived([...MISCARI.map((m) => m.fel as string), ...clasice.map((c) => IMPORT + c.nume)])

  /** Culorile unui moment, ca bucăți de culoare: jocul de culori sau culoarea simplă. */
  function culori(m: Moment): string[] {
    const c = profil.culori
    if (!m.culori.pornit) return [c[m.culoare]?.hex ?? '#fff']
    if (m.culori.fel === 'roata') return ['#ff1a1a', '#ffe21a', '#12c93a', '#1ae8ff', '#2f7bff', '#ff1ad9']
    if (m.culori.pe_jumatati) return m.culori.jumatati.flatMap((k) => [c[k]?.hex, c[k + 1]?.hex].filter((x): x is string => !!x))
    return m.culori.culori.map((k) => c[k]?.hex ?? '#fff')
  }
  const fundal = (h: string[]) => `linear-gradient(90deg, ${h.map((x, i) => `${x} ${(i / h.length) * 100}% ${((i + 1) / h.length) * 100}%`).join(', ')})`

  // Ieșind din Editare, tot ce era pe jumătate se închide.
  $effect(() => { if (!editare) { salvez = false; variez = null; colorez = null } })

  async function apasa(i: number | null) {
    if (dupaTragere) { dupaTragere = false; return }
    if (!salvez) { if (i !== null) actiuni.alege(i); return }
    const unde = await actiuni.salveaza(i)
    salvez = false
    // Doar momentul nou primește un nume; cel existent și-l păstrează.
    if (i === null && unde !== null) await numeste(unde)
  }
  async function numeste(i: number) {
    salvez = false
    numesc = i
    text = momente[i]?.nume ?? ''
    await tick()
    camp?.focus()
    camp?.select()
  }
  function gata(e: FocusEvent | KeyboardEvent) {
    if (numesc === null) return
    const i = numesc
    numesc = null
    if (e instanceof KeyboardEvent && e.key === 'Escape') return
    const nume = text.trim()
    if (nume && nume !== momente[i]?.nume) actiuni.redenumeste(i, nume)
  }

  async function sterge(i: number) {
    const m = await actiuni.sterge(i)
    if (!m) return
    clearTimeout(ceasSters)
    sters = { m, i }
    ceasSters = setTimeout(() => (sters = null), 8000)
  }
  function anuleaza() {
    if (!sters) return
    actiuni.insereaza(sters.i, sters.m)
    clearTimeout(ceasSters)
    sters = null
  }
  onDestroy(() => clearTimeout(ceasSters))

  function comutaVarianta(fel: string) {
    if (variez === null) return
    const m = momente[variez]
    // Scoasă, mișcarea momentului e înlocuită de următoarea aleasă; ultima rămâne.
    const alese = m.variante.includes(fel) ? m.variante.filter((v) => v !== fel) : [...m.variante, fel]
    if (alese.length) actiuni.puneVariante(variez, alese)
  }

  // ---------- Mutat prin tragere, cu mouse-ul sau cu degetul ----------
  let start: { x: number; y: number; i: number } | null = null
  let tras = $state<number | null>(null)
  let peste = $state<number | null>(null)
  let dupaTragere = false
  const poateTrage = $derived(editare && !salvez && numesc === null)

  function apuca(e: PointerEvent, i: number) {
    if (!poateTrage || e.button !== 0) return
    start = { x: e.clientX, y: e.clientY, i }
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  }
  function trage(e: PointerEvent) {
    if (!start) return
    if (tras === null && Math.hypot(e.clientX - start.x, e.clientY - start.y) < 8) return
    tras = start.i
    const loc = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>('[data-loc]')
    peste = loc ? Number(loc.dataset.loc) : null
  }
  function lasa() {
    if (tras !== null) {
      dupaTragere = true
      if (peste !== null && peste !== tras) actiuni.muta(tras, peste)
      // Dacă nu urmează niciun clic (lăsat în afara lui), nu se înghite următorul.
      setTimeout(() => (dupaTragere = false), 0)
    }
    start = null
    tras = peste = null
  }
</script>

{#if colorez !== null && momente[colorez]}
  {@const m = momente[colorez]}
  {@const i = colorez}
  <div class="variante">
    <p class="titlu"><b>Culorile pentru „{m.nume}”</b><span>se schimbă doar culorile; dacă momentul merge acum, le vezi pe loc</span></p>
    <JocuriCulori {profil} joc={m.culori} pune={(j) => actiuni.puneCulori(i, j, m.culoare)}
      culoare={m.culoare} puneCuloare={(c) => actiuni.puneCulori(i, m.culori, c)} />
  </div>
{:else if variez !== null && momente[variez]}
  {@const m = momente[variez]}
  <div class="variante">
    <p class="titlu"><b>Mișcările pentru „{m.nume}”</b><span>cea cu chenar e mișcarea momentului; celelalte vin pe rând, rar, când nu atinge nimeni laptopul. Scoți una cu încă un clic.</span></p>
    <div class="lista">
      {#each toateMiscarile as fel (fel)}
        {@const principala = fel === m.miscare}
        <button class:principala aria-pressed={principala || m.variante.includes(fel)}
          title={principala ? 'Mișcarea momentului. Dacă o scoți, o ia următoarea aleasă.' : undefined} onclick={() => comutaVarianta(fel)}>{numeMiscare(fel)}</button>
      {/each}
    </div>
  </div>
{:else}
  <div class="momente" class:salvez class:editare class:trag={tras !== null} data-ghid="momente">
    {#each momente as m, i (i)}
      <div class="loc" data-loc={i} class:tras={tras === i} class:tinta={tras !== null && peste === i && peste !== tras}>
        {#if numesc === i}
          <input bind:this={camp} class="nume-nou" bind:value={text} maxlength="30" aria-label="Numele momentului"
            onblur={gata} onkeydown={(e) => { if (e.key === 'Enter' || e.key === 'Escape') gata(e) }} />
        {:else}
          <button class="moment" aria-pressed={!salvez && activ === i} onclick={() => apasa(i)}
            onpointerdown={(e) => apuca(e, i)} onpointermove={trage} onpointerup={lasa} onpointercancel={lasa}>
            {#if i < 9}<kbd>{i + 1}</kbd>{/if}
            <b>{m.nume}</b>
            {#if salvez}<small>Salvează aici</small>{/if}
            <span class="culori" style:background={fundal(culori(m))}></span>
          </button>
          {#if editare && !salvez}
            <div class="unelte">
              <button title="Culorile momentului" aria-label="Culorile lui {m.nume}" onclick={() => (colorez = i)}>
                <svg viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 0 18c1.1 0 1.6-.9 1.2-1.7c-.5-1 .2-2.3 1.5-2.3H17a4 4 0 0 0 4-4c0-5.5-4-10-9-10zM7.5 11.5h.01M9.5 7.5h.01M14.5 7.5h.01M17 11.5h.01" /></svg>
              </button>
              <button title="Mișcările momentului și variantele lui" aria-label="Variantele lui {m.nume}" disabled={!m.miscare}
                onclick={() => (variez = i)}>
                <svg viewBox="0 0 24 24"><path d="M4 8h13l-3-3M20 16H7l3 3" /></svg>
              </button>
              <button class="sterge" title="Șterge momentul" aria-label="Șterge {m.nume}" onclick={() => sterge(i)}>
                <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18" /></svg>
              </button>
            </div>
          {/if}
        {/if}
      </div>
    {/each}
    {#if salvez && momente.length < MAX}
      <div class="loc"><button class="moment nou" onclick={() => apasa(null)}><b>+ Moment nou</b><small>din ce e acum pe lumini</small></button></div>
    {/if}
  </div>
{/if}

<div class="jos">
  {#if !editare}
    <span class="text">Tastele 1–9 pornesc momentele. Lăsat singur 10 minute, variază încet mișcarea, în același moment.</span>
    <button class="buton dreapta" data-ghid="editare" onclick={() => (editare = true)}>Editează momentele</button>
  {:else if colorez !== null}
    <button class="buton apasat" onclick={() => (colorez = null)}>Gata</button>
    <span class="text">Mișcarea, prisma, gobo-ul și restul nu se ating.</span>
  {:else if variez !== null}
    <button class="buton apasat" onclick={() => (variez = null)}>Gata</button>
    <span class="text">Lăsat singur 10 minute, momentul trece pe rând prin mișcările alese, câte 4 minute fiecare.</span>
  {:else if salvez}
    <button class="buton apasat" onclick={() => (salvez = false)}>Renunță</button>
    <span class="text">Alege momentul în care pui mișcarea și culorile de acum. Restul (prisma, gobo, intensitatea...) nu intră.</span>
  {:else}
    <button class="buton" onclick={() => { numesc = null; salvez = true }}>Salvează în moment</button>
    {#if sters}
      <span class="text" role="status">„{sters.m.nume}” a fost șters.</span>
      <button class="buton" onclick={anuleaza}>Anulează</button>
    {:else}
      <span class="text">Trage un moment ca să-l muți în alt loc.</span>
    {/if}
    <span class="spatiu"></span>
    <button class="buton apasat" data-ghid="editare" onclick={() => (editare = false)}>Gata cu editarea</button>
  {/if}
</div>

<style>
  .momente { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 6px; }
  .loc { position: relative; min-width: 0; border-radius: 10px; }
  .moment {
    position: relative; display: flex; flex-direction: column; gap: 2px; width: 100%; height: 100%; min-height: 62px;
    padding: 7px 10px 9px; border-radius: 10px; background: var(--panou-2); text-align: left;
  }
  .moment:hover { background: var(--linie); }
  .moment[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--accent); }
  /* Numele lungi trec pe al doilea rând, nu se taie. */
  .moment b {
    display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden;
    padding-right: 24px; font-size: 15px; line-height: 1.15; overflow-wrap: anywhere;
  }
  .moment small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text-2); }
  kbd { position: absolute; top: 7px; right: 8px; padding: 0 6px; border: 1px solid currentColor; border-radius: 5px; font: inherit; font-size: 11px; opacity: 0.6; }
  .culori { flex: none; height: 5px; margin-top: auto; border-radius: 3px; }
  .salvez .moment { box-shadow: inset 0 0 0 1px var(--accent); }
  .salvez .moment small { color: var(--accent); font-weight: 600; }
  .nou { border: 1px dashed var(--accent); background: none; }

  /* În Editare, uneltele stau pe rândul benzii de culori; momentul se apucă și se trage. */
  .editare .moment { cursor: grab; touch-action: none; }
  .editare .moment { padding-bottom: 13px; }
  .editare .moment .culori { margin-right: 76px; }
  .trag .moment { cursor: grabbing; }
  .tras { opacity: 0.4; }
  .tinta { box-shadow: 0 0 0 2px var(--accent); }
  .unelte { position: absolute; right: 5px; bottom: 4px; display: flex; gap: 2px; }
  .unelte button { padding: 3px; border-radius: 6px; color: var(--text-2); }
  .unelte button:enabled:hover { background: var(--panou); color: var(--text); }
  .unelte button:disabled { opacity: 0.3; cursor: default; }
  .unelte .sterge:hover { color: var(--rau); }
  .unelte svg { display: block; width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .nume-nou { width: 100%; min-height: 62px; padding: 0 10px; border: 2px solid var(--accent); border-radius: 10px; background: var(--fund); color: var(--text); font: inherit; font-size: 15px; font-weight: 700; }

  .variante { display: flex; flex-direction: column; gap: 8px; }
  .titlu { display: flex; align-items: baseline; gap: 10px; flex-wrap: wrap; }
  .titlu b { font-size: 15px; }
  .titlu span { color: var(--text-2); }
  .lista { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 4px; }
  .lista button { overflow: hidden; padding: 5px 8px; border-radius: 7px; background: var(--panou-2); text-overflow: ellipsis; white-space: nowrap; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .lista button:enabled:hover { background: var(--linie); color: var(--text); }
  .lista button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  .lista .principala { box-shadow: inset 0 0 0 2px var(--text); }

  .jos { display: flex; align-items: center; gap: 12px; min-height: 34px; margin-top: auto; color: var(--text-2); }
  .text { min-width: 0; }
  .spatiu { flex: 1; }
  .dreapta { margin-left: auto; }
  .buton { flex: none; padding: 6px 14px; border-radius: 8px; background: var(--panou-2); color: var(--text); font-weight: 600; }
  .buton:hover { background: var(--linie); }
  .buton.apasat { background: var(--accent); color: var(--pe-accent); }
</style>
