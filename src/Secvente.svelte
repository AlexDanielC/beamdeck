<script lang="ts">
  // Secvențele de efecte: pornite cu clic sau cu Q W E R, merg singure pe tempo și se opresc la final.
  // În modul Editare, clicul deschide pașii secvenței în loc s-o pornească.
  import { NUME_EFECT, type Rulare, type Secventa } from './motor'

  let { secvente, rul, editare, deEditat, porneste, editeaza }: {
    secvente: Secventa[]; rul: Rulare | null; editare: boolean; deEditat: number | null
    porneste: (i: number) => void; editeaza: (i: number | null) => void
  } = $props()

  const TASTE = ['q', 'w', 'e', 'r']
  const scurt = (s: Secventa) => s.pasi.map((p) => `${NUME_EFECT[p.efect]} ${p.masuri}`).join(' · ')

  function tasta(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement && e.target.type !== 'range' && e.target.type !== 'checkbox') return
    if (e.target instanceof HTMLSelectElement || e.repeat || e.ctrlKey || e.altKey || e.metaKey) return
    const i = TASTE.indexOf(e.key.toLowerCase())
    if (i >= 0 && i < secvente.length) porneste(i)
  }
</script>

<svelte:window onkeydown={tasta} />

<div class="secvente" data-ghid="secvente">
  {#each secvente as s, i (i)}
    {@const merge = rul?.care === i}
    <button class="secventa" class:merge class:editez={editare && deEditat === i} aria-pressed={merge}
      title={editare ? `Schimbă pașii secvenței „${s.nume}”` : merge ? 'Merge: clic din nou ca s-o oprești' : `Pornește: ${scurt(s)}`}
      onclick={() => (editare ? editeaza(deEditat === i ? null : i) : porneste(i))}>
      <span class="sus"><b>{s.nume}</b><kbd>{TASTE[i].toUpperCase()}</kbd></span>
      <small>{merge && rul ? `${NUME_EFECT[s.pasi[rul.pas].efect]} · pasul ${rul.pas + 1} din ${s.pasi.length}` : editare ? 'Editează pașii' : scurt(s)}</small>
      {#if merge && rul}<i style:width="{rul.progres * 100}%"></i>{/if}
    </button>
  {/each}
</div>

<style>
  .secvente { display: contents; }
  .secventa {
    position: relative; overflow: hidden; display: flex; flex-direction: column; justify-content: center; gap: 3px;
    min-width: 0; padding: 6px 10px; border-radius: 12px; background: var(--panou); text-align: left;
    box-shadow: inset 0 0 0 1px var(--linie);
  }
  .secventa:hover { background: var(--panou-2); }
  .sus { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  b { font-weight: 650; font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  small { font-size: 11px; color: var(--text-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  kbd { flex: none; padding: 1px 6px; border-radius: 5px; border: 1px solid currentColor; font: inherit; font-size: 11px; font-weight: 600; opacity: 0.7; }
  .merge, .merge:hover { background: var(--accent); color: var(--pe-accent); }
  .merge small { color: inherit; opacity: 0.85; }
  /* Bara de jos arată cât a mers din secvență. */
  i { position: absolute; left: 0; bottom: 0; height: 4px; background: var(--pe-accent); opacity: 0.55; transition: width 0.1s linear; }
  .editez { box-shadow: inset 0 0 0 2px var(--accent); }
</style>
