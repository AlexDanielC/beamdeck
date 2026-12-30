<script lang="ts">
  // Jocurile de lumini: cum se aprind și se sting beam-urile.
  import Feluri from './Feluri.svelte'
  import Reglaj from './Reglaj.svelte'
  import type { JocLumini } from './motor'

  let { joc, strobo, blitz, pune, puneStrobo, puneBlitz }: {
    joc: JocLumini; strobo: number; blitz: number; pune: (j: JocLumini) => void
    puneStrobo: (v: number) => void; puneBlitz: (v: number) => void
  } = $props()
  // La fel ca în motor: prima jumătate e strobo lent făcut de aplicație (1–8 clipiri/s), a doua e stroboscopul beam-ului.
  const textStrobo = (v: number) => (v < 50 ? `${(8 ** (v / 50)).toFixed(1).replace('.', ',')} clipiri/s` : `stroboscopul beam-ului, ${Math.round((v - 50) * 2)}%`)

  const FELURI: { fel: JocLumini['fel']; nume: string; desen: string }[] = [
    { fel: 'pe_rand', nume: 'Pe rând', desen: 'M3 20h4v-5h5v-5h5v-5h4' },
    { fel: 'alternativ', nume: 'Alternativ', desen: 'M4 4v8M9.3 12v8M14.7 4v8M20 12v8' },
    { fel: 'pulsatie', nume: 'Pulsație', desen: 'M2 18c5 0 5-12 10-12s5 12 10 12' },
    { fel: 'aleatoriu', nume: 'Aleatoriu', desen: 'M5 6v.1M13 4v.1M19 9v.1M9 12v.1M4 18v.1M15 15v.1M20 20v.1' },
  ]
</script>

<Feluri eticheta="Joc de lumini" oprit="Aprinse" feluri={FELURI} ales={joc.pornit ? joc.fel : null}
  alege={(fel) => pune(fel ? { ...joc, pornit: true, fel } : { ...joc, pornit: false })} />
<div class="reglaje">
  <fieldset disabled={!joc.pornit}>
    <Reglaj nume="Viteză" valoare={joc.viteza} min={1} max={300} fin arata={(v) => `${Math.round(v)} pași/min`}
      schimba={(viteza) => pune({ ...joc, viteza })} />
  </fieldset>
  <fieldset disabled={!joc.pornit}>
    <Reglaj nume="Cât scade lumina" valoare={Math.round(joc.adancime * 100)} min={10} arata={(v) => (v === 100 ? 'până la stins' : `${v}%`)}
      schimba={(v) => pune({ ...joc, adancime: v / 100 })} />
  </fieldset>
  <div data-ghid="strobo"><Reglaj nume="Viteza la Strobo" valoare={Math.round(strobo * 200) / 2} pas={0.5} arata={textStrobo} schimba={(v) => puneStrobo(v / 100)} /></div>
  <Reglaj nume="Viteza la Blitz" valoare={Math.round(blitz * 200) / 2} pas={0.5} arata={(v) => `o pereche la ${(0.08 ** (v / 100)).toFixed(2).replace('.', ',')} s`} schimba={(v) => puneBlitz(v / 100)} />
</div>

<style>
  .reglaje { grid-template-columns: repeat(4, 1fr); }
</style>
