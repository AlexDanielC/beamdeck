<script lang="ts">
  // Bara de sus: starea cutiei, paginile, Blackout (mereu la vedere) și uneltele mici: simulator, temă, ajutor.
  import logoDeschis from './logo/compact-deschis.svg'
  import logoInchis from './logo/compact-inchis.svg'
  import { textCutie, type StareCutie } from './motor'
  import { logoFirma } from './logoFirma.svelte'

  type Pagina = 'lumini' | 'eveniment' | 'aparate'
  let { demo, cutie, stins, pagina, alegePagina, stinge, ecran, comutaEcran, simulator = $bindable(), tema = $bindable(), ajutor = $bindable() }: {
    /** Fără licență: doar simulatorul. */
    demo: boolean
    cutie: StareCutie; stins: boolean; pagina: Pagina
    alegePagina: (p: Pagina) => void
    stinge: () => void
    simulator: boolean; tema: string; ajutor: boolean
    /** Fereastra e pe tot ecranul (F11). */
    ecran: boolean; comutaEcran: () => void
  } = $props()

  const PAGINI: { p: Pagina; nume: string; desen: string; ajutor: string }[] = [
    { p: 'lumini', nume: 'Control live', ajutor: 'Momentele, mișcările, culorile și efectele, în timpul evenimentului',
      desen: 'M6 4v5M6 13v7M12 4v2M12 10v10M18 4v10M18 18v2M4 11h4M10 8h4M16 16h4' },
    { p: 'eveniment', nume: 'Setup eveniment', ajutor: 'Câte beam-uri sunt azi, cum sunt montate și unde au voie să bată',
      desen: 'M3 4h18M3 7h18M5 4v16M19 4v16M9 7v2M15 7v2M7.5 9h3v3.5h-3zM13.5 9h3v3.5h-3z' },
    { p: 'aparate', nume: 'DMX și teste', ajutor: 'Cutia DMX, lămpile și testul pe fiecare beam',
      desen: 'M12 3a9 9 0 1 1 0 18a9 9 0 1 1 0-18M10.5 3.2V5h3V3.2M8 10.5h.01M16 10.5h.01M12 8.5h.01M9.5 15h.01M14.5 15h.01' },
  ]

  /** Cutia, pe scurt: bulina spune totul dintr-o privire. */
  const stareCutie = $derived(
    demo ? { fel: 'demo', text: 'MOD DEMO (fără DMX)', detaliu: '' }
    : cutie.fel === 'conectata' ? { fel: 'bine', text: 'DMX conectat', detaliu: '' }
    : cutie.fel === 'lipsa' ? { fel: 'lipsa', text: 'Fără cutie DMX', detaliu: 'doar simulator' }
    : cutie.fel === '' ? { fel: 'caut', text: 'Caut cutia DMX', detaliu: '' }
    : { fel: 'rau', text: textCutie(cutie), detaliu: '' },
  )
</script>

<header>
  <div class="stanga">
  <h1><img src={tema === 'deschisa' ? logoDeschis : logoInchis} alt="BeamDeck" /></h1>
  {#if logoFirma.src}<img class="firma" src={logoFirma.src} alt="Logo-ul firmei" />{/if}
  <p class="cutie {stareCutie.fel}" role="status"
    title={demo ? 'Fără licență: totul merge în simulator, dar spre lumini nu iese nimic' : cutie.fel === 'lipsa' ? 'Cutia DMX nu e conectată: luminile merg doar în simulator' : textCutie(cutie)}>
    <i></i><b>{stareCutie.text}</b>{#if stareCutie.detaliu}<span>· {stareCutie.detaliu}</span>{/if}
  </p>
  </div>

  <nav aria-label="Pagini">
    {#each PAGINI as { p, nume, desen, ajutor: despre } (p)}
      <button data-ghid="nav-{p}" title={despre} aria-current={pagina === p ? 'page' : undefined} onclick={() => alegePagina(p)}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={desen} /></svg>{nume}
      </button>
    {/each}
  </nav>

  <div class="dreapta">
  <button class="blackout" data-ghid="blackout" aria-pressed={stins} onclick={stinge}
    title={stins ? 'Beam-urile se întorc unde erau și se aprind' : 'Stinge tot, pune mișcările pe pauză și lasă beam-urile drepte'}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v8M6.4 6.6a8 8 0 1 0 11.2 0" /></svg>
    {stins ? 'Aprinde la loc' : 'Blackout'}
  </button>

  <div class="unelte">
    <button class="icon" aria-pressed={ecran} data-ghid="ecran" onclick={() => comutaEcran()}
      title={ecran ? 'Ieși din ecranul complet (F11 sau Esc)' : 'Ecran complet, fără bara Windows (F11)'}
      aria-label={ecran ? 'Ieși din ecranul complet' : 'Ecran complet'}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        {#if ecran}<path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5" />{:else}<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" />{/if}
      </svg>
    </button>
    <button class="icon cu-text" aria-pressed={simulator} style:visibility={pagina === 'aparate' ? 'hidden' : undefined}
      title={simulator ? 'Ascunde simulatorul (pentru laptopurile slabe)' : 'Arată simulatorul'}
      aria-label={simulator ? 'Ascunde simulatorul' : 'Arată simulatorul'} data-ghid="simulator" onclick={() => (simulator = !simulator)}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5l8-4.5M12 12v9" />
        {#if !simulator}<path class="taiat" d="M3 3l18 18" />{/if}
      </svg>
      <span>Simulator</span>
    </button>
    <button class="tema" role="switch" aria-checked={tema === 'deschisa'} aria-label="Temă deschisă"
      title={tema === 'intunecata' ? 'Trece pe tema deschisă' : 'Trece pe tema întunecată'}
      onclick={() => (tema = tema === 'intunecata' ? 'deschisa' : 'intunecata')}>
      <svg class="luna" viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z" /></svg>
      <svg class="soare" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 8a4 4 0 1 1 0 8a4 4 0 1 1 0-8M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" /></svg>
      <span class="buton-tema"></span>
    </button>
    <button class="ajutor" aria-pressed={ajutor} title="Întrebări scurte despre program" onclick={() => (ajutor = !ajutor)}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 1 1 0 18a9 9 0 1 1 0-18M9.5 9.5a2.5 2.5 0 1 1 3.4 2.3c-.6.3-.9.8-.9 1.4v.5M12 16.8h.01" /></svg>
      Ajutor
    </button>
  </div>
  </div>
</header>

<style>
  /* Meniul la mijloc; în stânga numele și cutia, în dreapta Blackout și uneltele. */
  header { display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr); align-items: center; gap: 16px; height: 62px; padding: 0 16px; }
  .stanga, .dreapta { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .stanga > :not(.cutie), .dreapta > * { flex: none; }
  .dreapta { justify-self: end; }
  h1 { display: flex; }
  h1 img { display: block; height: 26px; width: auto; }
  .firma { display: block; height: 30px; max-width: 150px; object-fit: contain; padding-left: 12px; border-left: 1px solid var(--linie); }
  svg { display: block; width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }

  /* Starea cutiei, ca o etichetă cu bulină. */
  .cutie { display: flex; align-items: center; gap: 7px; min-width: 0; padding: 6px 12px 6px 10px; border-radius: 999px; background: var(--panou); font-size: 13px; white-space: nowrap; color: var(--text-2); }
  .cutie b { font-weight: 600; color: var(--text); }
  .cutie span { overflow: hidden; text-overflow: ellipsis; }
  .cutie i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--text-2); }
  .cutie.bine i { background: var(--bine); box-shadow: 0 0 0 3px color-mix(in srgb, var(--bine) 25%, transparent); }
  .cutie.lipsa i { background: #e0a33a; }
  .cutie.caut i { background: #e0a33a; animation: clipeste 1.2s ease-in-out infinite; }
  .cutie.rau i { background: var(--rau); box-shadow: 0 0 0 3px color-mix(in srgb, var(--rau) 25%, transparent); }
  .cutie.rau b { color: var(--rau); }
  .cutie.demo { background: color-mix(in srgb, var(--accent) 16%, var(--panou)); }
  .cutie.demo i { background: var(--accent); }
  .cutie.demo b { letter-spacing: 0.02em; }
  @keyframes clipeste { 50% { opacity: 0.25; } }

  /* Paginile: un singur bloc, cu pagina deschisă ridicată. */
  nav { display: flex; gap: 2px; padding: 4px; border-radius: 13px; background: var(--panou); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--linie) 60%, transparent); }
  nav button { display: flex; align-items: center; gap: 8px; height: 36px; padding: 0 14px 0 12px; border-radius: 9px; font-weight: 600; color: var(--text-2); transition: background 0.12s, color 0.12s; }
  nav button:hover { color: var(--text); }
  nav button[aria-current] { background: var(--panou-2); color: var(--text); box-shadow: 0 1px 2px #0003, inset 0 0 0 1px color-mix(in srgb, var(--linie) 70%, transparent); }
  nav button[aria-current] svg { color: var(--accent); }

  /* Blackout: mereu evidențiat, roșu închis; apăsat, roșu plin și pulsând. */
  .blackout {
    display: flex; align-items: center; justify-content: center; gap: 9px; width: 196px; height: 44px; border-radius: 12px;
    background: color-mix(in srgb, var(--alarma) 16%, var(--panou)); color: color-mix(in srgb, var(--alarma) 45%, var(--text));
    box-shadow: inset 0 0 0 1.5px color-mix(in srgb, var(--alarma) 75%, transparent);
    font-size: 15px; font-weight: 750; letter-spacing: 0.08em; text-transform: uppercase; transition: background 0.12s;
  }
  .blackout svg { width: 20px; height: 20px; stroke-width: 2.4; color: var(--alarma); }
  .blackout:hover { background: color-mix(in srgb, var(--alarma) 28%, var(--panou)); }
  .blackout[aria-pressed='true'] { background: var(--alarma); color: #fff; letter-spacing: 0.03em; animation: puls 1.6s ease-in-out infinite; }
  .blackout[aria-pressed='true'] svg { color: #fff; }
  @keyframes puls {
    0%, 100% { box-shadow: 0 0 0 0 color-mix(in srgb, var(--alarma) 55%, transparent); }
    50% { box-shadow: 0 0 0 7px color-mix(in srgb, var(--alarma) 0%, transparent); }
  }

  /* Uneltele mici, despărțite de restul printr-o linie. */
  .unelte { display: flex; align-items: center; gap: 6px; padding-left: 12px; border-left: 1px solid var(--linie); }
  .icon, .ajutor { display: flex; align-items: center; justify-content: center; height: 36px; border-radius: 10px; color: var(--text-2); transition: background 0.12s, color 0.12s; }
  .icon { width: 38px; }
  .icon:hover, .ajutor:hover { background: var(--panou); color: var(--text); }
  .icon[aria-pressed='true'] { color: var(--text); }
  .icon .taiat { stroke-width: 2; }
  /* Butonul simulatorului are și numele scris, discret, ca să se găsească ușor. */
  .icon.cu-text { width: auto; gap: 6px; padding: 0 10px 0 8px; font-size: 13px; font-weight: 500; }
  .ajutor { gap: 7px; padding: 0 12px 0 10px; font-weight: 600; }
  .ajutor[aria-pressed='true'] { background: var(--panou); color: var(--text); }

  /* Tema: un comutator mic, cu luna și soarele; butonul rotund stă pe cea aleasă. */
  .tema { position: relative; width: 62px; height: 32px; border-radius: 16px; background: var(--panou); box-shadow: inset 0 0 0 1px var(--linie); color: var(--text-2); }
  .tema svg { position: absolute; top: 8px; width: 16px; height: 16px; z-index: 1; transition: color 0.15s; }
  .luna { left: 8px; }
  .soare { right: 8px; }
  .tema[aria-checked='false'] .luna, .tema[aria-checked='true'] .soare { color: var(--pe-accent); }
  .buton-tema { position: absolute; top: 3px; left: 3px; width: 26px; height: 26px; border-radius: 50%; background: var(--accent); transition: translate 0.18s ease; }
  .tema[aria-checked='true'] .buton-tema { translate: 30px; }
  .tema:hover { box-shadow: inset 0 0 0 1px var(--sant); }

  /* Pe laptopurile cu ecran îngust (1366 px), totul se strânge puțin ca meniul să nu atingă Blackout. */
  @media (max-width: 1640px) {
    header { gap: 10px; padding: 0 12px; }
    nav button { padding: 0 9px 0 8px; gap: 6px; }
    .blackout { width: 146px; }
    .icon.cu-text { padding: 0 8px 0 6px; gap: 4px; }
    .unelte { gap: 2px; padding-left: 8px; }
    .ajutor { padding: 0 8px; }
  }
  /* Fereastra pornește la 1280: se ascund întâi detaliile cutiei, apoi desenele din meniu. Eticheta Simulator rămâne. */
  @media (max-width: 1380px) {
    .cutie span { display: none; }
    .blackout { width: 132px; }
  }
  @media (max-width: 1320px) {
    /* Meniul nu mai stă fix la mijloc: se scurtează partea din stânga, nu se suprapune nimic. */
    header { grid-template-columns: minmax(0, 1fr) auto auto; }
  }
  @media (max-width: 1180px) {
    nav button svg { display: none; }
    nav button { padding: 0 10px; }
  }
</style>
