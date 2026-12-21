<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import Aparate from './Aparate.svelte'
  import Directie from './Directie.svelte'
  import Eveniment from './Eveniment.svelte'
  import Fascicul from './Fascicul.svelte'
  import Panou from './Panou.svelte'
  import Tinut from './Tinut.svelte'
  import Reglaj from './Reglaj.svelte'
  import {
    alegeCutia, alegeMoment, aplica, ascultaCutia, citeste, inaltimi, joaca, misca, porneste, puneEveniment, redenumesteMoment, reseteazaPozitiile, salveazaMoment, citesteStarea, stinge,
    textCutie, tine,
    type Aparat, type Eveniment as DateEveniment, type Jocuri, type Miscare, type Profil, type Stare, type StareCutie,
  } from './motor'
  import { Scena } from './scena'

  let profil = $state.raw<Profil>()
  let stare = $state.raw<Stare>()
  let cutie = $state.raw<StareCutie>({ fel: '', port: null, tip: null, detalii: '', porturi: [] })
  let pagina = $state<'lumini' | 'eveniment' | 'aparate'>('lumini')
  let alese = $state<number[]>([])
  let eroare = $state('')
  let tema = $state(localStorage.getItem('tema') ?? 'intunecata')
  let simulator = $state(localStorage.getItem('simulator') !== 'oprit')
  let gazda = $state<HTMLElement>()
  let scena = $state.raw<Scena>()
  let ultimulCadru: Uint8Array | undefined
  /** Culoarea pe care o are acum fiecare beam, din semnalul real; gol = stins. */
  let buline = $state<string[]>([])

  const active = $derived(stare?.eveniment.active ?? 0)
  const primul = $derived(stare?.aparate[alese[0] ?? 0])
  const toate = $derived(!!stare && alese.length === active)
  const limite = $derived.by(() => {
    if (!profil || !stare) return
    const toateInaltimile = alese.map((i) => inaltimi(profil!, stare!.eveniment.montaje[i].pe_case))
    return { jos: Math.min(...toateInaltimile.map((x) => x[0])), sus: Math.max(...toateInaltimile.map((x) => x[1])) }
  })

  $effect(() => {
    document.documentElement.dataset.tema = tema
    localStorage.setItem('tema', tema)
  })
  $effect(() => localStorage.setItem('simulator', simulator ? 'pornit' : 'oprit'))
  $effect(() => {
    if (!gazda || !profil) return
    try {
      const s = new Scena(gazda, dinSimulator)
      s.culori = profil.culori.map((c) => c.hex)
      scena = s
    } catch {
      simulator = false
      eroare = 'Simulatorul nu merge pe acest laptop. Luminile funcționează normal.'
    }
    return () => { scena?.opreste(); scena = undefined }
  })

  $effect(() => {
    if (!scena || !stare) return
    scena.aranjeaza(stare.eveniment.montaje.slice(0, active))
    scena.marcheaza([...alese])
    deseneaza()
  })

  function deseneaza() {
    if (!ultimulCadru || !profil || !stare) return
    const lumini = stare.aparate.slice(0, active).map((a, i) => citeste(ultimulCadru!, profil!, a.adresa, stare!.eveniment.montaje[i]))
    lumini.forEach((l, i) => {
      const acum = l.intensitate > 0 ? l.hex : ''
      if (untrack(() => buline[i]) !== acum) buline[i] = acum
    })
    scena?.deseneaza(lumini)
  }

  onMount(async () => {
    try {
      await ascultaCutia((c) => (cutie = c))
      const salvat = localStorage.getItem('cutie')
      if (salvat) await alegeCutia(JSON.parse(salvat))
      const p = await porneste((c) => { ultimulCadru = c; deseneaza() })
      alese = [...Array(p.stare.eveniment.active).keys()]
      stare = p.stare
      cutie = p.cutie
      profil = p.profil
    } catch (e) { eroare = `Motorul de lumini nu răspunde: ${e}` }
  })

  let cereri = 0
  async function cere(c: Promise<Stare>) {
    // Un răspuns mai vechi nu are voie să anuleze o comandă dată între timp.
    const aMea = ++cereri
    try { const s = await c; if (aMea === cereri) stare = s; eroare = '' } catch (e) { eroare = `Comanda nu a ajuns la motor: ${e}` }
  }
  function schimbaEvenimentul(e: DateEveniment) {
    // Când se schimbă numărul, alegerea rămâne valabilă: toate, dacă erau toate.
    if (e.active !== active) alese = toate ? [...Array(e.active).keys()] : alese.filter((i) => i < e.active)
    if (!alese.length) alese = [0]
    cere(puneEveniment(e))
  }
  const schimba = (s: Partial<Aparat>) => cere(aplica([...alese], s))
  // Se văd pe loc, ca două comenzi rapide să pornească una de la alta.
  function puneJocurile(jocuri: Jocuri) { stare = { ...stare!, jocuri }; cere(joaca(jocuri)) }
  function puneMiscarea(miscare: Miscare) {
    if (miscare.reglaje[miscare.fel]) stare = { ...stare!, miscare }
    cere(misca(miscare))
  }
  // ---------- Momente ----------
  async function salveazaInMoment(unde: number | null) {
    const inainte = stare!.momente.length
    try {
      stare = await salveazaMoment(unde, alese[0] ?? 0)
      return unde ?? (stare.momente.length > inainte ? stare.momente.length - 1 : null)
    } catch (e) { eroare = `Momentul nu a putut fi salvat: ${e}`; return null }
  }
  function tastaMoment(e: KeyboardEvent) {
    // Tastele 1–9, de sus sau din dreapta tastaturii; merg și cu Shift ținut (strobo alb).
    const t = /^(?:Digit|Numpad)([1-9])$/.exec(e.code)
    if (!t || e.repeat || e.ctrlKey || e.altKey || e.metaKey || !stare) return
    if (e.target instanceof HTMLInputElement && e.target.type !== 'range' && e.target.type !== 'checkbox') return
    const i = Number(t[1]) - 1
    if (i < stare.momente.length) cere(alegeMoment(i))
  }
  // Lăsat singur, motorul schimbă singur mișcarea: fereastra o află din când în când.
  onMount(() => {
    const ceas = setInterval(() => { if (stare && !document.hidden) cere(citesteStarea()) }, 5000)
    return () => clearInterval(ceas)
  })

  function schimbaCuloarea(culoare: number) {
    // O culoare aleasă direct oprește jocul de culori, altfel nu s-ar vedea.
    const j = stare!.jocuri
    if (j.culori.pornit) puneJocurile({ ...j, culori: { ...j.culori, pornit: false } })
    schimba({ culoare })
  }

  // ---------- Strobo, strobo alb și blitz: doar cât sunt ținute ----------
  let strobo = $state(false)
  let alb = $state(false)
  let blitz = $state(false)
  $effect(() => {
    tine(strobo, alb, blitz)
    if (!strobo && !alb && !blitz) return
    // Motorul le oprește singur dacă fereastra nu mai confirmă.
    const ceas = setInterval(() => tine(strobo, alb, blitz), 500)
    return () => clearInterval(ceas)
  })
  const daDrumul = () => { strobo = alb = blitz = false }

  /** Clic pe un beam sau pe lumina lui în simulator: doar acela. */
  const dinSimulator = (i: number) => { alese = [i] }
  function alege(i: number) {
    // Rămâne mereu cel puțin un beam ales.
    if (toate) alese = [i]
    else if (!alese.includes(i)) alese = [...alese, i].sort()
    else if (alese.length > 1) alese = alese.filter((x) => x !== i)
  }
</script>

<svelte:window onblur={daDrumul} onkeydown={tastaMoment} />

{#if stare && profil && primul && limite}
  <header>
    <h1>BeamDeck</h1>
    <p class="cutie" class:rau={cutie.fel !== 'conectata' && cutie.fel !== 'lipsa' && cutie.fel !== ''} role="status">
      {textCutie(cutie)}{cutie.fel === 'lipsa' ? ': luminile merg doar în simulator' : ''}
    </p>
    <button class="stinge" aria-pressed={stare.stins} title={stare.stins ? 'Beam-urile se întorc unde erau și se aprind' : 'Stinge tot, pune mișcările pe pauză și lasă beam-urile drepte'} onclick={() => cere(stinge(!stare!.stins))}>
      {stare.stins ? 'Aprinde la loc' : 'Blackout'}
    </button>
    <nav>
      {#each [['lumini', 'Lumini'], ['eveniment', 'Evenimentul de azi'], ['aparate', 'Cutie și test']] as const as [p, nume] (p)}
        <button class="simplu" aria-current={pagina === p ? 'page' : undefined} onclick={() => (pagina = p)}>{nume}</button>
      {/each}
    </nav>
    {#if pagina !== 'aparate'}
      <button class="simplu" onclick={() => (simulator = !simulator)}>{simulator ? 'Ascunde simulatorul' : 'Arată simulatorul'}</button>
    {/if}
    <button class="simplu" onclick={() => (tema = tema === 'intunecata' ? 'deschisa' : 'intunecata')}>
      {tema === 'intunecata' ? 'Temă deschisă' : 'Temă întunecată'}
    </button>
  </header>

  {#if pagina === 'aparate'}<Aparate {profil} aparate={stare.aparate.slice(0, active)} {cutie} />{:else}
  <main class:fara={!simulator}>
    <section class="stanga">
      {#if simulator}<div class="simulator" bind:this={gazda}></div>{/if}
      <div class="beamuri" role="group" aria-label="Ce beam-uri comanzi">
        {#each stare.aparate.slice(0, active) as a, i (a.adresa)}
          <button class="beam" aria-pressed={alese.includes(i)} onclick={() => alege(i)}>
            <b style:--c={buline[i]} class:stins={!buline[i]}></b>
            <span>Beam {i + 1}<small>{pagina === 'eveniment' ? (stare.eveniment.montaje[i].pe_case ? 'pe case' : 'pe schelă') : `adresa ${a.adresa}`}</small></span>
          </button>
        {/each}
        <button class="beam toate" aria-pressed={toate} onclick={() => (alese = [...Array(active).keys()])}>Toate</button>
        <Tinut nume="Strobo" tasta=" " eticheta="Space" apasat={strobo} pune={(da) => (strobo = da)} />
        <Tinut nume="Strobo alb" tasta="Shift" eticheta="Shift" apasat={alb} pune={(da) => (alb = da)} />
        <Tinut nume="Blitz" tasta="Control" eticheta="Ctrl" apasat={blitz} pune={(da) => (blitz = da)} />
      </div>
      {#if pagina === 'lumini'}
        <Panou {profil} miscare={stare.miscare} jocuri={stare.jocuri} clasice={stare.importate} momente={stare.momente} moment={stare.moment}
          {puneMiscarea} {puneJocurile} alegeMoment={(i) => cere(alegeMoment(i))} salveazaMoment={salveazaInMoment}
          redenumesteMoment={(i, nume) => cere(redenumesteMoment(i, nume))} />
      {/if}
    </section>

    <aside>
      {#if pagina === 'eveniment'}
        <Eveniment {profil} eveniment={stare.eveniment} {alese} pune={schimbaEvenimentul} />
      {:else}
      <section>
        <h2>Culoare <span>{stare.jocuri.culori.pornit ? 'merge jocul de culori' : profil.culori[primul.culoare].nume}</span></h2>
        <div class="culori">
          {#each profil.culori as c, i (c.nume)}
            <button title={c.nume} aria-label={c.nume} aria-pressed={!stare.jocuri.culori.pornit && primul.culoare === i} style:--c={c.hex}
              onclick={() => schimbaCuloarea(i)}></button>
          {/each}
        </div>
        <Reglaj nume="Intensitate" valoare={Math.round(primul.intensitate * 100)} arata={(v) => `${v}%`}
          schimba={(v) => schimba({ intensitate: v / 100 })} />
      </section>

      <section>
        <h2>Direcție
          <button class="mic" title="Oprește mișcarea și duce toate beam-urile drept în față, jos pe ring"
            onclick={() => cere(reseteazaPozitiile())}>Resetează pozițiile</button>
        </h2>
        <Directie lateral={primul.lateral} inaltime={primul.inaltime} {...limite} zona={stare.eveniment.montaje[alese[0]].zona}
          schimba={(lateral, inaltime) => schimba({ lateral, inaltime })} />
      </section>

      <Fascicul {profil} aparat={primul} {schimba} />
      {/if}
    </aside>
  </main>
  {/if}
{/if}
{#if eroare}<p class="eroare" role="alert">{eroare}</p>{/if}

<style>
  header { display: flex; align-items: center; gap: 8px; padding: 10px 16px; }
  h1 { font-size: 19px; font-weight: 750; letter-spacing: -0.01em; }
  .cutie { margin: 0 auto 0 12px; color: var(--text-2); }
  .rau { color: var(--rau); }
  .simplu { padding: 7px 12px; border-radius: 8px; color: var(--text-2); }
  .simplu[aria-current] { background: var(--panou); color: var(--text); font-weight: 600; }
  nav { display: flex; gap: 4px; }
  .simplu:hover { background: var(--panou); color: var(--text); }

  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 12px; padding: 0 12px 12px; }
  .stanga { display: flex; flex-direction: column; gap: 12px; min-height: 0; }
  .simulator { flex: 1; min-height: 0; overflow: hidden; border-radius: 12px; background: #07080a; }
  .simulator :global(canvas) { display: block; }

  .beamuri { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 8px; }
  /* Fără simulator, reglajele primesc tot ecranul. */
  main.fara { grid-template-columns: 1fr; grid-template-rows: auto 1fr; }
  .fara aside { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 0 32px; align-content: start; }
  .beam { display: flex; align-items: center; justify-content: center; gap: 12px; min-height: 64px; padding: 8px; border-radius: 12px; background: var(--panou); font-weight: 600; font-size: 16px; text-align: left; }
  .beam small { display: block; font-size: 12px; font-weight: 400; color: var(--text-2); }
  .beam b { width: 22px; height: 22px; border-radius: 50%; background: var(--c); box-shadow: inset 0 0 0 1px #0003; }
  .beam b.stins { background: none; box-shadow: inset 0 0 0 2px var(--linie); }
  .beam:hover { background: var(--panou-2); }
  .beam[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--accent); }

  aside { overflow-y: auto; border-radius: 12px; background: var(--panou); padding: 12px 16px; scrollbar-width: thin; scrollbar-color: var(--linie) transparent; }

  .stinge { min-width: 170px; padding: 10px 16px; border-radius: 8px; background: var(--panou-2); font-weight: 650; font-size: 16px; }
  .stinge:not([aria-pressed='true']):hover { background: var(--linie); }
  .stinge[aria-pressed='true'] { background: var(--alarma); color: #fff; }

  .mic { padding: 3px 10px; border-radius: 7px; background: var(--panou-2); color: var(--text); font-size: 13px; font-weight: 600; }
  .mic:hover { background: var(--linie); }

  .culori { display: grid; grid-template-columns: repeat(8, 1fr); gap: 8px; margin-bottom: 10px; }
  .culori button { height: 32px; border-radius: 8px; background: var(--c); box-shadow: inset 0 0 0 1px #0003; }
  .culori button[aria-pressed='true'] { outline: 2px solid var(--accent); outline-offset: 2px; }


  .eroare { position: fixed; left: 24px; bottom: 100px; padding: 10px 14px; border-radius: 8px; background: var(--alarma); color: #fff; }
</style>
