<script lang="ts">
  // Ce se pune în fasciculul beam-urilor alese: gobo, prismă, difuzie, focus.
  import Reglaj from './Reglaj.svelte'
  import { GOBOURI } from './desene'
  import type { Aparat, Profil } from './motor'

  let { profil, aparat, schimba }: { profil: Profil; aparat: Aparat; schimba: (a: Partial<Aparat>) => void } = $props()

  const textRotire = (v: number) => (v === 0 ? 'stă pe loc' : `${Math.abs(v)}% spre ${v < 0 ? 'stânga' : 'dreapta'}`)
</script>

<section>
  <h2>Gobo <span>{aparat.gobo ? profil.gobouri[aparat.gobo - 1].nume : 'fără'}</span>
    {#if aparat.gobo}
      <label class="bifa"><input type="checkbox" checked={aparat.tremurat} onchange={(e) => schimba({ tremurat: e.currentTarget.checked })} />Tremurat</label>
    {/if}
  </h2>
  <div class="gobouri">
    <button title="Fără gobo" aria-label="Fără gobo" aria-pressed={aparat.gobo === 0} onclick={() => schimba({ gobo: 0 })}></button>
    {#each profil.gobouri as g, i (g.nume)}
      <button title={g.nume} aria-label={g.nume} aria-pressed={aparat.gobo === i + 1} onclick={() => schimba({ gobo: i + 1 })}>
        <svg viewBox="0 0 24 24"><path d={GOBOURI[i % GOBOURI.length]} fill-rule="evenodd" /></svg>
      </button>
    {/each}
  </div>
</section>

<section>
  <div class="comutatoare">
    <h2>Prismă
      <button class="comutator" role="switch" aria-checked={aparat.prisma} aria-label="Prismă" onclick={() => schimba({ prisma: !aparat.prisma })}></button>
    </h2>
    <h2 title="Frost">Difuz
      <button class="comutator" role="switch" aria-checked={aparat.frost} aria-label="Lumină difuză" onclick={() => schimba({ frost: !aparat.frost })}></button>
    </h2>
  </div>
  <fieldset disabled={!aparat.prisma}>
    <Reglaj nume="Rotirea prismei" valoare={Math.round(aparat.rotire * 100)} min={-100} max={100} mijloc arata={textRotire}
      schimba={(v) => schimba({ rotire: v / 100 })} />
  </fieldset>
  <Reglaj nume="Claritate (focus)" valoare={Math.round(aparat.focus * 100)} arata={(v) => `${v}%`} schimba={(v) => schimba({ focus: v / 100 })} />
</section>

<style>
  .gobouri { display: grid; grid-template-columns: repeat(9, 1fr); gap: 4px; }
  .gobouri button { display: grid; place-items: center; height: 30px; padding: 0; border-radius: 7px; background: var(--fund); color: var(--text-2); }
  .gobouri button:hover { color: var(--text); background: var(--panou-2); }
  .gobouri button[aria-pressed='true'] { background: var(--accent); color: var(--pe-accent); }
  .gobouri button:first-child::after { content: ''; width: 16px; height: 2px; rotate: -45deg; background: currentColor; }
  svg { width: 22px; height: 22px; fill: currentColor; }
  .bifa { font-size: 14px; font-weight: 400; }
  .comutatoare { display: grid; grid-template-columns: 1fr 1fr; gap: 28px; }
</style>
