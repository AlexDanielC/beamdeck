<script lang="ts">
  // Cutia DMX și testul canalelor pe beam-ul real.
  import { onDestroy } from 'svelte'
  import Reglaj from './Reglaj.svelte'
  import Tine from './Tine.svelte'
  import Necunoscut from './Necunoscut.svelte'
  import { logoFirma, puneLogo, scoateLogo } from './logoFirma.svelte'
  import {
    alegeCutia, calibreazaCulori, canalTest, culoriDinManual, lampa, listaUsb, opresteTest, pornesteTest, textCutie,
    type Aparat, type Preferinta, type Profil, type Stare, type StareCutie, type Valoare,
    type DespreLicenta, scoateLicenta,
  } from './motor'

  let { profil, culoriManual, aparate, cutie, demo, licenta, laLicenta, culoriNoi }: {
    profil: Profil; culoriManual: Profil['culori']; aparate: Aparat[]; cutie: StareCutie
    /** Fără licență: modul demo; „laLicenta” duce la Setup eveniment → Adaugă aparate. */
    demo: boolean; licenta: DespreLicenta | null; laLicenta: () => void
    culoriNoi: (p: Profil, s: Stare) => void
  } = $props()

  // ---------- Licența ----------
  let scoate = $state(false)
  let eroareScoate = $state('')
  async function scoateAcum() {
    try {
      const atentie = await scoateLicenta()
      if (atentie) { eroareScoate = atentie; setTimeout(() => location.reload(), 6000) } else location.reload()
    } catch (e) { eroareScoate = String(e) }
  }

  // ---------- Personalizare ----------
  let eroareLogo = $state('')
  async function alegeLogo(e: Event & { currentTarget: HTMLInputElement }) {
    const f = e.currentTarget.files?.[0]
    e.currentTarget.value = ''
    if (!f) return
    eroareLogo = ''
    try { await puneLogo(f) } catch (err) { eroareLogo = err instanceof Error ? err.message : String(err) }
  }

  // ---------- Ce se testează: un beam din configurație sau un aparat necunoscut ----------
  let mod = $state<'beam' | 'necunoscut'>('beam')
  function alegeMod(m: typeof mod) { if (m === 'necunoscut' && testat !== undefined) opreste(); mod = m }

  // ---------- Cutia ----------
  let pref = $state<Preferinta>(JSON.parse(localStorage.getItem('cutie') ?? '{"port":null,"tip":null}'))
  function alege(p: Partial<Preferinta>) {
    pref = { ...pref, ...p }
    localStorage.setItem('cutie', JSON.stringify(pref))
    alegeCutia(pref)
  }
  let copiat = $state('')
  async function copiaza(ce: string, text: string) {
    await navigator.clipboard.writeText(text)
    copiat = ce
    setTimeout(() => (copiat = ''), 2000)
  }
  const detaliiCutie = async () => [
    'Cutia DMX – BeamDeck', `Stare: ${textCutie(cutie)} ${cutie.port ?? ''} ${cutie.detalii}`,
    'Porturi:', ...cutie.porturi.map((p) => `  ${p.nume} ${p.descriere}`),
    'Aparate USB:', ...(await listaUsb()).map((x) => `  ${x}`),
  ].join('\n')

  // ---------- Lampa ----------
  let lampaTrimisa = $state('')
  function trimiteLampa(aprinde: boolean) {
    lampa(aparate.map((_, i) => i), aprinde)
    lampaTrimisa = aprinde ? 'Comanda de aprindere a plecat.' : 'Comanda de stingere a plecat.'
    setTimeout(() => (lampaTrimisa = ''), 6000)
  }

  // ---------- Testul ----------
  let testat = $state<number>()
  let valori = $state<number[]>([])
  let canal = $state(1)
  let ultima = $state<Valoare>()
  type Nota = { ok: boolean; text: string }
  const cheie = $derived(`raport-${profil.id}`)
  // svelte-ignore state_referenced_locally
  let note = $state<Record<string, Nota>>(JSON.parse(localStorage.getItem(`raport-${profil.id}`) ?? '{}'))

  const functie = $derived(profil.functii.find((f) => f.canal === canal)!)
  const intervale = $derived(intervaleleCanalului(canal))
  function intervaleleCanalului(c: number): (Valoare & { hex?: string })[] {
    const f = profil.functii.find((f) => f.canal === c)!
    return c === profil.harta.culoare ? [...profil.culori, ...f.intervale] : f.intervale
  }
  const id = (c: number, v: Valoare) => `${c}:${v.interval.join('-')}`
  const notate = (c: number) => intervaleleCanalului(c).filter((v) => note[id(c, v)]).length

  async function testeaza(i: number) {
    if (testat === i) return opreste()
    const v = await pornesteTest(i)
    if (v) { valori = v; testat = i; ultima = undefined }
  }
  function opreste() { testat = undefined; ultima = undefined; opresteTest() }
  onDestroy(opresteTest)

  function pune(valoare: number) {
    valori[canal - 1] = valoare
    ultima = intervale.find((v) => valoare >= v.interval[0] && valoare <= v.interval[1])
    canalTest(canal, valoare)
  }
  function noteaza(n: Nota | undefined) {
    if (!ultima) return
    if (n) note[id(canal, ultima)] = n
    else delete note[id(canal, ultima)]
    localStorage.setItem(cheie, JSON.stringify(note))
  }
  const nota = $derived(ultima && note[id(canal, ultima)])

  // ---------- Calibrarea culorilor ----------
  // Pentru fiecare culoare din manual: valoarea la care beam-ul real o arată curat; null = nu există pe roată.
  const cheieCalibrare = $derived(`calibrare-${profil.id}`)
  // svelte-ignore state_referenced_locally
  let ciorna = $state<Record<string, number | null>>(JSON.parse(localStorage.getItem(`calibrare-${profil.id}`) ?? '{}'))
  let mesajCulori = $state('')
  const eCuloare = $derived(canal === profil.harta.culoare)
  const gasite = $derived(culoriManual.filter((c) => c.nume in ciorna).length)
  const calibrate = $derived(JSON.stringify(profil.culori.map((c) => c.interval)) !== JSON.stringify(culoriManual.map((c) => c.interval)))
  const acum = (nume: string) => profil.culori.find((c) => c.nume === nume)
  function pastreaza() { localStorage.setItem(cheieCalibrare, JSON.stringify(ciorna)) }
  function atribuie(nume: string) {
    const v = valori[canal - 1]
    if (ciorna[nume] === v) delete ciorna[nume]
    else {
      // O valoare aparține unei singure culori.
      for (const k in ciorna) if (ciorna[k] === v) delete ciorna[k]
      ciorna[nume] = v
    }
    pastreaza()
  }
  function lipseste(nume: string) {
    if (ciorna[nume] === null) delete ciorna[nume]
    else ciorna[nume] = null
    pastreaza()
  }
  function arataMesaj(text: string) { mesajCulori = text; setTimeout(() => (mesajCulori = ''), 6000) }
  async function salveazaCulori() {
    // Culorile neverificate își păstrează valoarea de acum.
    const v = culoriManual.map((c) => (c.nume in ciorna ? ciorna[c.nume] : acum(c.nume) ? mijloc(acum(c.nume)!) : null))
    try {
      const r = await calibreazaCulori(v)
      culoriNoi(r.profil, r.stare)
      ultima = undefined
      ciorna = {}
      pastreaza()
      arataMesaj('Culorile s-au salvat. Butoanele de culoare folosesc de acum valorile tale.')
    } catch (e) { arataMesaj(`Nu s-au salvat: ${e}.`) }
  }
  async function dinManual() {
    const r = await culoriDinManual()
    culoriNoi(r.profil, r.stare)
    ultima = undefined
    arataMesaj('Culorile sunt din nou cele din manual.')
  }
  const mijloc = (c: Valoare) => Math.floor((c.interval[0] + c.interval[1]) / 2)

  // ---------- Gobo-urile care nu sunt în configurație ----------
  // Unele beam-uri au mai multe gobo-uri decât știe configurația: le găsești cu cursorul și le notezi aici.
  type GoboGasit = { valoare: number; text: string }
  const cheieGobo = $derived(`gobo-gasite-${profil.id}`)
  // svelte-ignore state_referenced_locally
  let goboGasite = $state<GoboGasit[]>(JSON.parse(localStorage.getItem(`gobo-gasite-${profil.id}`) ?? '[]'))
  const eGobo = $derived(canal === profil.harta.gobo)
  function pastreazaGobo() { localStorage.setItem(cheieGobo, JSON.stringify(goboGasite)) }
  function goboNou() {
    const v = valori[canal - 1]
    if (goboGasite.some((g) => g.valoare === v)) return
    goboGasite = [...goboGasite, { valoare: v, text: '' }].sort((a, b) => a.valoare - b.valoare)
    pastreazaGobo()
  }
  function stergeGobo(v: number) { goboGasite = goboGasite.filter((g) => g.valoare !== v); pastreazaGobo() }

  const raport = () => [
    `Raport de test – ${profil.nume}`,
    ...profil.functii.flatMap((f) => intervaleleCanalului(f.canal)
      .filter((v) => note[id(f.canal, v)])
      .map((v) => {
        const n = note[id(f.canal, v)]
        return `Canal ${f.canal} ${f.nume}, ${v.interval.join('–')} „${v.nume}”: ${n.ok ? 'corect' : `ALTCEVA: ${n.text || '(fără detalii)'}`}`
      })),
    ...(goboGasite.length ? [
      `Gobo-uri găsite în plus față de configurație (${profil.gobouri.length} în configurație, ${profil.gobouri.length + goboGasite.length} în total):`,
      ...goboGasite.map((g, i) => `  Gobo ${profil.gobouri.length + i + 1}: valoarea ${g.valoare}${g.text ? ` – ${g.text}` : ''}`),
    ] : []),
  ].join('\n')
</script>

<main>
  <div class="coloana">
    <section data-ghid="licenta-info">
      <h2>Licența</h2>
      {#if licenta}
        <dl class="licenta">
          <dt>Firma</dt><dd>{licenta.firma}</dd>
          <dt>Aparate</dt><dd>{licenta.aparate.join(', ')}</dd>
          <dt>Codul</dt><dd class="cod">{licenta.cod}</dd>
          <dt>Pe calculatoare</dt><dd>{licenta.calculatoare}</dd>
        </dl>
        {#if !scoate}
          <button class="buton scoate" onclick={() => (scoate = true)}>Scoate licența de pe acest calculator</button>
        {:else}
          <div class="confirma">
            <p>Programul trece în modul demo și nu mai comandă luminile. O pui oricând la loc cu codul și fișierul de licență.</p>
            {#if eroareScoate}<p class="rau">{eroareScoate}</p>{/if}
            <div class="rand">
              <button class="buton pericol" onclick={scoateAcum}>Da, scoate-o</button>
              <button class="buton" onclick={() => (scoate = false)}>Anulează</button>
            </div>
          </div>
        {/if}
      {:else}
        <p class="stare">Mod demo: fără licență, spre lumini nu iese nimic.</p>
        <button class="buton" onclick={laLicenta}>Adaugă licența</button>
      {/if}
    </section>
    <section>
      <h2>Cutia DMX</h2>
      <p class="stare" class:bine={cutie.fel === 'conectata'} class:rau={cutie.fel !== 'conectata' && cutie.fel !== 'lipsa'}>{textCutie(cutie)}</p>
      {#if cutie.fel === 'lipsa'}<p class="ajutor">Conecteaz-o la USB. Aplicația o caută singură.</p>{/if}
      {#if cutie.fel === 'ocupata'}<p class="ajutor">Închide celălalt program de lumini (de exemplu LumiDMX). BeamDeck se conectează apoi singur.</p>{/if}
      {#if cutie.fel === 'nesuportata'}<p class="ajutor">Cutia este de tip {cutie.detalii}, pe care aplicația încă nu îl poate folosi.</p>{/if}
      {#if cutie.fel === 'eroare'}<p class="ajutor">Scoate cablul USB și pune-l la loc. Detalii: {cutie.detalii}</p>{/if}

      <label>Unde e conectată
        <select value={pref.port ?? ''} onchange={(e) => alege({ port: e.currentTarget.value || null })}>
          <option value="">Caută singur</option>
          {#each cutie.porturi as p (p.nume)}<option value={p.nume}>{p.nume}, {p.descriere}</option>{/each}
          {#if pref.port && !cutie.porturi.some((p) => p.nume === pref.port)}<option value={pref.port}>{pref.port} (neconectat)</option>{/if}
        </select>
      </label>
      <label>Tipul cutiei
        <select value={pref.tip ?? ''} onchange={(e) => alege({ tip: (e.currentTarget.value || null) as Preferinta['tip'] })}>
          <option value="">Recunoaște singur</option>
          <option value="simpla">Simplă (Open DMX)</option>
          <option value="pro">Pro (Enttec Pro)</option>
        </select>
      </label>
      <p class="ajutor">Dacă e conectată, dar beam-urile nu reacționează, încearcă celălalt tip.</p>
      <button class="buton" onclick={async () => copiaza('cutie', await detaliiCutie())}>{copiat === 'cutie' ? 'Copiat' : 'Copiază detaliile cutiei'}</button>
    </section>

    <section data-ghid="personalizare">
      <h2>Personalizare</h2>
      <p class="ajutor">Logo-ul firmei tale apare sus, lângă BeamDeck. PNG, JPG sau SVG; cel mai bine arată unul pe fond transparent.</p>
      {#if logoFirma.src}<img class="logo" src={logoFirma.src} alt="Logo-ul firmei" />{/if}
      <div class="rand">
        <label class="buton fisier">{logoFirma.src ? 'Alege alt logo' : 'Alege logo-ul'}
          <input type="file" accept="image/png,image/jpeg,image/svg+xml,image/webp" onchange={alegeLogo} />
        </label>
        {#if logoFirma.src}<button class="buton" onclick={scoateLogo}>Scoate logo-ul</button>{/if}
      </div>
      {#if eroareLogo}<p class="ajutor rau">{eroareLogo}</p>{/if}
    </section>

    <section>
      <h2>Lămpile beam-urilor</h2>
      <p class="ajutor">Ține apăsat 2 secunde. După stingere, lasă beam-urile să se răcească înainte să le aprinzi din nou.</p>
      <div class="rand">
        <Tine nume="Aprinde lămpile" secunde={2} gata={() => trimiteLampa(true)} />
        <Tine nume="Stinge lămpile" secunde={2} gata={() => trimiteLampa(false)} />
      </div>
      <p class="ajutor" role="status">{lampaTrimisa}</p>
    </section>
  </div>

  <section class="test">
    <div class="file" role="group" aria-label="Ce testezi">
      <button aria-pressed={mod === 'beam'} onclick={() => alegeMod('beam')}>Testează un beam</button>
      <button aria-pressed={mod === 'necunoscut'} data-ghid="necunoscut" onclick={() => alegeMod('necunoscut')}>Aparat necunoscut</button>
    </div>
    {#if mod === 'necunoscut'}
      <Necunoscut {demo} />
    {:else}
    <div class="rand">
      {#each aparate as a, i (i)}
        <button class="buton" aria-pressed={testat === i} onclick={() => testeaza(i)}>Beam {i + 1}</button>
      {/each}
      {#if testat !== undefined}<button class="buton" onclick={opreste}>Oprește testul</button>{/if}
    </div>

    {#if testat === undefined}
      <p class="ajutor">Alege un beam. Apoi încerci pe rând culorile, gobo-urile și celelalte funcții și notezi dacă beam-ul face ce scrie pe buton.</p>
    {:else}
      <div class="lucru">
        <div class="canale" role="group" aria-label="Canalul testat">
          {#each profil.functii as f (f.canal)}
            <button aria-pressed={canal === f.canal} onclick={() => { canal = f.canal; ultima = undefined }}>
              <b>{f.canal}</b><span>{f.nume}</span>
              {#if notate(f.canal)}<small>{notate(f.canal)}/{intervaleleCanalului(f.canal).length}</small>{/if}
            </button>
          {/each}
        </div>
        <div class="detaliu">
          <h3>{functie.nume}</h3>
          <div class="trimisa">
            <Reglaj nume="Valoarea trimisă" valoare={valori[canal - 1]} max={255} arata={String} schimba={pune} />
            <button class="buton" aria-label="Cu 1 mai puțin" disabled={valori[canal - 1] <= 0} onclick={() => pune(valori[canal - 1] - 1)}>−</button>
            <button class="buton" aria-label="Cu 1 mai mult" disabled={valori[canal - 1] >= 255} onclick={() => pune(valori[canal - 1] + 1)}>+</button>
          </div>
          <div class="valori">
            {#each intervale as v (v.interval[0])}
              {@const n = note[id(canal, v)]}
              <button class="buton" aria-pressed={ultima === v} class:corect={n?.ok} class:gresit={n && !n.ok}
                onclick={() => pune(mijloc(v))}>
                {#if v.hex}<i style:background={v.hex}></i>{/if}{v.nume}
              </button>
            {/each}
          </div>
          {#if eGobo}
            <div class="gobo-gasite" data-ghid="gobo-gasite">
              <h3>Câte gobo-uri are beam-ul? <span>{profil.gobouri.length} în configurație{#if goboGasite.length}{` · ${goboGasite.length} ${goboGasite.length === 1 ? "găsit" : "găsite"} în plus · `}<b>{profil.gobouri.length + goboGasite.length} în total</b>{/if}</span></h3>
              <p class="ajutor">Dacă beam-ul are mai multe gobo-uri decât butoanele de mai sus, mergi cu cursorul (sau cu +5) mai departe de ultimul. Când apare un gobo nou, apasă „Gobo nou aici” și scrie cum arată.</p>
              <div class="rand">
                <button class="buton" disabled={valori[canal - 1] >= 255} onclick={() => pune(Math.min(255, valori[canal - 1] + 5))}>+5</button>
                <button class="buton principal" onclick={goboNou}>Gobo nou aici (valoarea {valori[canal - 1]})</button>
              </div>
              {#if goboGasite.length}
                <ul>
                  {#each goboGasite as g, i (g.valoare)}
                    <li>
                      <button class="buton" onclick={() => pune(g.valoare)} title="Trimite iar valoarea asta">Gobo {profil.gobouri.length + i + 1} · {g.valoare}</button>
                      <input placeholder="Cum arată? De exemplu: stea cu 5 colțuri" value={g.text}
                        oninput={(e) => { g.text = e.currentTarget.value; pastreazaGobo() }} />
                      <button class="x" aria-label="Scoate gobo-ul {g.valoare}" onclick={() => stergeGobo(g.valoare)}>×</button>
                    </li>
                  {/each}
                </ul>
              {/if}
            </div>
          {/if}
          {#if ultima}
            <div class="intrebare">
              <p>Beam-ul arată „{ultima.nume}”?</p>
              <div class="rand">
                <button class="buton" aria-pressed={nota?.ok === true} onclick={() => noteaza(nota?.ok ? undefined : { ok: true, text: '' })}>Da</button>
                <button class="buton" aria-pressed={nota?.ok === false} onclick={() => noteaza(nota?.ok === false ? undefined : { ok: false, text: '' })}>Nu, altceva</button>
                {#if nota && !nota.ok}
                  <input placeholder="Ce vezi? De exemplu: verde, tremură" value={nota.text} oninput={(e) => noteaza({ ok: false, text: e.currentTarget.value })} />
                {/if}
              </div>
            </div>
          {/if}
          {#if eCuloare}
            <div class="calibrare" data-ghid="calibrare">
              <h3>Culorile beam-ului tău <span>{gasite} din {culoriManual.length} verificate</span></h3>
              <p class="ajutor">Mută cursorul de mai sus (sau − și +) până beam-ul arată o culoare curată, apoi apasă pe numele ei. Dacă o culoare nu există pe roata ta, apasă × lângă ea.</p>
              <div class="nuante">
                {#each culoriManual as c (c.nume)}
                  {@const v = ciorna[c.nume]}
                  <span class="nuanta" class:gasita={typeof v === 'number'} class:lipsa={v === null}>
                    <button class="buton" onclick={() => atribuie(c.nume)} title="Beam-ul arată acum {c.nume}">
                      <i style:background={c.hex}></i>{c.nume}
                      <small>{typeof v === 'number' ? v : v === null ? 'nu există' : acum(c.nume) ? mijloc(acum(c.nume)!) : 'nu există'}</small>
                    </button>
                    <button class="x" aria-label="{c.nume} nu există pe roată" aria-pressed={v === null} onclick={() => lipseste(c.nume)}>×</button>
                  </span>
                {/each}
              </div>
              <div class="rand">
                <button class="buton principal" disabled={!gasite} onclick={salveazaCulori}>Salvează culorile</button>
                {#if calibrate}<button class="buton" onclick={dinManual}>Înapoi la tabelul din manual</button>{/if}
                <p class="ajutor" role="status">{mesajCulori}</p>
              </div>
            </div>
          {/if}
        </div>
      </div>
      <div class="rand jos">
        <button class="buton" disabled={!Object.keys(note).length && !goboGasite.length} onclick={() => copiaza('raport', raport())}>{copiat === 'raport' ? 'Copiat' : 'Copiază raportul'}</button>
        <p class="ajutor">Notele se păstrează. Raportul îl trimiți ca să corectăm configurația beam-ului.</p>
      </div>
    {/if}
    {/if}
  </section>
</main>

<style>
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: 340px minmax(0, 1fr); gap: 12px; padding: 0 12px 12px; }
  .coloana { display: flex; flex-direction: column; gap: 12px; overflow-y: auto; }
  section { padding: 16px; border-radius: 12px; background: var(--panou); }
  .coloana section:last-child { flex: 1; }
  h2 { margin-bottom: 8px; font-size: 16px; font-weight: 650; }
  h3 { margin-bottom: 8px; font-size: 15px; font-weight: 650; }
  .ajutor { margin: 6px 0; color: var(--text-2); }
  .stare { font-weight: 600; }
  .licenta { display: grid; grid-template-columns: auto 1fr; gap: 4px 14px; margin: 0; }
  .licenta dt { color: var(--text-2); }
  .licenta dd { margin: 0; font-weight: 600; }
  .licenta .cod { letter-spacing: 0.04em; font-variant-numeric: tabular-nums; }
  .scoate { margin-top: 12px; }
  .confirma { margin-top: 12px; padding: 12px; border-radius: 10px; box-shadow: inset 0 0 0 1px var(--linie); }
  .confirma p { margin: 0 0 10px; color: var(--text-2); }
  .confirma .rau { color: var(--rau); font-weight: 600; }
  .pericol { background: color-mix(in srgb, var(--alarma) 80%, transparent); color: #fff; }
  .bine { color: var(--bine); }
  .rau { color: var(--rau); }
  label { display: block; margin-top: 12px; color: var(--text-2); }
  select, input { width: 100%; margin-top: 4px; padding: 8px; border: 1px solid var(--linie); border-radius: 8px; background: var(--fund); color: var(--text); font: inherit; }
  .rand { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .buton { padding: 8px 12px; border-radius: 8px; background: var(--panou-2); font-weight: 600; }
  .buton:hover:not(:disabled) { background: var(--linie); }
  .buton:disabled { opacity: 0.5; cursor: default; }
  .buton[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--accent); }

  .test { display: flex; flex-direction: column; min-height: 0; }
  .file { display: flex; gap: 4px; margin-bottom: 10px; }
  .file button { padding: 8px 14px; border-radius: 8px; color: var(--text-2); font-size: 16px; font-weight: 650; }
  .file button:hover { background: var(--panou-2); }
  .file button[aria-pressed='true'] { background: var(--panou-2); color: var(--text); box-shadow: inset 0 -2px 0 var(--accent); }
  .logo { display: block; max-height: 60px; max-width: 100%; margin: 8px 0 10px; object-fit: contain; }
  .fisier { position: relative; display: inline-block; margin: 0; color: var(--text); cursor: pointer; }
  .fisier input { position: absolute; inset: 0; width: 100%; margin: 0; opacity: 0; cursor: pointer; }
  .lucru { flex: 1; min-height: 0; display: grid; grid-template-columns: 250px minmax(0, 1fr); gap: 20px; margin-top: 12px; }
  .canale { overflow-y: auto; scrollbar-width: thin; }
  .canale button { display: flex; align-items: center; gap: 10px; width: 100%; padding: 7px 10px; border-radius: 8px; text-align: left; }
  .canale button:hover { background: var(--panou-2); }
  .canale button[aria-pressed='true'] { background: var(--panou-2); box-shadow: inset 0 0 0 2px var(--accent); }
  .canale b { width: 20px; text-align: right; color: var(--text-2); font-variant-numeric: tabular-nums; }
  .canale span { flex: 1; }
  .canale small { color: var(--text-2); }
  .detaliu { overflow-y: auto; padding: 2px 8px 2px 2px; scrollbar-width: thin; }
  .valori { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
  .valori .buton { display: flex; align-items: center; gap: 8px; font-weight: 500; }
  .valori i { width: 16px; height: 16px; border-radius: 50%; box-shadow: inset 0 0 0 1px #0004; }
  .corect::after { content: '✓'; color: var(--bine); font-weight: 700; }
  .gresit::after { content: '✗'; color: var(--rau); font-weight: 700; }
  .intrebare { margin-top: 16px; }
  .intrebare p { margin-bottom: 8px; font-weight: 600; }
  .intrebare input { flex: 1; min-width: 220px; margin: 0; }
  .jos { margin-top: 12px; }
  .trimisa { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; align-items: end; gap: 6px; }
  .trimisa .buton { width: 34px; padding: 6px 0; font-size: 16px; }
  .gobo-gasite { margin-top: 14px; padding: 12px 14px; border-radius: 10px; box-shadow: inset 0 0 0 1px var(--linie); }
  .gobo-gasite h3 span { margin-left: 8px; color: var(--text-2); font-weight: 500; font-size: 13px; }
  .gobo-gasite h3 b { color: var(--text); }
  .gobo-gasite ul { list-style: none; margin: 10px 0 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .gobo-gasite li { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 8px; }
  .gobo-gasite li input { margin: 0; }
  .calibrare { margin-top: 16px; padding-top: 14px; border-top: 1px solid var(--linie); }
  .calibrare h3 span { margin-left: 8px; color: var(--text-2); font-weight: 500; font-size: 13px; }
  .nuante { display: flex; flex-wrap: wrap; gap: 8px; margin: 10px 0 12px; }
  .nuanta { display: flex; align-items: center; border-radius: 8px; background: var(--panou-2); }
  .nuanta .buton { display: flex; align-items: center; gap: 8px; background: none; font-weight: 500; }
  .nuanta i { width: 16px; height: 16px; border-radius: 50%; box-shadow: inset 0 0 0 1px #0004; }
  .nuanta small { color: var(--text-2); font-variant-numeric: tabular-nums; }
  .nuanta.gasita { box-shadow: inset 0 0 0 2px var(--bine); }
  .nuanta.gasita small { color: var(--bine); font-weight: 700; }
  .nuanta.lipsa { opacity: 0.55; }
  .nuanta.lipsa .buton { text-decoration: line-through; }
  .x { padding: 6px 10px 6px 4px; color: var(--text-2); font-size: 16px; }
  .x:hover, .x[aria-pressed='true'] { color: var(--rau); }
  .principal { background: var(--accent) !important; color: var(--pe-accent); }
</style>
