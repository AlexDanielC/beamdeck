<script lang="ts">
  // Suprafața pe care tragi ca să îndrepți beam-urile.
  let { pan, tilt, panMin, panMax, tiltMin, tiltMax, schimba }: {
    pan: number; tilt: number; panMin: number; panMax: number; tiltMin: number; tiltMax: number
    schimba: (pan: number, tilt: number) => void
  } = $props()

  const x = $derived((pan - panMin) / (panMax - panMin))
  const y = $derived(1 - (tilt - tiltMin) / (tiltMax - tiltMin))
  const intre = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v))

  function trage(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (e.type === 'pointerdown') e.currentTarget.setPointerCapture(e.pointerId)
    else if (!(e.buttons & 1)) return
    const r = e.currentTarget.getBoundingClientRect()
    const fx = intre((e.clientX - r.left) / r.width, 0, 1)
    const fy = intre((e.clientY - r.top) / r.height, 0, 1)
    schimba(panMin + fx * (panMax - panMin), tiltMin + (1 - fy) * (tiltMax - tiltMin))
  }
  function tasta(e: KeyboardEvent) {
    const p = e.shiftKey ? 0.2 : 2
    const d = { ArrowLeft: [-p, 0], ArrowRight: [p, 0], ArrowUp: [0, p], ArrowDown: [0, -p] }[e.key]
    if (!d) return
    e.preventDefault()
    schimba(intre(pan + d[0], panMin, panMax), intre(tilt + d[1], tiltMin, tiltMax))
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="zona" role="application" tabindex="0"
  aria-label="Direcția beam-urilor: trage cu mouse-ul sau folosește săgețile"
  onpointerdown={trage} onpointermove={trage} onkeydown={tasta}>
  <span class="sus">Sus</span><span class="jos">Jos</span>
  <span class="st">Stânga</span><span class="dr">Dreapta</span>
  <i style:left="{intre(x, 0, 1) * 100}%" style:top="{intre(y, 0, 1) * 100}%"></i>
</div>

<style>
  .zona {
    position: relative; height: 160px; border-radius: 8px; cursor: crosshair; touch-action: none;
    background:
      linear-gradient(var(--linie), var(--linie)) 50% 0 / 1px 100% no-repeat,
      linear-gradient(var(--linie), var(--linie)) 0 50% / 100% 1px no-repeat,
      var(--fund);
  }
  span { position: absolute; padding: 0 6px; font-size: 12px; color: var(--text-2); background: var(--fund); pointer-events: none; }
  .sus { top: 4px; left: 50%; translate: -50%; }
  .jos { bottom: 4px; left: 50%; translate: -50%; }
  .st { left: 2px; top: 50%; translate: 0 -50%; }
  .dr { right: 2px; top: 50%; translate: 0 -50%; }
  i {
    position: absolute; width: 22px; height: 22px; margin: -11px; border-radius: 50%; pointer-events: none;
    border: 3px solid var(--accent); background: var(--panou);
  }
</style>
