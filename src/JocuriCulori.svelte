<script lang="ts">
  // Jocurile de culori: 2–4 culori care se schimbă între ele.
  import Feluri from './Feluri.svelte'
  import Reglaj from './Reglaj.svelte'
  import type { JocCulori, Profil } from './motor'

  let { profil, joc, pune }: { profil: Profil; joc: JocCulori; pune: (j: JocCulori) => void } = $props()

  const FELURI: { fel: JocCulori['fel']; nume: string; desen: string }[] = [
    { fel: 'toate', nume: 'Toate odată', desen: 'M4 7v10M9.3 7v10M14.7 7v10M20 7v10' },
    { fel: 'alternativ', nume: 'Alternativ', desen: 'M4 4v8M9.3 12v8M14.7 4v8M20 12v8' },
    { fel: 'alearga', nume: 'Aleargă', desen: 'M3 17l5-5l-5-5M10 17l5-5l-5-5M17 17l5-5l-5-5' },
  ]
  function alege(i: number) {
    const are = joc.culori.includes(i)
    // Rămân mereu între 2 și 4 culori; a cincea o înlocuiește pe ultima.
    if (are && joc.culori.length <= 2) return
    pune({ ...joc, culori: are ? joc.culori.filter((x) => x !== i) : [...joc.culori.slice(0, 3), i] })
  }
</script>

<Feluri eticheta="Joc de culori" oprit="Fără joc" feluri={FELURI} ales={joc.pornit ? joc.fel : null}
  alege={(fel) => pune(fel ? { ...joc, pornit: true, fel } : { ...joc, pornit: false })} />
<fieldset class="rand" disabled={!joc.pornit}>
  <div>
    <span class="text">Alege 2–4 culori, în ordine</span>
    <div class="culori">
      {#each profil.culori as c, i (c.nume)}
        <button title={c.nume} aria-label={c.nume} aria-pressed={joc.culori.includes(i)} style:--c={c.hex} onclick={() => alege(i)}>
          {joc.culori.includes(i) ? joc.culori.indexOf(i) + 1 : ''}
        </button>
      {/each}
    </div>
  </div>
  <Reglaj nume="Viteză" valoare={joc.viteza} min={1} max={180} fin arata={(v) => `${Math.round(v)} schimbări/min`}
    schimba={(viteza) => pune({ ...joc, viteza })} />
</fieldset>

<style>
  .rand { display: grid; grid-template-columns: 2fr 1fr; gap: 24px; }
  .text { color: var(--text-2); }
  .culori { display: grid; grid-template-columns: repeat(15, 1fr); gap: 6px; padding: 2px; }
  .culori button { height: 26px; padding: 0; border-radius: 7px; background: var(--c); box-shadow: inset 0 0 0 1px #0003; color: #111; font-weight: 750; }
  .culori button[aria-pressed='true'] { outline: 2px solid var(--accent); outline-offset: 1px; text-shadow: 0 0 4px #fff, 0 0 4px #fff, 0 0 2px #fff; }
</style>
