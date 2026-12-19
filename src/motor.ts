// Legătura cu motorul din Rust. Tipurile corespund celor din motor/src.
import { Channel, invoke } from '@tauri-apps/api/core'

export interface Profil {
  nume: string
  confirmat: boolean
  canale: number
  pan_grade: number
  tilt_grade: number
  harta: Record<'culoare' | 'shutter' | 'dimmer' | 'pan' | 'pan_fin' | 'tilt' | 'tilt_fin', number>
  shutter: Record<'inchis' | 'strobo' | 'deschis', [number, number]>
  culori: { nume: string; hex: string; interval: [number, number] }[]
}
export interface Aparat { adresa: number; culoare: number; intensitate: number; pan: number; tilt: number }
export interface Miscare { pornita: boolean; viteza: number; marime: number; decalaj: number }
export interface Stare { aparate: Aparat[]; miscare: Miscare; stins: boolean }

/** Ce face un beam, citit din semnalul DMX real, nu din butoane. */
export interface Lumina { pan: number; tilt: number; hex: string; intensitate: number }

export async function porneste(laCadru: (cadru: Uint8Array) => void) {
  const canal = new Channel<ArrayBuffer | number[]>()
  canal.onmessage = (m) => laCadru(m instanceof ArrayBuffer ? new Uint8Array(m) : Uint8Array.from(m))
  return invoke<{ profil: Profil; stare: Stare }>('porneste', { canal })
}
export const aplica = (care: number[], schimbare: Partial<Omit<Aparat, 'adresa'>>) =>
  invoke<Stare>('aplica', { care, schimbare })
export const misca = (miscare: Miscare) => invoke<Stare>('misca', { miscare })
export const stinge = (stins: boolean) => invoke<Stare>('stinge', { stins })

export function citeste(cadru: Uint8Array, p: Profil, adresa: number): Lumina {
  const v = (canal: number) => cadru[adresa - 1 + canal - 1] ?? 0
  const h = p.harta
  const deschis = v(h.shutter) >= p.shutter.deschis[0]
  const culoare = p.culori.find((c) => v(h.culoare) >= c.interval[0] && v(h.culoare) <= c.interval[1])
  return {
    pan: ((v(h.pan) * 256 + v(h.pan_fin)) / 65535) * p.pan_grade,
    tilt: ((v(h.tilt) * 256 + v(h.tilt_fin)) / 65535) * p.tilt_grade,
    hex: culoare?.hex ?? '#ffffff',
    intensitate: deschis ? v(h.dimmer) / 255 : 0,
  }
}
