<script lang="ts">
  // Panoul „Ajutor”: întrebări scurte. Un clic închide panoul și arată pe ecran butonul despre care e vorba.
  import { GHID, type Intrebare } from './ghid'

  let { inchide, arata }: { inchide: () => void; arata: (i: Intrebare) => void } = $props()
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') inchide() }} />

<div class="ajutor" role="region" aria-label="Ajutor">
  <div class="cap">
    <h2>Ajutor</h2>
    <button class="inchide" aria-label="Închide ajutorul" onclick={inchide}>
      <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18" /></svg>
    </button>
  </div>
  <p class="indemn">Alege o întrebare: îți arăt pe ecran unde e.</p>
  {#each GHID as { grup, intrebari } (grup)}
    <h3>{grup}</h3>
    {#each intrebari as i (i.intrebare)}
      <button class="intrebare" onclick={() => arata(i)}>{i.intrebare}</button>
    {/each}
  {/each}
</div>

<style>
  .ajutor {
    position: fixed; z-index: 20; top: 58px; right: 12px; bottom: 12px; width: 340px; overflow-y: auto;
    padding: 12px 12px 16px; border-radius: 12px; background: var(--panou); box-shadow: 0 0 0 1px var(--linie), 0 12px 40px #0008;
    scrollbar-width: thin; scrollbar-color: var(--linie) transparent;
  }
  .cap { display: flex; align-items: center; justify-content: space-between; padding: 0 4px; }
  h2 { font-size: 16px; font-weight: 650; }
  .indemn { margin: 2px 4px 6px; color: var(--text-2); }
  h3 { margin: 12px 4px 4px; font-size: 13px; font-weight: 600; color: var(--text-2); text-transform: uppercase; letter-spacing: 0.04em; }
  .intrebare { display: block; width: 100%; padding: 8px 10px; border-radius: 8px; text-align: left; font-weight: 500; }
  .intrebare:hover { background: var(--panou-2); }
  .inchide { padding: 6px; border-radius: 8px; color: var(--text-2); }
  .inchide:hover { background: var(--panou-2); color: var(--text); }
  .inchide svg { display: block; width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
</style>
