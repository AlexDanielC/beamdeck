// Logo-ul firmei care folosește programul: ținut în datele programului de pe acest calculator.
const CHEIE = 'logoFirma'

export const logoFirma = $state<{ src: string | null }>({ src: localStorage.getItem(CHEIE) })

/** Micșorează poza (cel mult 480×160) și o ține minte; SVG-ul rămâne cum e. */
export async function puneLogo(fisier: File): Promise<void> {
  if (fisier.size > 5_000_000) throw new Error('Poza e prea mare (cel mult 5 MB).')
  const citit = await new Promise<string>((ok, rau) => {
    const r = new FileReader()
    r.onload = () => ok(String(r.result))
    r.onerror = () => rau(new Error('Poza nu a putut fi citită.'))
    r.readAsDataURL(fisier)
  })
  let src = citit
  if (fisier.type !== 'image/svg+xml') {
    const img = new Image()
    img.src = citit
    await img.decode().catch(() => { throw new Error('Fișierul nu e o poză (PNG, JPG sau SVG).') })
    const k = Math.min(1, 480 / img.width, 160 / img.height)
    const c = document.createElement('canvas')
    c.width = Math.round(img.width * k)
    c.height = Math.round(img.height * k)
    c.getContext('2d')!.drawImage(img, 0, 0, c.width, c.height)
    src = c.toDataURL('image/png')
  } else if (citit.length > 1_000_000) throw new Error('SVG-ul e prea mare.')
  localStorage.setItem(CHEIE, src)
  logoFirma.src = src
}

export function scoateLogo() {
  localStorage.removeItem(CHEIE)
  logoFirma.src = null
}
