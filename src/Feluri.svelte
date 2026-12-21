<script lang="ts" generics="T extends string">
  // Un rând de butoane, cu desen sau doar cu nume: primul oprește (dacă există), celelalte pornesc.
  let { eticheta, oprit, ales, feluri, alege, coloane = 0, compact = false }: {
    eticheta: string; oprit?: string; ales: T | null
    feluri: { fel: T; nume: string; desen?: string }[]; alege: (f: T | null) => void
    /** Câte butoane pe rând; 0 = toate pe un singur rând. */
    coloane?: number
    /** Desenul lângă nume, nu deasupra, ca să încapă două rânduri. */
    compact?: boolean
  } = $props()
  const cate = $derived(coloane || feluri.length + (oprit ? 1 : 0))
</script>

<div class="feluri" class:compact class:latime={!coloane} role="group" aria-label={eticheta} style:--n={cate}>
  {#if oprit}
    <button aria-pressed={ales === null} onclick={() => alege(null)}>
      <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="2.5" /></svg><span>{oprit}</span>
    </button>
  {/if}
  {#each feluri as f (f.fel)}
    <button aria-pressed={ales === f.fel} onclick={() => alege(f.fel)} title={f.nume}>
      {#if f.desen}<svg viewBox="0 0 24 24"><path d={f.desen} /></svg>{/if}<span>{f.nume}</span>
    </button>
  {/each}
</div>

<style>
  .feluri { display: grid; grid-template-columns: repeat(var(--n), minmax(0, 1fr)); gap: 4px; }
  .latime { grid-template-columns: repeat(var(--n), auto); }
  button { display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 5px 4px; border-radius: 8px; font-size: 13px; font-weight: 600; color: var(--text-2); white-space: nowrap; min-width: 0; }
  .compact { grid-template-columns: repeat(var(--n), minmax(min-content, 1fr)); }
  .compact button { flex-direction: row; justify-content: flex-start; gap: 7px; padding: 4px 8px; }
  span { overflow: hidden; text-overflow: ellipsis; }
  button:hover { background: var(--panou-2); color: var(--text); }
  button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  svg { flex: none; width: 24px; height: 24px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .compact svg { width: 20px; height: 20px; }
  circle { fill: currentColor; }
</style>
