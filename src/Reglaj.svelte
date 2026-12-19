<script lang="ts">
  let { nume, valoare, min = 0, max = 100, pas = 1, fin = false, mijloc = false, arata, schimba }: {
    nume: string; valoare: number; min?: number; max?: number; pas?: number
    /** Cursorul crește în proporții egale, ca valorile mici să se poată regla fin. */
    fin?: boolean
    /** Zero e la mijloc, iar cursorul se agață ușor de el. */
    mijloc?: boolean
    arata: (v: number) => string; schimba: (v: number) => void
  } = $props()

  const laCursor = (v: number) => (fin ? (Math.log(Math.max(v, min) / min) / Math.log(max / min)) * 100 : v)
  const dinCursor = (p: number) => (fin ? min * (max / min) ** (p / 100) : mijloc && Math.abs(p) <= 4 ? 0 : p)
  const loc = $derived(fin ? laCursor(valoare) : ((valoare - min) / (max - min)) * 100)
</script>

<label class="reglaj" class:mijloc>
  <span class="nume">{nume}</span>
  <output>{arata(valoare)}</output>
  <input type="range" min={fin ? 0 : min} max={fin ? 100 : max} step={fin ? 0.5 : pas} value={laCursor(valoare)}
    style:--plin="{loc}%" oninput={(e) => schimba(dinCursor(e.currentTarget.valueAsNumber))} />
</label>

<style>
  .reglaj { display: grid; grid-template-columns: 1fr auto; row-gap: 2px; }
  .nume { color: var(--text-2); }
  output { font-variant-numeric: tabular-nums; font-weight: 600; }
  input {
    grid-column: 1 / -1; appearance: none; width: 100%; height: 26px; margin: 0; background: none; cursor: pointer;
  }
  input::-webkit-slider-runnable-track {
    height: 6px; border-radius: 3px;
    background: linear-gradient(to right, var(--accent) var(--plin), var(--sant) var(--plin));
  }
  .mijloc input::-webkit-slider-runnable-track {
    background: linear-gradient(to right, var(--sant) calc(50% - 1px), var(--accent) calc(50% - 1px) calc(50% + 1px), var(--sant) calc(50% + 1px));
  }
  input::-webkit-slider-thumb {
    appearance: none; width: 20px; height: 20px; margin-top: -7px; border-radius: 50%;
    background: var(--accent); border: 4px solid var(--panou);
    box-shadow: 0 0 0 1px var(--accent);
  }
</style>
