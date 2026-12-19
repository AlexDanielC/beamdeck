<script lang="ts">
  // Buton care cere apăsare lungă, pentru comenzile care nu trebuie date din greșeală.
  let { nume, secunde = 1.5, gata }: { nume: string; secunde?: number; gata: () => void } = $props()
  let ceas = $state<ReturnType<typeof setTimeout>>()
  const incepe = () => { if (!ceas) ceas = setTimeout(() => { ceas = undefined; gata() }, secunde * 1000) }
  const lasa = () => { clearTimeout(ceas); ceas = undefined }
</script>

<button class:apasat={ceas} style:--t="{secunde}s" onpointerdown={incepe} onpointerup={lasa} onpointerleave={lasa}
  onkeydown={(e) => (e.key === ' ' || e.key === 'Enter') && !e.repeat && incepe()} onkeyup={lasa} onblur={lasa}>
  <span>{nume}</span>
</button>

<style>
  button { position: relative; overflow: hidden; padding: 9px 14px; border-radius: 8px; background: var(--panou-2); font-weight: 600; }
  button::before { content: ''; position: absolute; inset: 0; background: var(--sant); transform: scaleX(0); transform-origin: left; }
  .apasat::before { transform: scaleX(1); transition: transform var(--t) linear; }
  span { position: relative; }
</style>
