<script lang="ts">
  // Fila Wash din Control live: culoarea lui (după beam-uri sau aleasă) și intensitatea.
  import Reglaj from './Reglaj.svelte'
  import type { Profil, StareWash } from './motor'

  let { profil, wash, pune }: { profil: Profil; wash: StareWash; pune: (w: StareWash) => void } = $props()

  type Rgb = [number, number, number]
  const dinHex = (h: string): Rgb => {
    const n = parseInt(h.replace('#', '').slice(0, 6), 16) || 0
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
  }
  const laHex = (c: Rgb) => '#' + c.map((x) => x.toString(16).padStart(2, '0')).join('')
  const egale = (a: Rgb | null, b: Rgb) => !!a && a.every((x, i) => x === b[i])
  // Albul wash-ului e din LED-uri RGB: un singur alb, nu cele câteva nuanțe ale beam-ului.
  const paleta = $derived(profil.culori.filter((c, i, t) => t.findIndex((d) => d.hex.toLowerCase() === c.hex.toLowerCase()) === i))
  const aleasaDinPaleta = $derived(paleta.some((c) => egale(wash.culoare, dinHex(c.hex))))
</script>

<div class="wash" data-ghid="wash">
  <div class="rand">
    <h3>Culoare</h3>
    <button class="urmeaza" aria-pressed={wash.culoare === null} onclick={() => pune({ ...wash, culoare: null })}>
      Urmează beam-urile
    </button>
    <span class="ajutor">{wash.culoare === null ? 'Are culoarea beam-ului de lângă el și se schimbă odată cu momentul.' : 'Rămâne pe culoarea aleasă până apeși „Urmează beam-urile”.'}</span>
  </div>
  <div class="culori">
    {#each paleta as c (c.hex)}
      <button title={c.nume} aria-label={c.nume} style:--c={c.hex} aria-pressed={egale(wash.culoare, dinHex(c.hex))}
        onclick={() => pune({ ...wash, culoare: dinHex(c.hex) })}></button>
    {/each}
    <label class="alta" class:aleasa={wash.culoare !== null && !aleasaDinPaleta} title="Altă culoare">
      <input type="color" value={wash.culoare ? laHex(wash.culoare) : '#ffffff'} aria-label="Altă culoare"
        oninput={(e) => pune({ ...wash, culoare: dinHex(e.currentTarget.value) })} />
      Alta
    </label>
  </div>
  <div class="intensitate">
    <Reglaj nume="Intensitate" valoare={Math.round(wash.intensitate * 100)} arata={(v) => `${v}%`}
      schimba={(v) => pune({ ...wash, intensitate: v / 100 })} />
  </div>
  <p class="ajutor jos">Strobo, blitz, Blackout și secvențele merg și pe wash. „Salvează în moment” ține minte și culoarea lui. Blinder (tasta B): wash-ul pe alb, la maxim, cât îl ții.</p>
</div>

<style>
  .wash { display: flex; flex-direction: column; gap: 10px; flex: 1; }
  .rand { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
  .rand h3 { margin: 0; }
  .urmeaza { padding: 6px 14px; border-radius: 8px; background: var(--panou-2); font-weight: 600; }
  .urmeaza:hover { background: var(--linie); }
  .urmeaza[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  .culori { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .culori button { width: 36px; height: 36px; border-radius: 50%; background: var(--c); box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.25); }
  .culori button[aria-pressed='true'], .alta.aleasa { outline: 3px solid var(--accent); outline-offset: 2px; }
  .alta { display: flex; align-items: center; gap: 6px; padding: 4px 10px 4px 4px; border-radius: 20px; background: var(--panou-2); font-weight: 600; cursor: pointer; }
  .alta input { width: 28px; height: 28px; padding: 0; border: 0; border-radius: 50%; background: none; cursor: pointer; }
  .alta input::-webkit-color-swatch-wrapper { padding: 0; }
  .alta input::-webkit-color-swatch { border: 0; border-radius: 50%; }
  .intensitate { max-width: 420px; }
  .ajutor { color: var(--text-2); font-size: 13px; }
  .jos { margin: auto 0 0; }
</style>
