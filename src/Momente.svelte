<script lang="ts">
  // Momentele: un clic (sau tasta 1–9) schimbă tot. „Salvează în moment” pune ce e acum pe lumini.
  import { tick } from 'svelte'
  import { numeMiscare } from './miscari'
  import type { Moment, Profil } from './motor'

  let { profil, momente, activ, alege, salveaza, redenumeste }: {
    profil: Profil; momente: Moment[]; activ: number | null
    alege: (i: number) => void
    /** Unde: un moment existent sau `null` pentru unul nou. */
    salveaza: (unde: number | null) => Promise<number | null>
    redenumeste: (i: number, nume: string) => void
  } = $props()

  const MAX = 12
  let salvez = $state(false)
  /** Momentul al cărui nume se scrie acum. */
  let numesc = $state<number | null>(null)
  let camp = $state<HTMLInputElement>()
  /** Ce se scrie, separat de stare: nu se pierde când starea vine din nou de la motor. */
  let text = $state('')

  /** Culorile unui moment, ca bucăți de culoare: jocul de culori sau culoarea simplă. */
  function culori(m: Moment): string[] {
    const c = profil.culori
    if (!m.culori.pornit) return [c[m.aspect.culoare]?.hex ?? '#fff']
    if (m.culori.fel === 'roata') return ['#ff1a1a', '#ffe21a', '#12c93a', '#1ae8ff', '#2f7bff', '#ff1ad9']
    if (m.culori.pe_jumatati) return m.culori.jumatati.flatMap((k) => [c[k]?.hex, c[k + 1]?.hex].filter((x): x is string => !!x))
    return m.culori.culori.map((k) => c[k]?.hex ?? '#fff')
  }
  const fundal = (h: string[]) => `linear-gradient(90deg, ${h.map((x, i) => `${x} ${(i / h.length) * 100}% ${((i + 1) / h.length) * 100}%`).join(', ')})`

  async function apasa(i: number | null) {
    if (!salvez) { if (i !== null) alege(i); return }
    const unde = await salveaza(i)
    salvez = false
    if (unde !== null) await numeste(unde)
  }
  async function numeste(i: number) {
    numesc = i
    text = momente[i]?.nume ?? ''
    await tick()
    camp?.focus()
    camp?.select()
  }
  function gata(e: FocusEvent | KeyboardEvent) {
    if (numesc === null) return
    const i = numesc
    numesc = null
    if (e instanceof KeyboardEvent && e.key === 'Escape') return
    const nume = text.trim()
    if (nume && nume !== momente[i]?.nume) redenumeste(i, nume)
  }
</script>

<div class="momente" class:salvez>
  {#each momente as m, i (i)}
    <div class="loc">
      {#if numesc === i}
        <input bind:this={camp} class="nume-nou" bind:value={text} maxlength="30" aria-label="Numele momentului"
          onblur={gata} onkeydown={(e) => { if (e.key === 'Enter' || e.key === 'Escape') gata(e) }} />
      {:else}
        <button class="moment" aria-pressed={!salvez && activ === i} onclick={() => apasa(i)}>
          {#if i < 9}<kbd>{i + 1}</kbd>{/if}
          <b>{m.nume}</b>
          <small>{salvez ? 'Salvează aici' : numeMiscare(m.miscare)}</small>
          <span class="culori" style:background={fundal(culori(m))}></span>
        </button>
        {#if salvez}
          <button class="redenumeste" title="Schimbă numele" aria-label="Schimbă numele lui {m.nume}" onclick={() => { salvez = false; numeste(i) }}>
            <svg viewBox="0 0 24 24"><path d="M4 20h4L19 9l-4-4L4 16zM14 6l4 4" /></svg>
          </button>
        {/if}
      {/if}
    </div>
  {/each}
  {#if salvez && momente.length < MAX}
    <div class="loc"><button class="moment nou" onclick={() => apasa(null)}><b>+ Moment nou</b><small>din ce e acum pe lumini</small></button></div>
  {/if}
</div>
<div class="jos">
  <button class="buton" aria-pressed={salvez} onclick={() => (salvez = !salvez)}>{salvez ? 'Renunță' : 'Salvează în moment'}</button>
  <span>{salvez
    ? 'Alege momentul în care pui ce e acum pe lumini: mișcarea, culorile, jocurile și fasciculul. Direcția nu intră.'
    : 'Tastele 1–9 pornesc momentele. Lăsat singur 10 minute, variază încet mișcarea, în același moment.'}</span>
</div>

<style>
  .momente { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 6px; }
  .loc { position: relative; min-width: 0; }
  .moment {
    display: grid; grid-template-columns: 1fr auto; align-content: start; gap: 2px 8px; width: 100%; min-height: 62px;
    padding: 7px 10px 9px; border-radius: 10px; background: var(--panou-2); text-align: left;
  }
  .moment:hover { background: var(--linie); }
  .moment[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--accent); }
  .moment b { grid-column: 1; grid-row: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; }
  .moment small { grid-column: 1 / -1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text-2); }
  kbd { grid-column: 2; grid-row: 1; align-self: start; padding: 0 6px; border: 1px solid currentColor; border-radius: 5px; font: inherit; font-size: 11px; opacity: 0.6; }
  .culori { grid-column: 1 / -1; height: 5px; margin-top: 3px; border-radius: 3px; }
  .salvez .moment { box-shadow: inset 0 0 0 1px var(--accent); }
  .salvez .moment small { color: var(--accent); font-weight: 600; }
  .nou { border: 1px dashed var(--accent); background: none; }
  .redenumeste { position: absolute; top: 5px; right: 5px; padding: 4px; border-radius: 6px; background: var(--panou); color: var(--text-2); }
  .redenumeste:hover { color: var(--text); }
  .redenumeste svg { display: block; width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linejoin: round; }
  .nume-nou { width: 100%; min-height: 62px; padding: 0 10px; border: 2px solid var(--accent); border-radius: 10px; background: var(--fund); color: var(--text); font: inherit; font-size: 15px; font-weight: 700; }
  .jos { display: flex; align-items: center; gap: 12px; min-height: 34px; margin-top: auto; color: var(--text-2); }
  .buton { flex: none; padding: 6px 14px; border-radius: 8px; background: var(--panou-2); color: var(--text); font-weight: 600; }
  .buton:hover { background: var(--linie); }
  .buton[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
</style>
