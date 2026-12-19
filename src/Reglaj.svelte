<script lang="ts">
  let { nume, valoare, min = 0, max = 100, pas = 1, arata, schimba }: {
    nume: string; valoare: number; min?: number; max?: number; pas?: number
    arata: (v: number) => string; schimba: (v: number) => void
  } = $props()
</script>

<label class="reglaj">
  <span class="nume">{nume}</span>
  <output>{arata(valoare)}</output>
  <input type="range" {min} {max} step={pas} value={valoare}
    style:--plin="{((valoare - min) / (max - min)) * 100}%"
    oninput={(e) => schimba(e.currentTarget.valueAsNumber)} />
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
  input::-webkit-slider-thumb {
    appearance: none; width: 20px; height: 20px; margin-top: -7px; border-radius: 50%;
    background: var(--accent); border: 4px solid var(--panou);
    box-shadow: 0 0 0 1px var(--accent);
  }
</style>
