<script lang="ts">
  // Buton care merge doar cât e ținut apăsat, cu mouse-ul sau cu tasta lui (aceleași taste ca în LumiDMX).
  let { nume, tasta, eticheta, apasat, pune, ghid }: {
    nume: string
    /** Numele tastei, ca în KeyboardEvent.key: ' ', 'Shift', 'Control'. */
    tasta: string
    /** Cum scrie pe buton. */
    eticheta: string
    apasat: boolean; pune: (da: boolean) => void
    /** Reperul pentru Ajutor. */
    ghid?: string
  } = $props()
  const aMea = (e: KeyboardEvent) => e.key === tasta
  // Tastele nu au voie să ajungă la câmpurile de text sau să apese butonul care are focusul.
  const inText = (e: KeyboardEvent) => e.target instanceof HTMLInputElement && e.target.type !== 'range' && e.target.type !== 'checkbox'
  function jos(e: KeyboardEvent) {
    if (!aMea(e) || inText(e)) return
    if (tasta === ' ') e.preventDefault()
    if (!e.repeat) pune(true)
  }
  function sus(e: KeyboardEvent) {
    if (!aMea(e)) return
    if (tasta === ' ') e.preventDefault()
    pune(false)
  }
</script>

<svelte:window onkeydown={jos} onkeyup={sus} />

<button class:apasat title="Ține apăsat" data-ghid={ghid} onpointerdown={(e) => { if (e.button === 0) { e.currentTarget.setPointerCapture(e.pointerId); pune(true) } }}
  onlostpointercapture={() => pune(false)} onkeydown={(e) => { if (e.key === 'Enter') e.preventDefault() }}>
  {nume}<kbd>{eticheta}</kbd>
</button>

<style>
  button { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 6px; border-radius: 12px; background: var(--panou-2); font-weight: 650; font-size: 15px; line-height: 1.1; touch-action: none; }
  button:hover { background: var(--linie); }
  .apasat, .apasat:hover { background: var(--accent); color: var(--pe-accent); }
  kbd { padding: 1px 7px; border-radius: 5px; border: 1px solid currentColor; font: inherit; font-size: 11px; font-weight: 600; opacity: 0.7; }
</style>
