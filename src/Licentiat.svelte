<script lang="ts">
  // O singură dată, după ce s-a adăugat o licență: ce conține și ce urmează.
  import type { DespreLicenta } from './motor'
  import { logoFirma } from './logoFirma.svelte'
  let { licenta, inchide }: { licenta: DespreLicenta; inchide: () => void } = $props()
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter') inchide() }} />

<div class="fundal" role="presentation">
  <div class="fereastra" role="dialog" aria-modal="true" aria-labelledby="titlu-licenta">
    {#if logoFirma.src}<img class="firma" src={logoFirma.src} alt="Logo-ul firmei" />{/if}
    <h2 id="titlu-licenta"><i aria-hidden="true"></i>Licență activată</h2>
    <p>Programul e licențiat pentru <b>{licenta.firma}</b> și comandă aparatele reale prin cutia DMX.</p>
    <dl>
      <dt>Aparate</dt><dd>{licenta.aparate.join(', ')}</dd>
      <dt>Codul</dt><dd class="cod">{licenta.cod}</dd>
      <dt>Pe calculatoare</dt><dd>{licenta.calculatoare}</dd>
    </dl>
    <p>Momentele, evenimentul și celelalte reglaje au rămas cum erau. Codul îl găsești oricând în <b>DMX și teste → Licența</b>; păstrează-l, îți trebuie pe alt calculator.</p>
    <p>Pentru alte modele de aparate (de exemplu un alt fel de beam sau o mașină de baloane) primești o licență nouă, pe care o adaugi tot din <b>Setup eveniment → Adaugă aparate</b>.</p>
    <div class="butoane"><button onclick={inchide}>Am înțeles</button></div>
  </div>
</div>

<style>
  .firma { display: block; max-height: 56px; max-width: 220px; margin-bottom: 14px; object-fit: contain; }
  .fundal { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; padding: 20px; background: #000a; }
  .fereastra { max-width: 540px; padding: 26px 28px 22px; border-radius: 16px; background: var(--panou); box-shadow: 0 20px 60px #000a; }
  h2 { display: flex; align-items: center; gap: 10px; margin: 0 0 12px; font-size: 22px; font-weight: 700; }
  h2 i { width: 12px; height: 12px; border-radius: 50%; background: var(--bine); box-shadow: 0 0 0 4px color-mix(in srgb, var(--bine) 25%, transparent); }
  p { margin: 0 0 10px; line-height: 1.45; color: var(--text-2); }
  p b { color: var(--text); }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 6px 16px; margin: 4px 0 14px; padding: 12px 14px; border-radius: 10px; background: var(--fund); }
  dt { color: var(--text-2); }
  dd { margin: 0; font-weight: 600; }
  .cod { letter-spacing: 0.04em; font-variant-numeric: tabular-nums; }
  .butoane { display: flex; justify-content: flex-end; margin-top: 16px; }
  .butoane button { padding: 10px 20px; border-radius: 10px; background: var(--accent); color: var(--pe-accent); font-weight: 650; }
</style>
