<script lang="ts">
  // Harta direcțiilor din sală: tragi punctul ca să îndrepți beam-urile,
  // iar când reglezi limitele, tragi colțurile zonei.
  import type { Zona } from './motor'
  let { lateral, inaltime, jos = 0, sus = 180, zona = null, schimba, schimbaZona, gata }: {
    lateral: number; inaltime: number; jos?: number; sus?: number; zona?: Zona | null
    schimba?: (lateral: number, inaltime: number) => void
    /** `punct` e colțul tras, ca beam-urile să poată arăta unde ajunge. */
    schimbaZona?: (z: Zona, punct: [number, number]) => void
    gata?: () => void
  } = $props()

  const LAT = 90
  const MIN = 4
  /** De la câți pixeli se agață punctul de liniile din mijloc. */
  const PRINDE = 7
  type Colt = { x: 'stanga' | 'dreapta'; y: 'jos' | 'sus'; nume: string }
  const COLTURI: Colt[] = [
    { x: 'stanga', y: 'sus', nume: 'stânga sus' }, { x: 'dreapta', y: 'sus', nume: 'dreapta sus' },
    { x: 'stanga', y: 'jos', nume: 'stânga jos' }, { x: 'dreapta', y: 'jos', nume: 'dreapta jos' },
  ]
  let harta: HTMLElement
  let tras: Colt | 'punct' | undefined

  const mijloc = $derived((jos + sus) / 2)
  const peMijlocLat = $derived(!!schimba && Math.abs(lateral) < 0.05)
  const peMijlocInalt = $derived(!!schimba && Math.abs(inaltime - mijloc) < 0.05)
  const intre = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v))
  const px = (l: number) => intre((l + LAT) / (2 * LAT), 0, 1) * 100
  const py = (h: number) => intre(1 - (h - jos) / (sus - jos), 0, 1) * 100

  function muta(ce: Colt | 'punct', l: number, h: number) {
    l = intre(l, -LAT, LAT)
    h = intre(h, jos, sus)
    if (ce === 'punct') return schimba?.(l, h)
    if (!zona) return
    const z = { ...zona }
    if (ce.x === 'stanga') z.stanga = Math.min(l, z.dreapta - MIN)
    else z.dreapta = Math.max(l, z.stanga + MIN)
    if (ce.y === 'jos') z.jos = Math.min(h, z.sus - MIN)
    else z.sus = Math.max(h, z.jos + MIN)
    schimbaZona?.(z, [z[ce.x], z[ce.y]])
  }
  function trage(e: PointerEvent) {
    if (!tras || !(e.buttons & 1)) return
    const r = harta.getBoundingClientRect()
    const x = e.clientX - r.left
    const y = e.clientY - r.top
    // Doar punctul se agață de centru, nu și limitele; cu Shift se mută liber.
    const prinde = tras === 'punct' && !e.shiftKey
    muta(
      tras,
      prinde && Math.abs(x - r.width / 2) <= PRINDE ? 0 : (x / r.width) * 2 * LAT - LAT,
      prinde && Math.abs(y - r.height / 2) <= PRINDE ? mijloc : sus - (y / r.height) * (sus - jos),
    )
  }
  function incepe(e: PointerEvent, ce: Colt | 'punct') {
    if (ce === 'punct' && !schimba) return
    e.stopPropagation()
    tras = ce
    harta.setPointerCapture(e.pointerId)
    trage(e)
  }
  function lasa() { if (tras) { tras = undefined; gata?.() } }
  function tasta(e: KeyboardEvent, ce: Colt | 'punct') {
    const p = e.shiftKey ? 0.2 : 2
    const d = { ArrowLeft: [-p, 0], ArrowRight: [p, 0], ArrowUp: [0, p], ArrowDown: [0, -p] }[e.key]
    if (!d) return
    e.preventDefault()
    e.stopPropagation()
    if (ce === 'punct') muta(ce, lateral + d[0], inaltime + d[1])
    else if (zona) muta(ce, zona[ce.x] + d[0], zona[ce.y] + d[1])
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="harta" role="application" tabindex={schimba ? 0 : -1} bind:this={harta} class:limite={schimbaZona}
  style:--v={peMijlocLat ? 'var(--accent)' : 'var(--linie)'} style:--o={peMijlocInalt ? 'var(--accent)' : 'var(--linie)'}
  aria-label="Direcția beam-urilor: trage cu mouse-ul sau folosește săgețile"
  onpointerdown={(e) => incepe(e, 'punct')} onpointermove={trage} onpointerup={lasa} onpointercancel={lasa}
  onkeydown={(e) => tasta(e, 'punct')}>
  <span class="t-sus">Sus</span><span class="t-jos">Jos</span>
  <span class="t-st">Stânga</span><span class="t-dr">Dreapta</span>
  {#if zona}
    <div class="zona" style:left="{px(zona.stanga)}%" style:right="{100 - px(zona.dreapta)}%"
      style:top="{py(zona.sus)}%" style:bottom="{100 - py(zona.jos)}%"></div>
    {#if schimbaZona}
      {#each COLTURI as c (c.nume)}
        <button class="colt" aria-label="Limita {c.nume}" style:left="{px(zona[c.x])}%" style:top="{py(zona[c.y])}%"
          onpointerdown={(e) => incepe(e, c)} onkeydown={(e) => tasta(e, c)} onblur={() => gata?.()}></button>
      {/each}
    {/if}
  {/if}
  {#if schimba}<i style:left="{px(lateral)}%" style:top="{py(inaltime)}%"></i>{/if}
</div>

<style>
  .harta {
    position: relative; height: clamp(120px, 20vh, 190px); border-radius: 8px; cursor: crosshair; touch-action: none;
    background:
      linear-gradient(var(--v), var(--v)) 50% 0 / 1px 100% no-repeat,
      linear-gradient(var(--o), var(--o)) 0 50% / 100% 1px no-repeat,
      var(--fund);
  }
  .limite { cursor: default; }
  .colt, i { z-index: 2; }
  span { position: absolute; z-index: 1; padding: 0 6px; font-size: 12px; color: var(--text-2); background: var(--fund); pointer-events: none; }
  .t-sus { top: 4px; left: 50%; translate: -50%; }
  .t-jos { bottom: 4px; left: 50%; translate: -50%; }
  .t-st { left: 2px; top: 50%; translate: 0 -50%; }
  .t-dr { right: 2px; top: 50%; translate: 0 -50%; }
  .zona { position: absolute; border: 1px solid var(--accent); background: color-mix(in srgb, var(--accent) 14%, transparent); pointer-events: none; }
  .colt { position: absolute; width: 22px; height: 22px; margin: -11px; padding: 0; border: 4px solid var(--panou); border-radius: 50%; background: var(--accent); cursor: grab; }
  i {
    position: absolute; width: 22px; height: 22px; margin: -11px; border-radius: 50%; pointer-events: none;
    border: 3px solid var(--accent); background: var(--panou);
  }
</style>
