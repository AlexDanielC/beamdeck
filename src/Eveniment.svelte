<script lang="ts">
  // „Evenimentul de azi”: câte beam-uri sunt, cum sunt puse, unde au voie să bată.
  import { onDestroy } from 'svelte'
  import Directie from './Directie.svelte'
  import Reglaj from './Reglaj.svelte'
  import { arata, evenimentNou, gaseste, inaltimi, suprapuse, type DespreGrup, type Eveniment, type Montaj, type Profil, type Zona } from './motor'

  let { profil, eveniment, alese, pune, adrese, puneAdrese, grupuri, foloseste }: {
    profil: Profil; eveniment: Eveniment; alese: number[]; pune: (e: Eveniment) => void
    /** Grupurile de aparate (câte unul pe configurație) și bifa „folosit azi”. */
    grupuri: DespreGrup[]; foloseste: (id: string, da: boolean) => void
    /** Adresa DMX a fiecărui beam, și a celor nefolosite azi. */
    adrese: number[]; puneAdrese: (a: number[]) => void
  } = $props()

  const TITLU: Record<DespreGrup['tip'], string> = { beam: 'Beam-uri' }
  const beamuriFolosite = $derived(grupuri.some((g) => g.tip === 'beam' && g.folosit))

  // ---------- Adrese ----------
  const ADRESA_MAX = $derived(513 - profil.canale)
  const folosite = $derived(adrese.slice(0, eveniment.active))
  const peste = $derived(suprapuse(folosite, profil.canale))
  const inOrdine = $derived(folosite.every((a, i) => a === folosite[0] + i * profil.canale))
  function schimbaAdresa(i: number, v: number) {
    if (!Number.isFinite(v)) return
    puneAdrese(adrese.map((a, k) => (k === i ? Math.min(ADRESA_MAX, Math.max(1, Math.round(v))) : a)))
  }
  // Din 16 în 16, de la adresa primului; dacă nu mai încap, de la 1.
  function adreseInOrdine() {
    const start = adrese[0] + (adrese.length - 1) * profil.canale <= ADRESA_MAX ? adrese[0] : 1
    puneAdrese(adrese.map((_, i) => start + i * profil.canale))
  }
  let cautat = $state<number>()
  function cauta(i: number) {
    gaseste(i)
    cautat = i
    setTimeout(() => { if (cautat === i) cautat = undefined }, 3000)
  }

  const primul = $derived(eveniment.montaje[alese[0] ?? 0])
  /** Pe ce sunt puse beam-urile alese; gol când sunt amestecate. */
  const pusePe = $derived(alese.every((i) => eveniment.montaje[i].pe_case === primul.pe_case) ? (primul.pe_case ? 'case' : 'schela') : '')
  const pentru = $derived(
    alese.length === eveniment.active ? (alese.length === 1 ? 'Beam 1' : 'Toate beam-urile')
      : `Beam ${alese.map((i) => i + 1).join(', ')}`)
  const semn = (v: number) => (v === 0 ? 'drept' : `${v > 0 ? '+' : '−'}${Math.abs(v).toLocaleString('ro')}°`)

  function schimba(m: Partial<Montaj>) {
    inainte = undefined
    pune({ ...eveniment, montaje: eveniment.montaje.map((x, i) => (alese.includes(i) ? { ...x, ...m } : x)) })
  }

  // Eveniment nou: fără întrebări, dar cu posibilitatea de a reveni.
  let inainte = $state.raw<Eveniment>()
  function nou() {
    const vechi = eveniment
    pune(evenimentNou(eveniment.montaje.length, eveniment.active))
    inainte = vechi
  }

  // ---------- Limite ----------
  const marginile = $derived.by((): [number, number] => {
    const toate = alese.map((i) => inaltimi(profil, eveniment.montaje[i].pe_case))
    return [Math.min(...toate.map((x) => x[0])), Math.max(...toate.map((x) => x[1]))]
  })
  const zonaDePornire = (): Zona => ({ stanga: -60, dreapta: 60, jos: marginile[0] + 10, sus: marginile[1] - 10 })
  function trageZona(zona: Zona, punct: [number, number]) {
    aliniere = false
    schimba({ zona })
    arata([...alese], punct)
  }

  // ---------- Aliniere ----------
  let aliniere = $state(false)
  $effect(() => {
    if (aliniere) arata([...Array(eveniment.active).keys()], [0, 75])
    else arata([], null)
  })
  function corecteaza(axa: 0 | 1, v: number) {
    aliniere = true
    const c: [number, number] = [...primul.corectie]
    c[axa] = v
    schimba({ corectie: c })
  }
  onDestroy(() => arata([], null))
</script>

<section>
  <h2>Aparatele de azi
    {#if inainte}<button class="buton" onclick={() => { pune(inainte!); inainte = undefined }}>Anulează</button>
    {:else}<button class="buton" onclick={nou}>Eveniment nou</button>{/if}
  </h2>
  <p class="ajutor">{inainte ? 'Montajul, limitele și alinierea au fost șterse.' : 'Reglajele rămân până apeși „Eveniment nou”.'}</p>
  {#each grupuri as g (g.id)}
    <div class="grup" class:oprit={!g.folosit} data-ghid="grup-{g.tip}">
      <div class="cap">
        <span><b>{TITLU[g.tip]}</b><small>{g.nume}{g.pentru ? ` · ${g.pentru}` : ''}</small></span>
        <label class="folosit">{g.folosit ? 'Folosite azi' : 'Nefolosite azi'}
          <button class="comutator" role="switch" aria-checked={g.folosit} aria-label="{TITLU[g.tip]} folosite azi"
            onclick={() => foloseste(g.id, !g.folosit)}></button>
        </label>
      </div>
      {#if g.folosit && g.tip === 'beam'}
        <h3>Câte folosești</h3>
        <div class="alegere">
          {#each eveniment.montaje as _, i (i)}
            <button aria-pressed={eveniment.active === i + 1} onclick={() => { inainte = undefined; pune({ ...eveniment, active: i + 1 }) }}>{i + 1}</button>
          {/each}
        </div>
        <h3 class="cu-buton" data-ghid="adrese">Adrese DMX
          {#if !inOrdine}<button class="buton" onclick={adreseInOrdine} title="Din {profil.canale} în {profil.canale}, de la adresa primului beam">Adrese în ordine</button>{/if}
        </h3>
        <p class="ajutor">Aceeași adresă ca pe ecranul beam-ului. „Găsește-l” îl face să clipească alb, ca să vezi care e.</p>
        <ul class="adrese">
          {#each folosite as a, i (i)}
            <li class:rau={peste[i] >= 0}>
              <b>Beam {i + 1}</b>
              <span class="numar">
                <button aria-label="Adresa beam {i + 1} cu 1 mai mică" disabled={a <= 1} onclick={() => schimbaAdresa(i, a - 1)}>−</button>
                <input type="number" min="1" max={ADRESA_MAX} value={a} aria-label="Adresa beam {i + 1}"
                  onchange={(e) => { schimbaAdresa(i, e.currentTarget.valueAsNumber); e.currentTarget.value = String(adrese[i]) }} />
                <button aria-label="Adresa beam {i + 1} cu 1 mai mare" disabled={a >= ADRESA_MAX} onclick={() => schimbaAdresa(i, a + 1)}>+</button>
              </span>
              <button class="buton gaseste" aria-pressed={cautat === i} onclick={() => cauta(i)}>Găsește-l</button>
              {#if peste[i] >= 0}
                <small>Folosește canalele lui Beam {peste[i] + 1} ({folosite[peste[i]]}–{folosite[peste[i]] + profil.canale - 1}). Nu primește nimic până îi schimbi adresa.</small>
              {:else}
                <small>canalele {a}–{a + profil.canale - 1}</small>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  {/each}
</section>

{#if beamuriFolosite}
<section>
  <h2>Montaj <span>{pentru}</span></h2>
  <div class="alegere">
    <button aria-pressed={pusePe === 'schela'} onclick={() => schimba({ pe_case: false })}>Pe schelă</button>
    <button aria-pressed={pusePe === 'case'} onclick={() => schimba({ pe_case: true })}>Pe case</button>
  </div>
  <p class="ajutor">Cu meniul spre sală, în ambele cazuri.</p>
  <label class="bifa"><input type="checkbox" checked={primul.intoarce} onchange={(e) => schimba({ intoarce: e.currentTarget.checked })} />
    Întoarce stânga–dreapta</label>
</section>

<section>
  <h2>Limite <span>{pentru}</span>
    <button class="comutator" role="switch" aria-checked={!!primul.zona} aria-label="Limitează mișcarea"
      onclick={() => schimba({ zona: primul.zona ? null : zonaDePornire() })}></button>
  </h2>
  {#if primul.zona}
    <p class="ajutor">Trage colțurile. Beam-urile arată în sală unde ajunge limita.</p>
    <Directie lateral={0} inaltime={90} jos={marginile[0]} sus={marginile[1]} zona={primul.zona}
      schimbaZona={trageZona} gata={() => { if (!aliniere) arata([], null) }} />
  {:else}
    <p class="ajutor">Pornește-le ca lumina să nu bată în ochii oamenilor sau în cameră.</p>
  {/if}
</section>

<section>
  <h2>Aliniere <span>{pentru}</span>
    <button class="comutator" role="switch" aria-checked={aliniere} aria-label="Arată drept înainte" onclick={() => (aliniere = !aliniere)}></button>
  </h2>
  <p class="ajutor">Pornit, toate beam-urile bat drept înainte. Corectează-l pe cel strâmb.</p>
  <Reglaj nume="Stânga–dreapta" valoare={primul.corectie[0]} min={-20} max={20} pas={0.5} arata={semn} schimba={(v) => corecteaza(0, v)} />
  <Reglaj nume="Jos–sus" valoare={primul.corectie[1]} min={-20} max={20} pas={0.5} arata={semn} schimba={(v) => corecteaza(1, v)} />
</section>
{/if}

<style>
  .grup { margin-top: 10px; padding: 12px; border-radius: 12px; box-shadow: inset 0 0 0 1px var(--linie); }
  .grup.oprit { opacity: 0.7; }
  .cap { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .cap > span { display: flex; flex-direction: column; min-width: 0; }
  .cap small { color: var(--text-2); font-size: 12px; }
  .folosit { display: flex; align-items: center; gap: 8px; color: var(--text-2); font-size: 13px; white-space: nowrap; }
  .grup h3 { margin-top: 12px; }
  .cu-buton { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .adrese { display: flex; flex-direction: column; gap: 6px; margin: 8px 0 0; padding: 0; list-style: none; }
  .adrese li { display: grid; grid-template-columns: 1fr auto auto; align-items: center; gap: 4px 8px; padding: 6px 8px; border-radius: 9px; background: var(--fund); }
  .adrese li.rau { box-shadow: inset 0 0 0 2px var(--rau); }
  .adrese b { font-weight: 600; }
  .adrese small { grid-column: 1 / -1; color: var(--text-2); font-size: 12px; }
  .adrese .rau small { color: var(--rau); font-weight: 600; }
  .numar { display: flex; align-items: center; border-radius: 8px; background: var(--panou-2); }
  .numar button { width: 28px; height: 30px; font-size: 16px; color: var(--text-2); }
  .numar button:hover:not(:disabled) { color: var(--text); }
  .numar button:disabled { opacity: 0.35; cursor: default; }
  .numar input { width: 46px; height: 30px; border: 0; background: none; color: var(--text); font: inherit; font-weight: 600; text-align: center; font-variant-numeric: tabular-nums; -moz-appearance: textfield; appearance: textfield; }
  .numar input::-webkit-inner-spin-button, .numar input::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
  .gaseste { padding: 6px 10px; font-size: 13px; }
  .gaseste[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
</style>
