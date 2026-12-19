// Desenele gobo-urilor, aproximative până le vedem pe aparatul real. Pătrat de 24, umplute „evenodd”.
const n = (v: number) => +v.toFixed(2)
const cerc = (x: number, y: number, r: number) => `M${n(x - r)} ${n(y)}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`
const poli = (p: [number, number][]) => `M${p.map(([x, y]) => `${n(x)} ${n(y)}`).join('L')}z`
const bara = (x: number, y: number, w: number, h: number) => `M${x} ${y}h${w}v${h}h${-w}z`
const roata = <T>(cate: number, f: (a: number, i: number) => T) =>
  Array.from({ length: cate }, (_, i) => f((i / cate) * 2 * Math.PI - Math.PI / 2, i))
const la = (a: number, r: number): [number, number] => [12 + r * Math.cos(a), 12 + r * Math.sin(a)]
const petala = (a: number) => {
  const [[s, t], [x, y], [u, v]] = [la(a + 1.1, 5), la(a, 10), la(a + 0.9, 9)]
  return `M12 12Q${n(s)} ${n(t)} ${n(x)} ${n(y)}Q${n(u)} ${n(v)} 12 12z`
}

export const GOBOURI = [
  cerc(12, 12, 8),
  cerc(12, 12, 5),
  cerc(12, 12, 2.5),
  cerc(12, 12, 9) + cerc(12, 12, 6),
  poli(roata(3, (a) => la(a, 10))),
  poli(roata(10, (a, i) => la(a, i % 2 ? 4 : 10))),
  roata(8, (a) => cerc(...la(a, 7.5), 2)).join(''),
  bara(2, 10.5, 20, 3),
  bara(3, 5, 18, 2.5) + bara(3, 10.75, 18, 2.5) + bara(3, 16.5, 18, 2.5),
  roata(5, petala).join(''),
  'M10 3h4v7h7v4h-7v7h-4v-7h-7v-4h7z',
  roata(6, (a) => cerc(...la(a, 6), 2.7)).join('') + cerc(12, 12, 2),
  bara(5, 5, 14, 14),
  cerc(7, 12, 3.5) + cerc(17, 12, 3.5),
  roata(8, (a) => poli([la(a - 0.16, 10), la(a + 0.16, 10), la(a, 3)])).join(''),
  [4, 9.75, 15.5].flatMap((x) => [4, 9.75, 15.5].map((y) => bara(x, y, 4.5, 4.5))).join(''),
  'M15 3a9 9 0 1 0 0 18a11 11 0 0 1 0-18z',
]
