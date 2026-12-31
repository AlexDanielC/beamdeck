// Desenele gobo-urilor. Fiecare configurație își aduce desenele ei (după pozele aparatelor clientului);
// aici e setul standard, pentru demo și pentru configurațiile fără desene. Pătrat de 24, centrul în (12, 12), umplute „evenodd”:
// ce e desenat e lumină, iar o formă desenată în interiorul alteia devine gaură.
type P = [number, number]
const n = (v: number) => +v.toFixed(2)
const pt = ([x, y]: P) => `${n(x)} ${n(y)}`
const la = (a: number, r: number): P => [12 + r * Math.cos(a), 12 + r * Math.sin(a)]
const grad = (g: number) => (g * Math.PI) / 180
const roata = (cate: number, f: (a: number, i: number) => string, start = -90) =>
  Array.from({ length: cate }, (_, i) => f(grad(start + (i * 360) / cate), i)).join('')

const cerc = (x: number, y: number, r: number) => `M${n(x - r)} ${n(y)}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`
const cercLa = (a: number, r: number, raza: number) => cerc(...la(a, r), raza)
const poli = (p: P[]) => `M${p.map(pt).join('L')}z`
/** Elipsă cu centrul pe raza r, la unghiul a, culcată după unghiul `rot`. */
const elipsa = (a: number, r: number, lung: number, lat: number, rot: number) => {
  const [x, y] = la(a, r)
  const [dx, dy] = [lung * Math.cos(rot), lung * Math.sin(rot)]
  const g = n((rot * 180) / Math.PI)
  return `M${pt([x - dx, y - dy])}A${n(lung)} ${n(lat)} ${g} 1 0 ${pt([x + dx, y + dy])}A${n(lung)} ${n(lat)} ${g} 1 0 ${pt([x - dx, y - dy])}z`
}
/** Petală ascuțită la ambele capete, de la raza r0 la R, cu lățimea dată în grade. */
const petala = (a: number, r0: number, R: number, lat: number) => {
  const m = (r0 + R) / 2
  return `M${pt(la(a, r0))}Q${pt(la(a - grad(lat), m))} ${pt(la(a, R))}Q${pt(la(a + grad(lat), m))} ${pt(la(a, r0))}z`
}
/** Braț curbat ca o virgulă: subțire la centru, rotunjit la capăt. */
const virgula = (a: number, r0: number, R: number, rasucire: number, cap: number) => {
  const t = a + grad(rasucire)
  const [c1, c2] = [la(t - grad(cap / 2), R), la(t + grad(cap / 2), R)]
  const r = n((R * Math.sin(grad(cap / 2))) * 1.05)
  return `M${pt(la(a, r0))}Q${pt(la(a + grad(rasucire * 0.2), R * 0.7))} ${pt(c1)}A${r} ${r} 0 0 1 ${pt(c2)}Q${pt(la(a + grad(rasucire * 0.5 + cap * 0.6), R * 0.5))} ${pt(la(a, r0))}z`
}
/** Bucată de inel între razele r1 < r2, de la unghiul a1 la a2 (grade). */
const arc = (a1: number, a2: number, r1: number, r2: number) => {
  const mare = Math.abs(a2 - a1) > 180 ? 1 : 0
  return `M${pt(la(grad(a1), r2))}A${r2} ${r2} 0 ${mare} 1 ${pt(la(grad(a2), r2))}L${pt(la(grad(a2), r1))}A${r1} ${r1} 0 ${mare} 0 ${pt(la(grad(a1), r1))}z`
}
/** Contur cu lobi rotunjiți (floare), pe raza r, cu `cati` lobi. */
const lobi = (cati: number, r: number, bombat: number) => {
  const p = Array.from({ length: cati + 1 }, (_, i) => la(grad(-90 + (i * 360) / cati + 180 / cati), r))
  const raza = n(bombat)
  return `M${pt(p[0])}` + p.slice(1).map((q) => `A${raza} ${raza} 0 0 1 ${pt(q)}`).join('') + 'z'
}
/** Vârf de săgeată cu crestătură, la raza r și unghiul a, îndreptat de-a lungul cercului. */
const sageata = (a: number, r: number, m: number) => {
  const [x, y] = la(a, r)
  const [tx, ty] = [-Math.sin(a), Math.cos(a)]
  const [nx, ny] = [Math.cos(a), Math.sin(a)]
  const q = (u: number, v: number): P => [x + (tx * u + nx * v) * m, y + (ty * u + ny * v) * m]
  return poli([q(3, 0), q(-2.2, 2.6), q(-0.8, 0), q(-2.2, -2.6)])
}
/** Gobo-uri obișnuite pe beam-uri, în ordinea roții; o configurație cu mai multe le reia de la capăt. */
export const GOBOURI_STANDARD = [
  // 1. Inel.
  cerc(12, 12, 10) + cerc(12, 12, 6.6),
  // 2. Buline: una în mijloc și șase în jur.
  cerc(12, 12, 2) + roata(6, (a) => cercLa(a, 6.6, 2)),
  // 3. Stea cu cinci colțuri.
  poli(Array.from({ length: 10 }, (_, i) => la(grad(-90 + i * 36), i % 2 ? 4.2 : 10.2))),
  // 4. Trei triunghiuri spre centru.
  roata(3, (a) => poli([la(a, 3), la(a - grad(22), 10), la(a + grad(22), 10)])),
  // 5. Dungi.
  [4, 8, 12, 16, 20].map((x) => poli([[x - 1.3, 3], [x + 1.3, 3], [x + 1.3, 21], [x - 1.3, 21]])).join(''),
  // 6. Floare cu șase petale.
  roata(6, (a) => petala(a, 2, 10.2, 22)) + cerc(12, 12, 1.6),
  // 7. Vârtej cu șase brațe.
  roata(6, (a) => virgula(a, 1.6, 9.8, 60, 22)),
  // 8. Cruce.
  poli([[10, 2.5], [14, 2.5], [14, 10], [21.5, 10], [21.5, 14], [14, 14], [14, 21.5], [10, 21.5], [10, 14], [2.5, 14], [2.5, 10], [10, 10]]),
  // 9. Cerc din opt bucăți.
  roata(8, (_, i) => arc(i * 45 + 6, i * 45 + 39, 6.4, 10.2)),
  // 10. Patru săgeți rotite.
  roata(4, (a) => sageata(a, 6.4, 1.5)),
  // 11. Floare rotundă cu opt lobi și gaură în mijloc.
  lobi(8, 8.4, 3.4) + cerc(12, 12, 3),
  // 12. Boabe în spirală.
  roata(3, (a) => [0, 1, 2].map((j) => elipsa(a + grad(j * 40), 3 + j * 3, 1.2 + j * 0.5, 0.9 + j * 0.35, a + grad(j * 40) + 1.9)).join('')),
]
