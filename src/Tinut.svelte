<script lang="ts">
  // Buton care merge doar cât e ținut apăsat, cu mouse-ul sau cu tasta lui.
  let { nume, tasta, apasat, pune }: { nume: string; tasta: string; apasat: boolean; pune: (da: boolean) => void } = $props()
  const aMea = (e: KeyboardEvent) => e.key.toLowerCase() === tasta
</script>

<svelte:window onkeydown={(e) => { if (aMea(e) && !e.repeat && !e.ctrlKey && !e.altKey && !e.metaKey) pune(true) }}
  onkeyup={(e) => { if (aMea(e)) pune(false) }} />

<button class:apasat title="Ține apăsat" onpointerdown={(e) => { if (e.button === 0) { e.currentTarget.setPointerCapture(e.pointerId); pune(true) } }}
  onlostpointercapture={() => pune(false)}>
  {nume}<small>tasta {tasta.toUpperCase()}</small>
</button>

<style>
  button { padding: 8px; border-radius: 12px; background: var(--panou-2); font-weight: 650; font-size: 16px; touch-action: none; }
  button:hover { background: var(--linie); }
  .apasat, .apasat:hover { background: var(--accent); color: var(--pe-accent); }
  small { display: block; font-size: 12px; font-weight: 400; opacity: 0.7; }
</style>
