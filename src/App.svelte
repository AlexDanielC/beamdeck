<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import Aparate from './Aparate.svelte'
  import Directie from './Directie.svelte'
  import Reglaj from './Reglaj.svelte'
  import {
    alegeCutia, aplica, ascultaCutia, citeste, misca, porneste, stinge, textCutie,
    type Aparat, type Miscare, type Profil, type Stare, type StareCutie,
  } from './motor'
  import { Scena } from './scena'

  let profil = $state.raw<Profil>()
  let stare = $state.raw<Stare>()
  let cutie = $state.raw<StareCutie>({ fel: '', port: null, tip: null, detalii: '', porturi: [] })
  let pagina = $state<'lumini' | 'aparate'>('lumini')
  let alese = $state<number[]>([])
  let eroare = $state('')
  let tema = $state(localStorage.getItem('tema') ?? 'intunecata')
  let simulator = $state(localStorage.getItem('simulator') !== 'oprit')
  let gazda = $state<HTMLElement>()
  let scena: Scena | undefined
  let ultimulCadru: Uint8Array | undefined

  const primul = $derived(stare?.aparate[alese[0] ?? 0])
  const toate = $derived(!!stare && alese.length === stare.aparate.length)
  // Mișcările obișnuite: spre sală, 90° în stânga și în dreapta, de la podea până peste cap.
  const limite = $derived(profil && {
    panMin: profil.pan_grade / 3 - 90, panMax: profil.pan_grade / 3 + 90,
    tiltMin: profil.tilt_grade / 2, tiltMax: profil.tilt_grade,
  })

  $effect(() => {
    document.documentElement.dataset.tema = tema
    localStorage.setItem('tema', tema)
  })
  $effect(() => localStorage.setItem('simulator', simulator ? 'pornit' : 'oprit'))
  $effect(() => {
    if (!gazda || !profil) return
    const cate = untrack(() => stare!.aparate.length)
    try {
      scena = new Scena(gazda, profil, cate, dinSimulator)
      untrack(() => scena!.marcheaza(alese))
      deseneaza()
    } catch {
      simulator = false
      eroare = 'Simulatorul nu merge pe acest laptop. Luminile funcționează normal.'
    }
    return () => { scena?.opreste(); scena = undefined }
  })

  $effect(() => { const a = [...alese]; scena?.marcheaza(a) })

  function deseneaza() {
    if (!scena || !ultimulCadru || !profil || !stare) return
    scena.deseneaza(stare.aparate.map((a) => citeste(ultimulCadru!, profil!, a.adresa)))
  }

  onMount(async () => {
    try {
      await ascultaCutia((c) => (cutie = c))
      const salvat = localStorage.getItem('cutie')
      if (salvat) await alegeCutia(JSON.parse(salvat))
      const p = await porneste((c) => { ultimulCadru = c; deseneaza() })
      alese = p.stare.aparate.map((_, i) => i)
      stare = p.stare
      cutie = p.cutie
      profil = p.profil
    } catch (e) { eroare = `Motorul de lumini nu răspunde: ${e}` }
  })

  async function cere(c: Promise<Stare>) {
    try { stare = await c; eroare = '' } catch (e) { eroare = `Comanda nu a ajuns la motor: ${e}` }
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
    <button class="simplu" onclick={() => (pagina = pagina === 'lumini' ? 'aparate' : 'lumini')}>
      {pagina === 'lumini' ? 'Cutie și test' : 'Înapoi la lumini'}
    </button>
    {#if pagina === 'lumini'}
      <button class="simplu" onclick={() => (simulator = !simulator)}>{simulator ? 'Ascunde simulatorul' : 'Arată simulatorul'}</button>
    {/if}
    <button class="simplu" onclick={() => (tema = tema === 'intunecata' ? 'deschisa' : 'intunecata')}>
      {tema === 'intunecata' ? 'Temă deschisă' : 'Temă întunecată'}
    </button>
  </header>

  {#if pagina === 'aparate'}<Aparate {profil} aparate={stare.aparate} {cutie} />{:else}
  <main class:fara={!simulator}>
    <section class="stanga">
      {#if simulator}<div class="simulator" bind:this={gazda}></div>{/if}
      <div class="beamuri" role="group" aria-label="Ce beam-uri comanzi">
        {#each stare.aparate as a, i (a.adresa)}
          <button class="beam" aria-pressed={alese.includes(i)} onclick={() => alege(i)}>
            <b style:--c={profil.culori[a.culoare].hex} class:stins={stare.stins || a.intensitate === 0}></b>
            <span>Beam {i + 1}<small>adresa {a.adresa}</small></span>
          </button>
        {/each}
        <button class="beam toate" aria-pressed={toate} onclick={() => (alese = stare!.aparate.map((_, i) => i))}>Toate</button>
      </div>
    </section>

    <aside>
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
        <Directie pan={primul.pan} tilt={primul.tilt} {...limite} schimba={(pan, tilt) => schimba({ pan, tilt })} />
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
  .simplu:hover { background: var(--panou); color: var(--text); }

  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 12px; padding: 0 12px 12px; }
  .stanga { display: flex; flex-direction: column; gap: 12px; min-height: 0; }
  .simulator { flex: 1; min-height: 0; overflow: hidden; border-radius: 12px; background: #07080a; }
  .simulator :global(canvas) { display: block; }

  .beamuri { display: grid; grid-template-columns: repeat(5, 1fr); gap: 8px; }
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
  aside section + section { padding-top: 14px; }
  .fara aside section { padding-top: 0; }
  h2 { display: flex; align-items: center; justify-content: space-between; min-height: 26px; margin-bottom: 6px; font-size: 16px; font-weight: 650; }
  h2 span { font-size: 14px; font-weight: 400; color: var(--text-2); }
  .ajutor { margin-bottom: 8px; color: var(--text-2); }

  .stinge { min-width: 170px; padding: 10px 16px; border-radius: 8px; background: var(--panou-2); font-weight: 650; font-size: 16px; }
  .stinge:not([aria-pressed='true']):hover { background: var(--linie); }
  .stinge[aria-pressed='true'] { background: var(--alarma); color: #fff; }

  .culori { display: grid; grid-template-columns: repeat(8, 1fr); gap: 8px; margin-bottom: 10px; }
  .culori button { height: 32px; border-radius: 8px; background: var(--c); box-shadow: inset 0 0 0 1px #0003; }
  .culori button[aria-pressed='true'] { outline: 2px solid var(--accent); outline-offset: 2px; }

  .comutator { width: 46px; height: 26px; border-radius: 13px; background: var(--sant); position: relative; }
  .comutator::after { content: ''; position: absolute; top: 4px; left: 4px; width: 18px; height: 18px; border-radius: 50%; background: var(--panou); transition: translate 0.12s; }
  .comutator[aria-checked='true'] { background: var(--accent); }
  .comutator[aria-checked='true']::after { translate: 20px; }

  .eroare { position: fixed; left: 24px; bottom: 100px; padding: 10px 14px; border-radius: 8px; background: var(--alarma); color: #fff; }
</style>
