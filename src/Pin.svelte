<script lang="ts">
  // PIN-ul de 4 cifre, scris direct în rândul de jos, fără ferestre peste program.
  import { onMount } from 'svelte'
  import { pinBun, punePin } from './pin'

  let { nou, gata, renunta }: {
    /** Se alege un PIN nou (prima dată sau „Schimbă PIN-ul”), altfel se verifică. */
    nou: boolean
    gata: () => void; renunta: () => void
  } = $props()

  let camp = $state<HTMLInputElement>()
  let text = $state('')
  let primul = $state<string | null>(null)
  let greseala = $state('')
  const eticheta = $derived(nou ? (primul === null ? 'Alege un PIN de 4 cifre' : 'Scrie-l încă o dată') : 'PIN pentru editare')

  onMount(() => camp?.focus())

  async function scrie() {
    text = text.replace(/\D/g, '').slice(0, 4)
    if (text.length < 4) return
    const pin = text
    text = ''
    if (!nou) {
      if (await pinBun(pin)) gata()
      else greseala = 'PIN greșit'
    } else if (primul === null) {
      primul = pin
      greseala = ''
    } else if (pin === primul) {
      await punePin(pin)
      gata()
    } else {
      primul = null
      greseala = 'Nu se potrivesc, alege din nou'
    }
  }
</script>

<label class="pin">
  <span>{eticheta}</span>
  <input bind:this={camp} bind:value={text} type="password" inputmode="numeric" maxlength="4" autocomplete="off" aria-label={eticheta}
    oninput={scrie} onkeydown={(e) => { if (e.key === 'Escape') renunta() }} />
</label>
{#if greseala}<span class="greseala" role="alert">{greseala}</span>{/if}
<button class="buton" onclick={renunta}>Renunță</button>

<style>
  .pin { display: flex; align-items: center; gap: 10px; color: var(--text); font-weight: 600; }
  input {
    width: 92px; padding: 5px 10px; border: 2px solid var(--accent); border-radius: 8px; background: var(--fund); color: var(--text);
    font: inherit; font-size: 18px; letter-spacing: 0.4em; text-align: center;
  }
  .greseala { color: var(--rau); font-weight: 600; }
  .buton { padding: 6px 14px; border-radius: 8px; background: var(--panou-2); color: var(--text); font-weight: 600; }
  .buton:hover { background: var(--linie); }
</style>
