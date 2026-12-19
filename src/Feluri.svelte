<script lang="ts" generics="T extends string">
  // Un rând de butoane cu desen: primul oprește, celelalte pornesc un joc sau o mișcare.
  let { eticheta, oprit, ales, feluri, alege }: {
    eticheta: string; oprit: string; ales: T | null
    feluri: { fel: T; nume: string; desen: string }[]; alege: (f: T | null) => void
  } = $props()
</script>

<div class="feluri" role="group" aria-label={eticheta} style:--n={feluri.length + 1}>
  <button aria-pressed={ales === null} onclick={() => alege(null)}>
    <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="2.5" /></svg>{oprit}
  </button>
  {#each feluri as f (f.fel)}
    <button aria-pressed={ales === f.fel} onclick={() => alege(f.fel)}>
      <svg viewBox="0 0 24 24"><path d={f.desen} /></svg>{f.nume}
    </button>
  {/each}
</div>

<style>
  .feluri { display: grid; grid-template-columns: repeat(var(--n), auto); gap: 4px; }
  button { display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 5px 4px; border-radius: 8px; font-size: 13px; font-weight: 600; color: var(--text-2); white-space: nowrap; }
  button:hover { background: var(--panou-2); }
  button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  svg { width: 24px; height: 24px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  circle { fill: currentColor; }
</style>
