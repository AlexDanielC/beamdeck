<script lang="ts">
  // La fiecare pornire fără licență: ce e modul demo, în mijlocul ecranului (cerut explicit, nu e un pop-up de umplutură).
  import { logoFirma } from './logoFirma.svelte'
  let { eroare, inchide, amLicenta }: { eroare: string | null; inchide: () => void; amLicenta: () => void } = $props()
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') inchide() }} />

<div class="fundal" role="presentation">
  <div class="fereastra" role="dialog" aria-modal="true" aria-labelledby="titlu-demo">
    {#if logoFirma.src}<img class="firma" src={logoFirma.src} alt="Logo-ul firmei" />{/if}
    <h2 id="titlu-demo">Mod demo</h2>
    {#if eroare}<p class="eroare">{eroare}</p>{/if}
    <p>Poți încerca tot programul: momentele, mișcările, culorile, efectele (strobo, blitz, pulsație), wash-ul și simulatorul 3D, cu un beam și un wash de probă.</p>
    <p><b>Luminile reale nu primesc nimic</b>: în modul demo nu iese niciun semnal spre cutia DMX.</p>
    <p>Ca să comanzi aparatele tale, introdu codul de licență în <b>Setup eveniment → Adaugă aparate</b>. Fără licență, programul rămâne în modul demo.</p>
    <div class="butoane">
      <button class="secundar" onclick={amLicenta}>Am o licență</button>
      <button class="principal" onclick={inchide}>Încearcă demo-ul</button>
    </div>
  </div>
</div>

<style>
  .firma { display: block; max-height: 56px; max-width: 220px; margin-bottom: 14px; object-fit: contain; }
  .fundal { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; padding: 20px; background: #000a; }
  .fereastra { max-width: 520px; padding: 26px 28px 22px; border-radius: 16px; background: var(--panou); box-shadow: 0 20px 60px #000a; }
  h2 { margin: 0 0 12px; font-size: 22px; font-weight: 700; }
  p { margin: 0 0 10px; line-height: 1.45; color: var(--text-2); }
  p b { color: var(--text); }
  .eroare { padding: 8px 12px; border-radius: 8px; background: color-mix(in srgb, var(--rau) 15%, transparent); color: var(--rau); font-weight: 600; }
  .butoane { display: flex; justify-content: flex-end; gap: 10px; margin-top: 18px; }
  .butoane button { padding: 10px 18px; border-radius: 10px; font-weight: 650; }
  .secundar { background: var(--panou-2); }
  .secundar:hover { background: var(--linie); }
  .principal { background: var(--accent); color: var(--pe-accent); }
</style>
