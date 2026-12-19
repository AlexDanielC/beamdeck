<script lang="ts">
  import { onMount } from 'svelte'
  import Aparate from './Aparate.svelte'
  import Directie from './Directie.svelte'
  import Eveniment from './Eveniment.svelte'
  import Reglaj from './Reglaj.svelte'
  import {
    alegeCutia, aplica, ascultaCutia, citeste, inaltimi, misca, porneste, puneEveniment, stinge, textCutie,
    type Aparat, type Eveniment as DateEveniment, type Miscare, type Profil, type Stare, type StareCutie,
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
      scena = new Scena(gazda, dinSimulator)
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
    if (!scena || !ultimulCadru || !profil || !stare) return
    scena.deseneaza(stare.aparate.slice(0, active).map((a, i) => citeste(ultimulCadru!, profil!, a.adresa, stare!.eveniment.montaje[i])))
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

  async function cere(c: Promise<Stare>) {
    try { stare = await c; eroare = '' } catch (e) { eroare = `Comanda nu a ajuns la motor: ${e}` }
  }
  function schimbaEvenimentul(e: DateEveniment) {
    // Când se schimbă numărul, alegerea rămâne valabilă: toate, dacă erau toate.
    if (e.active !== active) alese = toate ? [...Array(e.active).keys()] : alese.filter((i) => i < e.active)
    if (!alese.length) alese = [0]
    cere(puneEveniment(e))
  }
  const schimba = (s: Partial<Aparat>) => cere(aplica([...alese], s))
  const schimbaMiscarea = (m: Partial<Miscare>) => cere(misca({ ...stare!.miscare, ...m }))
  /** Clic pe un beam sau pe lumina lui: doar acela. Cu Ctrl sau Shift: se adaugă la cele alese. */
  function dinSimulator(i: number, adauga: boolean) {
    if (adauga) alege(i)
    else alese = [i]
  }
  function alege(i: number) {
    // Rămâne mereu cel puțin un beam ales.
    if (toate) alese = [i]
    else if (!alese.includes(i)) alese = [...alese, i].sort()
    else if (alese.length > 1) alese = alese.filter((x) => x !== i)
  }
</script>

{#if stare && profil && primul && limite}
  <header>
    <h1>BeamDeck</h1>
    <p class="cutie" class:rau={cutie.fel !== 'conectata' && cutie.fel !== 'lipsa' && cutie.fel !== ''} role="status">
      {textCutie(cutie)}{cutie.fel === 'lipsa' ? ': luminile merg doar în simulator' : ''}
    </p>
    <button class="stinge" aria-pressed={stare.stins} onclick={() => cere(stinge(!stare!.stins))}>
      {stare.stins ? 'Aprinde la loc' : 'Stinge tot'}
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
            <b style:--c={profil.culori[a.culoare].hex} class:stins={stare.stins || a.intensitate === 0}></b>
            <span>Beam {i + 1}<small>{pagina === 'eveniment' ? (stare.eveniment.montaje[i].pe_case ? 'pe case' : 'pe schelă') : `adresa ${a.adresa}`}</small></span>
          </button>
        {/each}
        <button class="beam toate" aria-pressed={toate} onclick={() => (alese = [...Array(active).keys()])}>Toate</button>
      </div>
    </section>

    <aside>
      {#if pagina === 'eveniment'}
        <Eveniment {profil} eveniment={stare.eveniment} {alese} pune={schimbaEvenimentul} />
      {:else}
      <section>
        <h2>Culoare <span>{profil.culori[primul.culoare].nume}</span></h2>
        <div class="culori">
          {#each profil.culori as c, i (c.nume)}
            <button title={c.nume} aria-label={c.nume} aria-pressed={primul.culoare === i} style:--c={c.hex}
              onclick={() => schimba({ culoare: i })}></button>
          {/each}
        </div>
        <Reglaj nume="Intensitate" valoare={Math.round(primul.intensitate * 100)} arata={(v) => `${v}%`}
          schimba={(v) => schimba({ intensitate: v / 100 })} />
      </section>

      <section>
        <h2>Direcție</h2>
        <Directie lateral={primul.lateral} inaltime={primul.inaltime} {...limite} zona={stare.eveniment.montaje[alese[0]].zona}
          schimba={(lateral, inaltime) => schimba({ lateral, inaltime })} />
      </section>

      <section>
        <h2>Mișcare în cerc
          <button class="comutator" role="switch" aria-checked={stare.miscare.pornita} aria-label="Mișcare în cerc"
            onclick={() => schimbaMiscarea({ pornita: !stare!.miscare.pornita })}></button>
        </h2>
        <p class="ajutor">Toate beam-urile, în jurul direcției alese.</p>
        <Reglaj nume="Viteză" valoare={stare.miscare.viteza} min={0.5} max={60} pas={0.5}
          arata={(v) => `${v.toLocaleString('ro')} ture/min`} schimba={(viteza) => schimbaMiscarea({ viteza })} />
        <Reglaj nume="Mărime" valoare={stare.miscare.marime} min={1} max={60} arata={(v) => `${v}°`}
          schimba={(marime) => schimbaMiscarea({ marime })} />
        <Reglaj nume="Diferență între beam-uri" valoare={Math.round(stare.miscare.decalaj * 100)}
          arata={(v) => (v === 0 || v === 100 ? 'deloc' : `${v}%`)} schimba={(v) => schimbaMiscarea({ decalaj: v / 100 })} />
      </section>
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

  .culori { display: grid; grid-template-columns: repeat(8, 1fr); gap: 8px; margin-bottom: 10px; }
  .culori button { height: 32px; border-radius: 8px; background: var(--c); box-shadow: inset 0 0 0 1px #0003; }
  .culori button[aria-pressed='true'] { outline: 2px solid var(--accent); outline-offset: 2px; }


  .eroare { position: fixed; left: 24px; bottom: 100px; padding: 10px 14px; border-radius: 8px; background: var(--alarma); color: #fff; }
</style>
