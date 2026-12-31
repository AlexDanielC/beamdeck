<script lang="ts">
  // „Adaugă aparate”: codul de licență. Cu internet, licența vine de pe serverul de licențe;
  // fără internet, se alege și fișierul de licență (din pagina licenței sau primit odată cu codul).
  import { untrack } from 'svelte'
  import { activeazaLicenta, adaugaLicenta, type DespreLicenta } from './motor'

  let { demo }: { demo: boolean } = $props()
  // În demo formularul e deschis de la început; cu licență, doar la cerere.
  let deschis = $state(untrack(() => demo))
  let cod = $state('')
  let fisier = $state<File>()
  let cuFisier = $state(false)
  let eroare = $state('')
  let lucreaza = $state(false)
  let gata = $state.raw<DespreLicenta>()

  async function adauga() {
    eroare = ''
    if (cuFisier && !fisier) { eroare = 'Alege fișierul de licență.'; return }
    lucreaza = true
    try {
      gata = fisier ? await adaugaLicenta(await fisier.text(), cod) : await activeazaLicenta(cod)
      // Programul se încarcă din nou, cu aparatele din licență și reglajele salvate; după, o informare (o singură dată).
      localStorage.setItem('licentaNoua', '1')
      setTimeout(() => location.reload(), 900)
    } catch (e) {
      eroare = String(e)
      // Fără internet: rămâne varianta cu fișierul.
      if (!fisier && eroare.includes('serverul de licențe')) cuFisier = true
    } finally {
      lucreaza = false
    }
  }
</script>

<section data-ghid="licenta" id="adauga-aparate">
  <h2>Adaugă aparate
    {#if !deschis && !gata}<button class="buton" onclick={() => (deschis = true)}>Licență nouă</button>{/if}
  </h2>
  {#if gata}
    <p class="bine">Gata! Licența {gata.firma}: {gata.aparate.join(', ')}. Programul se încarcă din nou…</p>
  {:else if deschis}
    <p class="ajutor">{demo
      ? 'Acum ești în modul demo: luminile reale nu primesc nimic. Cu licența ta comanzi aparatele tale.'
      : 'O licență nouă (de exemplu cu aparate în plus) o înlocuiește pe cea de acum; reglajele rămân.'}
      Scrie codul de licență: cu internet, licența se activează pe loc.</p>
    <label class="camp"><span>Codul de licență</span>
      <input bind:value={cod} placeholder="BD-XXXX-XXXX-XXXX" autocomplete="off" spellcheck="false" />
    </label>
    {#if cuFisier}
      <p class="ajutor">Fără internet: alege și fișierul de licență (îl găsești pe pagina licenței tale).</p>
      <label class="fisier">
        <input type="file" accept=".licenta,.json" onchange={(e) => { fisier = e.currentTarget.files?.[0]; eroare = '' }} />
        <span class="buton">Alege fișierul</span>
        <small>{fisier ? fisier.name : 'niciun fișier ales'}</small>
      </label>
    {:else}
      <button class="legatura" onclick={() => (cuFisier = true)}>Fără internet? Folosește fișierul de licență</button>
    {/if}
    {#if eroare}<p class="rau">{eroare}</p>{/if}
    <button class="adauga" disabled={lucreaza || !cod.trim()} onclick={adauga}>{lucreaza ? 'Verific…' : fisier ? 'Adaugă licența din fișier' : 'Activează licența'}</button>
  {:else}
    <p class="ajutor">Aparatele vin din licența ta. Pentru aparate noi primești o licență nouă.</p>
  {/if}
</section>

<style>
  .camp { display: flex; flex-direction: column; gap: 4px; margin-top: 4px; color: var(--text-2); }
  .camp input { height: 36px; padding: 0 10px; border: 0; border-radius: 8px; background: var(--panou-2); color: var(--text); font: inherit; font-weight: 600; letter-spacing: 0.04em; text-transform: uppercase; }
  .camp input::placeholder { text-transform: none; font-weight: 400; letter-spacing: 0; color: var(--text-2); }
  .fisier { display: flex; align-items: center; gap: 10px; margin-top: 10px; cursor: pointer; }
  .fisier input { position: absolute; width: 1px; height: 1px; opacity: 0; }
  .fisier:focus-within .buton { outline: 2px solid var(--accent); }
  .fisier small { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text-2); }
  .legatura { margin-top: 8px; padding: 0; color: var(--text-2); text-decoration: underline; text-underline-offset: 3px; }
  .legatura:hover { color: var(--text); }
  .adauga { width: 100%; margin-top: 12px; padding: 10px; border-radius: 10px; background: var(--accent); color: var(--pe-accent); font-weight: 650; }
  .adauga:disabled { opacity: 0.45; cursor: default; }
  .rau { margin-top: 8px; color: var(--rau); font-weight: 600; }
  .bine { color: var(--bine); font-weight: 600; }
</style>
