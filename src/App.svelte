<script lang="ts">
  import { onMount, tick, untrack } from 'svelte'
  import Ajutor from './Ajutor.svelte'
  import Antet from './Antet.svelte'
  import Aparate from './Aparate.svelte'
  import Directie from './Directie.svelte'
  import Eveniment from './Eveniment.svelte'
  import Fascicul from './Fascicul.svelte'
  import type { ActiuniMomente } from './Momente.svelte'
  import Panou from './Panou.svelte'
  import Tinut from './Tinut.svelte'
  import Demo from './Demo.svelte'
  import Licentiat from './Licentiat.svelte'
  import Secvente from './Secvente.svelte'
  import EditareSecventa from './EditareSecventa.svelte'
  import Reglaj from './Reglaj.svelte'
  import {
    alegeCutia, alegeMoment, aplica, ascultaCutia, citeste, citesteWash, inaltimi, insereazaMoment, joaca, puneCuloriMoment, misca, mutaMoment, porneste, puneEveniment, puneVariante,
    redenumesteMoment, reseteazaPozitiile, salveazaMoment, citesteStarea, stergeMoment, stinge, tine,
    ecranComplet, fixeaza, puneAdresele, foloseste, tinePulsatie, citesteInstalatia, puneWash, blinder, puneAsezare, type StareInstalatie, type StareWash, type LocAparat, type DespreLicenta, desenGobo, pozitieFixa, POZITII_FIXE, opresteEfectele, pornesteSecventa, puneSecventa, rulare,
    type Aparat, type Efect, type Rulare, type Eveniment as DateEveniment, type Jocuri, type Miscare, type Profil, type Stare, type StareCutie,
  } from './motor'
  import type { Intrebare } from './ghid'
  import { Scena, type LocScena } from './scena'

  let profil = $state.raw<Profil>()
  /** Culorile din manualul beam-ului, pentru unealta de calibrare. */
  let culoriManual = $state.raw<Profil['culori']>([])
  /** Grupurile de aparate de azi, așezarea lor pe schelă și wash-ul. */
  let instalatie = $state.raw<StareInstalatie>({ grupuri: [], asezare: [], wash: null })
  const beamuriFolosite = $derived(instalatie.grupuri.some((g) => g.tip === 'beam' && g.folosit))
  const wash = $derived(instalatie.grupuri.some((g) => g.tip === 'wash' && g.folosit) ? instalatie.wash : null)
  let cereriInstalatie = 0
  async function instal(c: Promise<StareInstalatie>) {
    const aMea = ++cereriInstalatie
    try { const s = await c; if (aMea === cereriInstalatie) instalatie = s } catch (e) { eroare = `Comanda nu a ajuns la motor: ${e}` }
  }
  const schimbaFolosit = (id: string, da: boolean) => instal(foloseste(id, da))
  function schimbaWash(w: StareWash) {
    // Se vede pe loc, ca reglajele să nu sară cât trage mouse-ul.
    instalatie = { ...instalatie, wash: w }
    instal(puneWash(w))
  }
  function schimbaAsezarea(a: LocAparat[]) {
    instalatie = { ...instalatie, asezare: a }
    instal(puneAsezare(a))
  }
  /** Fără licență: modul demo, doar simulatorul; informarea apare la fiecare pornire. */
  let demo = $state(false)
  let licenta = $state.raw<DespreLicenta | null>(null)
  let eroareLicenta = $state<string | null>(null)
  let informareDemo = $state(false)
  /** Imediat după adăugarea unei licențe: ce conține, o singură dată. */
  let informareLicenta = $state(false)
  async function laLicenta() {
    informareDemo = false
    pagina = 'eveniment'
    await tick()
    document.getElementById('adauga-aparate')?.scrollIntoView({ block: 'start', behavior: 'smooth' })
    document.querySelector<HTMLInputElement>('#adauga-aparate input')?.focus()
  }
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
  /** Modul Editare: doar atunci se schimbă lista de momente. Programul pornește mereu fără el. */
  let editare = $state(false)
  /** Fila panoului de jos; se ține minte. */
  let fila = $state<'momente' | 'straturi' | 'wash'>((['straturi', 'wash'] as const).find((f) => f === localStorage.getItem('fila')) ?? 'momente')
  let strat = $state<'miscare' | 'culori' | 'lumini'>('miscare')
  let ajutor = $state(false)
  $effect(() => localStorage.setItem('fila', fila))
  // Fără wash azi, fila lui nu mai există.
  $effect(() => { if (fila === 'wash' && instalatie.grupuri.length && !wash) fila = 'momente' })

  const active = $derived(stare?.eveniment.active ?? 0)
  /** Câte beam-uri apar în simulator și în butoane: niciunul când nu sunt folosite azi. */
  const vizibile = $derived(beamuriFolosite ? active : 0)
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
    if (!gazda) return // gazda apare doar după ce avem profilul
    try {
      scena = new Scena(gazda, dinSimulator)
    } catch {
      simulator = false
      eroare = 'Simulatorul nu merge pe acest laptop. Luminile funcționează normal.'
    }
    return () => { scena?.opreste(); scena = undefined }
  })
  // Separat: după o calibrare se schimbă doar culorile, nu tot simulatorul.
  $effect(() => {
    if (!scena || !profil) return
    scena.culori = profil.culori.map((c) => c.hex)
    scena.gobo = profil.gobouri.map((_, i) => desenGobo(profil!, i))
  })

  $effect(() => {
    if (!scena || !stare) return
    // Ordinea de pe schelă: beam-urile și wash-ul, cum le-a tras utilizatorul.
    const tip = (id: string) => instalatie.grupuri.find((g) => g.id === id)?.tip
    const ordine: LocScena[] = instalatie.asezare.flatMap((l): LocScena[] => tip(l.grup) === 'wash' ? (wash ? [{ wash: l.i }] : []) : [{ beam: l.i }])
    scena.aranjeaza(stare.eveniment.montaje.slice(0, vizibile), ordine)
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
    if (wash) scena?.deseneazaWash(wash.adrese.slice(0, wash.active).map((a) => citesteWash(ultimulCadru!, a)))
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
      culoriManual = p.culori_manual
      instalatie = p.instalatie
      demo = p.demo
      licenta = p.licenta
      eroareLicenta = p.eroare_licenta
      informareDemo = p.demo
      informareLicenta = !!p.licenta && localStorage.getItem('licentaNoua') === '1'
      localStorage.removeItem('licentaNoua')
    } catch (e) { eroare = `Motorul de lumini nu răspunde: ${e}` }
  })

  let cereri = 0
  async function cere(c: Promise<Stare>) {
    // Un răspuns mai vechi nu are voie să anuleze o comandă dată între timp.
    const aMea = ++cereri
    try { const s = await c; if (aMea === cereri) stare = s; eroare = '' } catch (e) { eroare = `Comanda nu a ajuns la motor: ${e}` }
    // Momentul schimbă culoarea wash-ului, numărul de beam-uri schimbă așezarea.
    instal(citesteInstalatia())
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
  const actiuni: ActiuniMomente = {
    alege: (i) => cere(alegeMoment(i)),
    salveaza: salveazaInMoment,
    redenumeste: (i, nume) => cere(redenumesteMoment(i, nume)),
    async sterge(i) {
      ++cereri
      try { const [s, m] = await stergeMoment(i); stare = s; return m } catch (e) { eroare = `Momentul nu a putut fi șters: ${e}`; return null }
    },
    insereaza: (i, m) => cere(insereazaMoment(i, m)),
    muta: (din, la) => cere(mutaMoment(din, la)),
    puneVariante: (i, variante) => cere(puneVariante(i, variante)),
    puneCulori(i, culori, culoare) {
      // Se văd pe loc, ca reglajele să nu sară cât trage mouse-ul.
      stare = { ...stare!, momente: stare!.momente.map((m, k) => (k === i ? { ...m, culori, culoare } : m)) }
      cere(puneCuloriMoment(i, culori, culoare))
    },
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
  const daDrumul = () => { strobo = alb = blitz = orb = puls = false }
  let puls = $state(false)
  $effect(() => {
    tinePulsatie(puls)
    if (!puls) return
    const ceas = setInterval(() => tinePulsatie(true), 500)
    return () => clearInterval(ceas)
  })

  // ---------- Blinder: wash-ul pe alb, la maxim ----------
  let orb = $state(false)
  let orbFixat = $state(false)
  $effect(() => {
    const da = (orb || orbFixat) && !!wash
    blinder(da)
    if (!da) return
    const ceas = setInterval(() => blinder(true), 500)
    return () => clearInterval(ceas)
  })

  // ---------- Pornite cu clic și secvențele de efecte (Q W E R) ----------
  /** Clic pe efectul pornit îl oprește; pe altul, îl înlocuiește. */
  const comuta = (e: Efect) => { cere(fixeaza(stare!.fixat === e ? null : e)); urmareste() }
  let rul = $state.raw<Rulare | null>(null)
  let deEditat = $state<number | null>(null)
  let ceasRulare: ReturnType<typeof setInterval> | undefined
  /** Cât merge o secvență, fereastra întreabă des unde a ajuns, ca să arate progresul. */
  async function urmareste() {
    clearInterval(ceasRulare)
    rul = await rulare()
    if (rul) ceasRulare = setInterval(async () => { rul = await rulare(); if (!rul) clearInterval(ceasRulare) }, 100)
  }
  async function pornesteSecv(i: number) { await cere(pornesteSecventa(i)); urmareste() }
  async function opresteTot() { await cere(opresteEfectele()); urmareste() }
  $effect(() => { if (!editare) deEditat = null })

  // ---------- Ecran complet: F11 intră și iese; Esc oprește întâi efectele, apoi iese ----------
  let ecran = $state(false)
  const comutaEcran = async (da?: boolean) => { ecran = await ecranComplet(da) }
  function tastaEcran(e: KeyboardEvent) {
    if (e.key === 'F11') { e.preventDefault(); comutaEcran() }
    else if (e.key === 'Escape' && !ajutor && deEditat === null) {
      if (stare?.fixat || rul) opresteTot()
      else if (ecran) comutaEcran(false)
    }
  }

  // ---------- Ajutor: duce la butonul despre care e vorba și îl face să clipească ----------
  let bula = $state<{ text: string; left: number; top?: number; bottom?: number } | null>(null)
  let clipesc: HTMLElement[] = []
  let ceasBula: ReturnType<typeof setTimeout> | undefined
  function gataBula() {
    clearTimeout(ceasBula)
    clipesc.forEach((el) => el.classList.remove('ghid-arata'))
    clipesc = []
    bula = null
  }
  async function arataGhid(q: Intrebare) {
    ajutor = false
    gataBula()
    if (q.pagina) pagina = q.pagina
    if (q.fila === 'momente' || q.fila === 'wash') fila = q.fila
    else if (q.fila) { fila = 'straturi'; strat = q.fila }
    await tick()
    for (const t of q.tinte) {
      const gasite = [...document.querySelectorAll<HTMLElement>(t)].filter((el) => el.getClientRects().length)
      if (!gasite.length) continue
      gasite[0].scrollIntoView({ block: 'nearest' })
      gasite.forEach((el) => { void el.offsetWidth; el.classList.add('ghid-arata') })
      clipesc = gasite
      const r = gasite.map((el) => el.getBoundingClientRect())
      const sus = Math.min(...r.map((x) => x.top)), jos = Math.max(...r.map((x) => x.bottom)), stanga = Math.min(...r.map((x) => x.left))
      const left = Math.max(12, Math.min(stanga, innerWidth - 352))
      bula = jos + 130 < innerHeight ? { text: q.raspuns, left, top: jos + 12 } : { text: q.raspuns, left, bottom: innerHeight - sus + 12 }
      // Stă un minut, ca să apuci să citești; se închide mai devreme cu ×, Esc sau clic în altă parte.
      ceasBula = setTimeout(gataBula, 60000)
      return
    }
  }

  /** Clic pe un beam sau pe lumina lui în simulator: doar acela. */
  const dinSimulator = (i: number) => { alese = [i] }
  function alege(i: number) {
    // Rămâne mereu cel puțin un beam ales.
    if (toate) alese = [i]
    else if (!alese.includes(i)) alese = [...alese, i].sort()
    else if (alese.length > 1) alese = alese.filter((x) => x !== i)
  }
</script>

<svelte:window onblur={daDrumul} onkeydown={(e) => { if (e.key === 'Escape' && bula) { gataBula(); return } tastaMoment(e); tastaEcran(e) }}
  onpointerdown={(e) => { if (bula && !(e.target instanceof Element && e.target.closest('.bula'))) gataBula() }} />

{#if stare && profil && primul && limite}
  <Antet {demo} {cutie} stins={stare.stins} {pagina} alegePagina={(p) => { pagina = p; gataBula() }} stinge={() => { cere(stinge(!stare!.stins)); setTimeout(urmareste, 50) }}
    {ecran} {comutaEcran} bind:simulator bind:tema bind:ajutor />
  {#if ajutor}<Ajutor inchide={() => (ajutor = false)} arata={arataGhid} />{/if}

  {#if pagina === 'aparate'}<Aparate {profil} {culoriManual} aparate={stare.aparate.slice(0, vizibile)} {cutie} {demo} {licenta} {laLicenta} culoriNoi={(p, s) => { profil = p; stare = s }} />{:else}
  {#if pagina === 'lumini' && !beamuriFolosite}
  <main class="niciunul">
    <p>Niciun aparat folosit azi.</p>
    <button class="buton-mare" onclick={() => (pagina = 'eveniment')}>Bifează-le în Setup eveniment</button>
  </main>
  {:else}
  <main class:fara={!simulator}>
    <section class="stanga">
      {#if simulator}<div class="simulator" bind:this={gazda}></div>{/if}
      {#if vizibile}
      <div class="beamuri" class:multe={vizibile > 5} data-ghid="beamuri" role="group" aria-label="Ce beam-uri comanzi">
        {#each stare.aparate.slice(0, vizibile) as a, i (i)}
          <button class="beam" aria-pressed={alese.includes(i)} onclick={() => alege(i)}>
            <b style:--c={buline[i]} class:stins={!buline[i]}></b>
            <span>Beam {i + 1}<small>{pagina === 'eveniment' ? (stare.eveniment.montaje[i].pe_case ? 'pe case' : 'pe schelă') : `adresa ${a.adresa}`}</small></span>
          </button>
        {/each}
        <button class="beam toate" aria-pressed={toate} onclick={() => (alese = [...Array(active).keys()])}>Toate</button>
      </div>
      {/if}
      <div class="efecte" class:cu-wash={!!wash} role="group" aria-label="Efecte și secvențe">
        <Tinut nume="Strobo" tasta=" " eticheta="Space" apasat={strobo} fixat={stare.fixat === 'strobo'} pune={(da) => (strobo = da)} comuta={() => comuta('strobo')} ghid="tinut" />
        <Tinut nume="Strobo alb" tasta="Shift" eticheta="Shift" apasat={alb} fixat={stare.fixat === 'alb'} pune={(da) => (alb = da)} comuta={() => comuta('alb')} ghid="tinut" />
        <Tinut nume="Blitz" tasta="Control" eticheta="Ctrl" apasat={blitz} fixat={stare.fixat === 'blitz'} pune={(da) => (blitz = da)} comuta={() => comuta('blitz')} ghid="tinut" />
        <Tinut nume="Pulsație" tasta="Alt" eticheta="Alt" apasat={puls} fixat={stare.fixat === 'pulsatie'} pune={(da) => (puls = da)} comuta={() => comuta('pulsatie')} ghid="pulsatie"
          ignora={() => !!document.querySelector('.harta:hover') || !!document.activeElement?.closest('.harta')} />
        {#if wash}
          <Tinut nume="Blinder" tasta="b" eticheta="B" apasat={orb} fixat={orbFixat} pune={(da) => (orb = da)} comuta={() => (orbFixat = !orbFixat)} ghid="blinder" />
        {/if}
        <span class="despartitor" aria-hidden="true"></span>
        <Secvente secvente={stare.secvente} {rul} {editare} {deEditat} porneste={pornesteSecv} editeaza={(i) => (deEditat = i)} />
      </div>
      {#if editare && deEditat !== null && pagina === 'lumini'}
        <EditareSecventa secventa={stare.secvente[deEditat]} pune={(pasi) => cere(puneSecventa(deEditat!, pasi))} inchide={() => (deEditat = null)} />
      {/if}
      {#if pagina === 'lumini'}
        <Panou {profil} miscare={stare.miscare} jocuri={stare.jocuri} clasice={stare.importate} momente={stare.momente} moment={stare.moment}
          {puneMiscarea} {puneJocurile} {actiuni} {wash} puneWash={schimbaWash} bind:editare bind:fila bind:strat />
      {/if}
    </section>

    <aside>
      {#if pagina === 'eveniment'}
        <Eveniment {profil} eveniment={stare.eveniment} {alese} pune={schimbaEvenimentul} {instalatie} {demo} foloseste={schimbaFolosit} puneWash={schimbaWash} puneAsezare={schimbaAsezarea}
          adrese={stare.aparate.map((a) => a.adresa)} puneAdrese={(a) => cere(puneAdresele(a))} />
      {:else}
      <section>
        <h2>Culoare <span>{stare.jocuri.culori.pornit ? 'merge jocul de culori' : profil.culori[primul.culoare].nume}</span></h2>
        <div class="culori" data-ghid="culori">
          {#each profil.culori as c, i (c.nume)}
            <button title={c.nume} aria-label={c.nume} aria-pressed={!stare.jocuri.culori.pornit && primul.culoare === i} style:--c={c.hex}
              onclick={() => schimbaCuloarea(i)}></button>
          {/each}
        </div>
        <Reglaj nume="Intensitate" valoare={Math.round(primul.intensitate * 100)} arata={(v) => `${v}%`}
          schimba={(v) => schimba({ intensitate: v / 100 })} />
      </section>

      <section data-ghid="directie">
        <h2>Direcție
          <button class="mic" data-ghid="reseteaza" title="Oprește mișcarea și duce toate beam-urile drept în față, jos pe ring"
            onclick={() => cere(reseteazaPozitiile())}>Resetează pozițiile</button>
        </h2>
        <Directie lateral={primul.lateral} inaltime={primul.inaltime} {...limite} zona={stare.eveniment.montaje[alese[0]].zona}
          schimba={(lateral, inaltime) => schimba({ lateral, inaltime })} />
        <div class="fixe" data-ghid="pozitii" role="group" aria-label="Poziții fixe">
          {#each POZITII_FIXE as nume, k (nume)}
            <button title="Toate beam-urile: {nume}. Mișcarea se oprește." onclick={() => cere(pozitieFixa(k))}>{nume}</button>
          {/each}
        </div>
      </section>

      <Fascicul {profil} aparat={primul} {schimba} />
      {/if}
    </aside>
  </main>
  {/if}
  {/if}
{/if}
{#if eroare}<p class="eroare" role="alert">{eroare}</p>{/if}
{#if informareLicenta && licenta}<Licentiat {licenta} inchide={() => (informareLicenta = false)} />{/if}
{#if informareDemo}<Demo eroare={eroareLicenta} inchide={() => (informareDemo = false)} amLicenta={laLicenta} />{/if}
{#if bula}<div class="bula" role="status" style:left="{bula.left}px" style:top={bula.top === undefined ? undefined : `${bula.top}px`}
  style:bottom={bula.bottom === undefined ? undefined : `${bula.bottom}px`}><p>{bula.text}</p>
  <button aria-label="Închide" title="Închide (Esc)" onclick={gataBula}>×</button></div>{/if}

<style>
  .bula {
    position: fixed; z-index: 30; display: flex; align-items: flex-start; gap: 6px; max-width: 360px; padding: 10px 8px 10px 14px; border-radius: 10px;
    background: var(--accent); color: var(--pe-accent); font-weight: 500; box-shadow: 0 8px 30px #0007;
  }
  .bula p { margin: 0; }
  .bula button { flex: none; width: 26px; height: 26px; margin-top: -3px; border-radius: 6px; color: inherit; font-size: 20px; line-height: 1; opacity: 0.75; }
  .bula button:hover { opacity: 1; background: #0002; }

  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 12px; padding: 0 12px 12px; }
  .stanga { display: flex; flex-direction: column; gap: 12px; min-height: 0; }
  .simulator { flex: 1; min-height: 0; overflow: hidden; border-radius: 12px; background: #07080a; }
  .simulator :global(canvas) { display: block; }

  .niciunul { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; color: var(--text-2); font-size: 16px; }
  .buton-mare { padding: 10px 18px; border-radius: 10px; background: var(--accent); color: var(--pe-accent); font-weight: 600; }
  .beamuri { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 8px; }
  .efecte { display: grid; grid-template-columns: repeat(4, 1fr) 1px repeat(4, 1.15fr); gap: 8px; min-height: 54px; }
  /* Cu Blinder, încă un buton ținut în același rând. */
  .efecte.cu-wash { grid-template-columns: repeat(5, 1fr) 1px repeat(4, 1.15fr); }
  .despartitor { background: var(--linie); margin: 6px 0; }
  .fixe { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; margin-top: 8px; }
  .fixe button { min-width: 0; padding: 5px 2px; border-radius: 7px; background: var(--panou-2); font-size: 12px; font-weight: 600; line-height: 1.15; }
  .fixe button:hover { background: var(--linie); }
  /* Fără simulator, reglajele primesc tot ecranul. */
  main.fara { grid-template-columns: 1fr; grid-template-rows: auto 1fr; }
  .fara aside { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 0 32px; align-content: start; }
  .beam { display: flex; align-items: center; justify-content: center; gap: 12px; min-height: 64px; padding: 8px; border-radius: 12px; background: var(--panou); font-weight: 600; font-size: 16px; text-align: left; }
  .beam small { display: block; font-size: 12px; font-weight: 400; color: var(--text-2); }
  .beam b { width: 22px; height: 22px; border-radius: 50%; background: var(--c); box-shadow: inset 0 0 0 1px #0003; }
  .beam b.stins { background: none; box-shadow: inset 0 0 0 2px var(--linie); }
  .beam:hover { background: var(--panou-2); }
  .beam[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--accent); }
  /* Peste 5 beam-uri: bulina deasupra, textul pe un rând, ca să încapă toate. */
  .multe .beam { flex-direction: column; gap: 4px; padding: 6px 4px; font-size: 14px; text-align: center; white-space: nowrap; }
  .multe .beam b { width: 14px; height: 14px; }
  .multe .beam small { font-size: 11px; }

  aside { overflow-y: auto; border-radius: 12px; background: var(--panou); padding: 12px 16px; scrollbar-width: thin; scrollbar-color: var(--linie) transparent; }


  .mic { padding: 3px 10px; border-radius: 7px; background: var(--panou-2); color: var(--text); font-size: 13px; font-weight: 600; }
  .mic:hover { background: var(--linie); }

  .culori { display: grid; grid-template-columns: repeat(8, 1fr); gap: 8px; margin-bottom: 10px; }
  .culori button { height: 32px; border-radius: 8px; background: var(--c); box-shadow: inset 0 0 0 1px #0003; }
  .culori button[aria-pressed='true'] { outline: 2px solid var(--accent); outline-offset: 2px; }


  .eroare { position: fixed; left: 24px; bottom: 100px; padding: 10px 14px; border-radius: 8px; background: var(--alarma); color: #fff; }
</style>
