<script lang="ts">
  // Strobo, strobo alb, blitz: cu tasta merge doar cât o ții (aceleași taste ca în LumiDMX);
  // cu clic rămâne pornit până la al doilea clic.
  let { nume, tasta, eticheta, apasat, fixat, pune, comuta, ghid, ignora }: {
    nume: string
    /** Numele tastei, ca în KeyboardEvent.key: ' ', 'Shift', 'Control'. */
    tasta: string
    /** Cum scrie pe buton. */
    eticheta: string
    /** Tasta e ținută acum. */
    apasat: boolean
    /** Pornit cu clic. */
    fixat: boolean
    pune: (da: boolean) => void
    comuta: () => void
    /** Reperul pentru Ajutor. */
    ghid?: string
    /** Tasta nu pornește efectul acum (de exemplu Alt pe Direcție, unde mută punctul liber). */
    ignora?: () => boolean
  } = $props()
  // Literele merg și cu Shift ținut (strobo alb).
  const aMea = (e: KeyboardEvent) => e.key.toLowerCase() === tasta.toLowerCase()
  // Tastele nu au voie să ajungă la câmpurile de text sau să apese butonul care are focusul.
  const inText = (e: KeyboardEvent) => e.target instanceof HTMLInputElement && e.target.type !== 'range' && e.target.type !== 'checkbox'
  function jos(e: KeyboardEvent) {
    if (!aMea(e) || inText(e) || (tasta.length === 1 && (e.ctrlKey || e.altKey || e.metaKey))) return
    // Alt singur ar deschide meniul ferestrei din Windows.
    if (tasta === ' ' || tasta === 'Alt') e.preventDefault()
    if (ignora?.()) return
    if (!e.repeat) pune(true)
  }
  function sus(e: KeyboardEvent) {
    if (!aMea(e)) return
    if (tasta === ' ' || tasta === 'Alt') e.preventDefault()
    pune(false)
  }
</script>

<svelte:window onkeydown={jos} onkeyup={sus} onblur={() => pune(false)} />

<button class:apasat class:fixat aria-pressed={fixat} data-ghid={ghid}
  title={fixat ? 'Pornit: clic din nou ca să-l oprești' : `Clic: rămâne pornit · ${eticheta}: merge cât ții tasta`}
  onclick={(e) => { if (e.detail !== 0) comuta() }} onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') e.preventDefault() }}>
  {nume}<kbd>{eticheta}</kbd>
</button>

<style>
  button { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 6px; border-radius: 12px; background: var(--panou-2); font-weight: 650; font-size: 15px; line-height: 1.1; touch-action: none; }
  button:hover { background: var(--linie); }
  .apasat, .apasat:hover, .fixat, .fixat:hover { background: var(--accent); color: var(--pe-accent); }
  /* Pornit cu clic: pulsează, ca să se vadă de departe că merge singur. */
  .fixat { animation: pulsa 0.9s ease-in-out infinite; }
  @keyframes pulsa { 50% { box-shadow: 0 0 0 4px color-mix(in srgb, var(--accent) 45%, transparent); } }
  kbd { padding: 1px 7px; border-radius: 5px; border: 1px solid currentColor; font: inherit; font-size: 11px; font-weight: 600; opacity: 0.7; }
</style>
