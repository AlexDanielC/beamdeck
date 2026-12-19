<script lang="ts">
  // „Evenimentul de azi”: câte beam-uri sunt, cum sunt puse, unde au voie să bată.
  import { onDestroy } from 'svelte'
  import Directie from './Directie.svelte'
  import Reglaj from './Reglaj.svelte'
  import { arata, evenimentNou, inaltimi, type Eveniment, type Montaj, type Profil, type Zona } from './motor'

  let { profil, eveniment, alese, pune }: {
    profil: Profil; eveniment: Eveniment; alese: number[]; pune: (e: Eveniment) => void
  } = $props()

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
    pune(evenimentNou(eveniment.montaje.length))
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
  <h2>Evenimentul de azi
    {#if inainte}<button class="buton" onclick={() => { pune(inainte!); inainte = undefined }}>Anulează</button>
    {:else}<button class="buton" onclick={nou}>Eveniment nou</button>{/if}
  </h2>
  <p class="ajutor">{inainte ? 'Montajul, limitele și alinierea au fost șterse.' : 'Reglajele rămân până apeși „Eveniment nou”.'}</p>
  <h3>Câte beam-uri folosești</h3>
  <div class="alegere">
    {#each eveniment.montaje as _, i (i)}
      <button aria-pressed={eveniment.active === i + 1} onclick={() => { inainte = undefined; pune({ ...eveniment, active: i + 1 }) }}>{i + 1}</button>
    {/each}
  </div>
</section>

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
