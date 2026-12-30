<script lang="ts">
  // Jocurile de culori: 1–4 culori (întregi sau jumătăți de roată) care se schimbă între ele, sau roata care se rotește.
  import Feluri from './Feluri.svelte'
  import Reglaj from './Reglaj.svelte'
  import type { JocCulori, Profil } from './motor'

  let { profil, joc, pune, culoare, puneCuloare, preferate = false }: {
    profil: Profil; joc: JocCulori; pune: (j: JocCulori) => void
    /** Butoanele mari Curcubeu și Toate culorile lent (doar în fila Culori). */
    preferate?: boolean
    /** Culoarea simplă, aleasă aici când jocul e oprit (la momente). */
    culoare?: number; puneCuloare?: (c: number) => void
  } = $props()

  const FELURI: { fel: JocCulori['fel']; nume: string; desen: string }[] = [
    { fel: 'toate', nume: 'Toate odată', desen: 'M4 7v10M9.3 7v10M14.7 7v10M20 7v10' },
    { fel: 'alternativ', nume: 'Alternativ', desen: 'M4 4v8M9.3 12v8M14.7 4v8M20 12v8' },
    { fel: 'alearga', nume: 'Aleargă', desen: 'M3 17l5-5l-5-5M10 17l5-5l-5-5M17 17l5-5l-5-5' },
    { fel: 'roata', nume: 'Roata se rotește', desen: 'M12 3a9 9 0 1 1-9 9M12 3l-3-2M12 3l-3 2M12 8a4 4 0 1 1 0 8a4 4 0 1 1 0-8' },
    { fel: 'curcubeu', nume: 'Curcubeu', desen: 'M3 18a9 9 0 0 1 18 0M6.5 18a5.5 5.5 0 0 1 11 0M10 18a2 2 0 0 1 4 0' },
  ]
  /** Roata și curcubeul nu folosesc lista de culori: trec singure prin toată roata. */
  const roata = $derived(joc.fel === 'roata' || joc.fel === 'curcubeu')

  // ---------- Preferatele: Curcubeu și Toate culorile lent, ca în LumiDMX, cu viteza ținută minte ----------
  const PREFERATE = [
    { fel: 'curcubeu' as const, nume: 'Curcubeu', text: 'Fiecare beam trece încet prin toate culorile, decalat', viteza: 30 },
    { fel: 'roata' as const, nume: 'Toate culorile, lent', text: 'Roata se rotește lin, culorile trec una în alta', viteza: 1 },
  ]
  const vitezaPref = (fel: string, implicit: number) => +(localStorage.getItem('viteza-' + fel) ?? implicit)
  function preferata(fel: 'curcubeu' | 'roata', implicit: number, viteza?: number) {
    if (viteza !== undefined) localStorage.setItem('viteza-' + fel, String(viteza))
    const aleasa = joc.pornit && joc.fel === fel
    // Clic pe cea care merge o oprește; cursorul doar schimbă viteza (și o pornește dacă era oprită).
    if (aleasa && viteza === undefined) pune({ ...joc, pornit: false })
    else pune({ ...joc, pornit: true, fel, viteza: viteza ?? vitezaPref(fel, implicit) })
  }
  const lista = $derived(joc.pe_jumatati ? joc.jumatati : joc.culori)
  /** Jumătățile: între fiecare culoare și următoarea de pe roată. */
  const jumatati = $derived(profil.culori.slice(0, -1).map((c, k) => ({ nume: `${c.nume} + ${profil.culori[k + 1].nume}`, a: c.hex, b: profil.culori[k + 1].hex })))
  const pastile = $derived(joc.pe_jumatati ? jumatati : profil.culori.map((c) => ({ nume: c.nume, a: c.hex, b: c.hex })))

  function alege(i: number) {
    const are = lista.includes(i)
    // Rămân mereu între 1 și 4; a cincea o înlocuiește pe ultima.
    if (are && lista.length <= 1) return
    const noua = are ? lista.filter((x) => x !== i) : [...lista.slice(0, 3), i]
    pune(joc.pe_jumatati ? { ...joc, jumatati: noua } : { ...joc, culori: noua })
  }
</script>

{#if preferate}
  <div class="preferate" data-ghid="preferate">
    {#each PREFERATE as p (p.fel)}
      {@const merge = joc.pornit && joc.fel === p.fel}
      <div class="pref" class:merge>
        <button class="mare" aria-pressed={merge} onclick={() => preferata(p.fel, p.viteza)}>
          <span class="dunga" class:curcubeu={p.fel === 'curcubeu'}></span>
          <b>{p.nume}</b><small>{merge ? 'Merge · clic ca să-l oprești' : p.text}</small>
        </button>
        <Reglaj nume="Viteză" valoare={merge ? joc.viteza : vitezaPref(p.fel, p.viteza)} min={1} max={180} fin
          arata={(v) => `${Math.round((Math.log(v) / Math.log(180)) * 100)}%`} schimba={(v) => preferata(p.fel, p.viteza, v)} />
      </div>
    {/each}
  </div>
{/if}
<Feluri eticheta="Joc de culori" oprit="Fără joc" feluri={FELURI} ales={joc.pornit ? joc.fel : null}
  alege={(fel) => pune(fel ? { ...joc, pornit: true, fel } : { ...joc, pornit: false })} />
{#if !joc.pornit && puneCuloare}
  <div class="simpla">
    <span class="text">Fără joc, toate beam-urile au o singură culoare:</span>
    <div class="culori" style:--n={profil.culori.length}>
      {#each profil.culori as c, i (c.nume)}
        <button title={c.nume} aria-label={c.nume} aria-pressed={culoare === i} style:--a={c.hex} style:--b={c.hex} onclick={() => puneCuloare(i)}></button>
      {/each}
    </div>
  </div>
{:else}
<fieldset class="rand" disabled={!joc.pornit}>
  {#if roata}
    <p class="text">{joc.fel === 'curcubeu'
      ? 'Roata fiecărui beam se plimbă încet înainte și înapoi prin toate culorile, decalat de la un beam la altul. Viteza o alegi din dreapta.'
      : 'Roata de culori se învârte continuu, iar culorile trec una în alta, cu jumătăți între ele. Viteza o alegi din dreapta.'}</p>
  {:else}
    <div>
      <div class="sus">
        <div class="comutator" data-ghid="jumatati" role="group" aria-label="Culori întregi sau jumătăți">
          <button aria-pressed={!joc.pe_jumatati} onclick={() => pune({ ...joc, pe_jumatati: false })}>Întregi</button>
          <button aria-pressed={joc.pe_jumatati} title="Două culori în același fascicul" onclick={() => pune({ ...joc, pe_jumatati: true })}>Jumătăți</button>
        </div>
        <span class="text">Alege 1–4, în ordine</span>
      </div>
      <div class="culori" style:--n={pastile.length}>
        {#each pastile as c, i (c.nume)}
          <button title={c.nume} aria-label={c.nume} aria-pressed={lista.includes(i)} style:--a={c.a} style:--b={c.b} onclick={() => alege(i)}>
            {lista.includes(i) ? lista.indexOf(i) + 1 : ''}
          </button>
        {/each}
      </div>
    </div>
  {/if}
  <div class="dreapta">
    <Reglaj nume={roata ? 'Viteza roții' : 'Viteză'} valoare={joc.viteza} min={1} max={180} fin
      arata={(v) => (roata ? `${Math.round((Math.log(v) / Math.log(180)) * 100)}%` : `${Math.round(v)} schimbări/min`)}
      schimba={(viteza) => pune({ ...joc, viteza })} />
    <label class:stins={roata} title="Lumina scade o clipă cât se schimbă culoarea, ca trecerea să fie lină">
      <input type="checkbox" checked={joc.lin} disabled={roata} onchange={(e) => pune({ ...joc, lin: e.currentTarget.checked })} />Trecere lină
    </label>
  </div>
</fieldset>
{/if}

<style>
  .simpla { display: grid; gap: 6px; }
  .preferate { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-bottom: 10px; }
  .pref { display: grid; grid-template-columns: 1.3fr 1fr; gap: 14px; align-items: center; padding: 8px 10px; border-radius: 12px; background: var(--panou-2); }
  .pref.merge { box-shadow: inset 0 0 0 2px var(--accent); }
  .mare { display: grid; grid-template-columns: auto 1fr; grid-template-rows: auto auto; column-gap: 10px; align-items: center; text-align: left; padding: 2px; background: none; }
  .mare b { font-size: 15px; }
  .mare small { grid-column: 2; color: var(--text-2); font-size: 12px; }
  .dunga { grid-row: 1 / 3; width: 34px; height: 34px; border-radius: 50%; background: conic-gradient(#fff, #ffe3b0, #ff8a1a, #ff1a1a, #ff6fb5, #ff1ad9, #b48cff, #2a20ff, #2f7bff, #1ae8ff, #12c93a, #b9ff1a, #ffe21a, #fff); }
  .dunga.curcubeu { background: linear-gradient(90deg, #ff1a1a, #ff8a1a, #ffe21a, #12c93a, #1ae8ff, #2f7bff, #b48cff, #ff1ad9); }
  .merge .dunga { animation: invarte 6s linear infinite; }
  @keyframes invarte { to { rotate: 360deg; } }
  .rand { display: grid; grid-template-columns: 2fr 1fr; gap: 24px; align-items: start; }
  .text { color: var(--text-2); }
  p.text { align-self: center; max-width: 520px; }
  .sus { display: flex; align-items: center; gap: 12px; margin-bottom: 4px; }
  .comutator { display: flex; gap: 2px; padding: 3px; border-radius: 8px; background: var(--fund); }
  .comutator button { padding: 2px 10px; border-radius: 6px; font-size: 13px; font-weight: 600; color: var(--text-2); }
  .comutator button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  .culori { display: grid; grid-template-columns: repeat(var(--n), 1fr); gap: 6px; padding: 2px; }
  .culori button {
    height: 26px; padding: 0; border-radius: 7px; color: #111; font-weight: 750; box-shadow: inset 0 0 0 1px #0003;
    background: linear-gradient(90deg, var(--a) 50%, var(--b) 50%);
  }
  .culori button[aria-pressed='true'] { outline: 2px solid var(--accent); outline-offset: 1px; text-shadow: 0 0 4px #fff, 0 0 4px #fff, 0 0 2px #fff; }
  .dreapta { display: grid; gap: 6px; }
  label { display: flex; align-items: center; gap: 8px; cursor: pointer; }
  label input { width: 18px; height: 18px; margin: 0; accent-color: var(--accent); }
  .stins, fieldset:disabled label { opacity: 0.4; }
</style>
