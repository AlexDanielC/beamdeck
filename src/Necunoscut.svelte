<script lang="ts">
  // Aparat necunoscut: orice aparat, canal cu canal, fără configurație. Notițele ajung apoi într-o configurație nouă.
  import { onDestroy } from 'svelte'
  import { opresteNecunoscut, puneNecunoscut, salveazaNotite } from './motor'

  let { demo }: { demo: boolean } = $props()

  type Salvat = { nume: string; adresa: number; canale: number; valori: number[]; note: string[] }
  const CHEIE = 'necunoscut'
  const s: Salvat = { nume: '', adresa: 1, canale: 16, valori: [], note: [], ...JSON.parse(localStorage.getItem(CHEIE) ?? '{}') }
  let nume = $state(s.nume)
  let adresa = $state(s.adresa)
  let canale = $state(s.canale)
  let valori = $state<number[]>(s.valori)
  let note = $state<string[]>(s.note)
  let pornit = $state(false)
  let mesaj = $state('')

  const cuprinse = (v: number, min: number, max: number) => Math.min(max, Math.max(min, Math.round(v) || min))
  const lista = $derived(Array.from({ length: canale }, (_, i) => i))

  function pastreaza() {
    localStorage.setItem(CHEIE, JSON.stringify({ nume, adresa, canale, valori, note } satisfies Salvat))
  }
  /** Fiecare canal pornește de la 0 și se schimbă doar când îl miști tu (lampa și resetul nu pleacă singure). */
  const trimise = () => lista.map((i) => valori[i] ?? 0)
  function trimite() { if (pornit) puneNecunoscut(adresa, trimise()) }

  function pornesteOpreste() {
    pornit = !pornit
    if (pornit) puneNecunoscut(adresa, trimise())
    else opresteNecunoscut()
  }
  onDestroy(opresteNecunoscut)

  function puneAdresa(v: number) { adresa = cuprinse(v, 1, 512); canale = Math.min(canale, 513 - adresa); pastreaza(); trimite() }
  function puneCanale(v: number) { canale = cuprinse(v, 1, Math.min(64, 513 - adresa)); pastreaza(); trimite() }
  function pune(i: number, v: number) { valori[i] = cuprinse(v, 0, 255); pastreaza(); trimite() }
  function totulPeZero() { valori = []; pastreaza(); trimite() }

  /** Adaugă în notița canalului valoarea de acum, ca să scrii lângă ea ce face. */
  function noteaza(i: number) {
    const v = valori[i] ?? 0
    const acum = note[i]?.trimEnd() ?? ''
    note[i] = `${acum}${acum ? '\n' : ''}${v} = `
    pastreaza()
    requestAnimationFrame(() => {
      const t = document.getElementById(`nota-${i}`) as HTMLTextAreaElement | null
      t?.focus(); t?.setSelectionRange(t.value.length, t.value.length)
    })
  }

  const text = () => [
    `Aparat: ${nume || '(fără nume)'}`,
    `Adresa: ${adresa}, canale: ${canale}`,
    '',
    ...lista.map((i) => `Canal ${i + 1} (adresa ${adresa + i})${note[i]?.trim() ? `:\n  ${note[i].trim().replace(/\n/g, '\n  ')}` : ': –'}`),
  ].join('\n')
  function arata(t: string) { mesaj = t; setTimeout(() => (mesaj = ''), 8000) }
  async function salveaza() {
    try { arata(`Salvat în ${await salveazaNotite(nume, text())}`) } catch (e) { arata(String(e)) }
  }
  async function copiaza() { await navigator.clipboard.writeText(text()); arata('Notițele s-au copiat.') }
</script>

<div class="necunoscut">
  <p class="doar-dezvoltare"><b>Doar pentru dezvoltare:</b> fila asta servește strict la aflarea canalelor unui aparat nou, ca să se facă o configurație pentru el. Nu are nicio altă utilitate în program și nu se folosește la evenimente.</p>
  <p class="ajutor">Pentru un aparat care nu are încă o configurație: alegi adresa și câte canale are, apoi miști fiecare canal și notezi ce face aparatul. Notițele (cu pozele) le trimiți ca să se facă din ele configurația.</p>
  {#if demo}<p class="ajutor rau">În modul demo spre lumini nu iese nimic. Pentru test e nevoie de licență.</p>{/if}

  <div class="sus">
    <label class="lat">Numele aparatului
      <input value={nume} placeholder="De exemplu: Beam 295 Pro" oninput={(e) => { nume = e.currentTarget.value; pastreaza() }} />
    </label>
    <label>Adresa
      <input type="number" min="1" max="512" value={adresa} onchange={(e) => puneAdresa(e.currentTarget.valueAsNumber)} />
    </label>
    <label>Canale
      <input type="number" min="1" max="64" value={canale} onchange={(e) => puneCanale(e.currentTarget.valueAsNumber)} />
    </label>
    <button class="buton" class:principal={!pornit} aria-pressed={pornit} onclick={pornesteOpreste}>{pornit ? 'Oprește' : 'Pornește'}</button>
  </div>
  <p class="ajutor">{pornit
    ? `Canalele ${adresa}–${adresa + canale - 1} pleacă spre aparat cu valorile de mai jos.`
    : 'Oprit: aparatul primește ce trimite programul de obicei. Toate canalele pornesc de la 0; se schimbă doar cele pe care le miști.'}</p>

  <div class="canale">
    {#each lista as i (i)}
      <div class="canal">
        <span class="nr"><b>{i + 1}</b><small>adr. {adresa + i}</small></span>
        <input type="range" min="0" max="255" value={valori[i] ?? 0} aria-label="Canalul {i + 1}"
          style:--plin="{((valori[i] ?? 0) / 255) * 100}%" oninput={(e) => pune(i, e.currentTarget.valueAsNumber)} />
        <button class="buton mic" aria-label="Cu 1 mai puțin" onclick={() => pune(i, (valori[i] ?? 0) - 1)}>−</button>
        <input class="valoare" type="number" min="0" max="255" value={valori[i] ?? 0} aria-label="Valoarea canalului {i + 1}"
          onchange={(e) => pune(i, e.currentTarget.valueAsNumber)} />
        <button class="buton mic" aria-label="Cu 1 mai mult" onclick={() => pune(i, (valori[i] ?? 0) + 1)}>+</button>
        <button class="buton" title="Scrie valoarea de acum în notiță, ca să notezi ce face" onclick={() => noteaza(i)}>Notează</button>
        <textarea id="nota-{i}" rows="1" placeholder="Ce face? De ex.: 8 = deschis, 64 = gobo 15"
          value={note[i] ?? ''} oninput={(e) => { note[i] = e.currentTarget.value; pastreaza() }}></textarea>
      </div>
    {/each}
  </div>

  <div class="rand jos">
    <button class="buton principal" onclick={salveaza}>Salvează notițele</button>
    <button class="buton" onclick={copiaza}>Copiază notițele</button>
    <button class="buton" onclick={totulPeZero}>Toate canalele pe 0</button>
    <p class="ajutor" role="status">{mesaj}</p>
  </div>
</div>

<style>
  .necunoscut { flex: 1; min-height: 0; display: flex; flex-direction: column; margin-top: 8px; }
  .ajutor { margin: 6px 0; color: var(--text-2); }
  .rau { color: var(--rau); font-weight: 600; }
  .doar-dezvoltare { margin: 0 0 4px; padding: 10px 12px; border-radius: 8px; background: color-mix(in srgb, var(--alarma) 14%, transparent); box-shadow: inset 3px 0 0 var(--alarma); color: var(--text); }
  .sus { display: grid; grid-template-columns: minmax(0, 1fr) 100px 100px auto; align-items: end; gap: 10px; margin-top: 6px; }
  label { color: var(--text-2); }
  input, textarea { margin-top: 4px; padding: 7px 8px; border: 1px solid var(--linie); border-radius: 8px; background: var(--fund); color: var(--text); font: inherit; }
  label input { width: 100%; }
  .buton { padding: 8px 12px; border-radius: 8px; background: var(--panou-2); font-weight: 600; }
  .buton:hover { background: var(--linie); }
  .buton[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--accent); }
  .principal { background: var(--accent) !important; color: var(--pe-accent); }
  .canale { flex: 1; min-height: 0; overflow-y: auto; margin-top: 8px; padding-right: 6px; scrollbar-width: thin; }
  .canal { display: grid; grid-template-columns: 62px minmax(120px, 1fr) 32px 62px 32px auto minmax(180px, 1.3fr); align-items: center; gap: 6px; padding: 5px 0; border-bottom: 1px solid var(--linie); }
  .nr { display: flex; flex-direction: column; line-height: 1.15; }
  .nr small { color: var(--text-2); }
  .mic { padding: 6px 0; font-size: 16px; }
  .valoare { width: 100%; margin: 0; text-align: center; font-variant-numeric: tabular-nums; }
  textarea { margin: 0; resize: none; min-height: 34px; field-sizing: content; }
  input[type='range'] { appearance: none; width: 100%; height: 26px; margin: 0; padding: 0; border: 0; background: none; cursor: pointer; }
  input[type='range']::-webkit-slider-runnable-track { height: 6px; border-radius: 3px; background: linear-gradient(to right, var(--accent) var(--plin), var(--linie) var(--plin)); }
  input[type='range']::-webkit-slider-thumb { appearance: none; width: 16px; height: 16px; margin-top: -5px; border-radius: 50%; background: var(--text); }
  .rand { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .jos { margin-top: 10px; }
</style>
