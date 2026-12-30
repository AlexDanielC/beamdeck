// Desenele gobo-urilor, după pozele de pe beam-urile reale. Pătrat de 24, centrul în (12, 12), umplute „evenodd”:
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
/** Volută: arc subțire în jurul punctului (cx, cy), terminat cu un cârlig rotund. */
const voluta = (cx: number, cy: number, r: number, a1: number, a2: number, gros: number) => {
  const p = (a: number, q: number): P => [cx + q * Math.cos(grad(a)), cy + q * Math.sin(grad(a))]
  const mare = a2 - a1 > 180 ? 1 : 0
  const [e1, e2] = [p(a2, r), p(a2, r - gros)]
  return `M${pt(p(a1, r))}A${r} ${r} 0 ${mare} 1 ${pt(e1)}A${n(gros / 2)} ${n(gros / 2)} 0 0 1 ${pt(e2)}A${n(r - gros)} ${n(r - gros)} 0 ${mare} 0 ${pt(p(a1, r - gros))}z` + cerc(...p(a1 + 25, r * 0.45), gros * 0.9)
}
/** Vârf de săgeată cu crestătură, la raza r și unghiul a, îndreptat de-a lungul cercului. */
const sageata = (a: number, r: number, m: number) => {
  const [x, y] = la(a, r)
  const [tx, ty] = [-Math.sin(a), Math.cos(a)]
  const [nx, ny] = [Math.cos(a), Math.sin(a)]
  const q = (u: number, v: number): P => [x + (tx * u + nx * v) * m, y + (ty * u + ny * v) * m]
  return poli([q(3, 0), q(-2.2, 2.6), q(-0.8, 0), q(-2.2, -2.6)])
}
const rot = ([x, y]: P, g: number): P => {
  const [c, s] = [Math.cos(grad(g)), Math.sin(grad(g))]
  return [12 + (x - 12) * c - (y - 12) * s, 12 + (x - 12) * s + (y - 12) * c]
}

export const GOBOURI = [
  // 1. Cercul plin: pe beam-urile noastre arată la fel ca fără gobo.
  cerc(12, 12, 10),
  // 2. Inel cu o morișcă de patru petale și un punct în mijloc.
  cerc(12, 12, 10.5) + cerc(12, 12, 8.8) + roata(4, (a) => virgula(a, 2.8, 7.4, 60, 34)) + cerc(12, 12, 1.6),
  // 3. Vârtej cu opt brațe subțiri.
  roata(8, (a) => virgula(a, 1.4, 10.4, 75, 14)),
  // 4. Disc cu ornamente florale (volute) decupate.
  cerc(12, 12, 10) +
    voluta(8.6, 9, 3, 150, 400, 0.8) + voluta(15.4, 8.6, 2.6, -40, 200, 0.8) + voluta(8.4, 15.4, 2.5, 60, 300, 0.75) +
    voluta(15.2, 15.6, 2.8, 200, 450, 0.8) + elipsa(0, 0, 1.4, 0.55, grad(-50)),
  // 5. Disc cu un cap de tigru decupat: ochi, nas, gură și dungi.
  cerc(12, 12, 10) +
    poli([[7.2, 9.6], [10.2, 10.2], [9.6, 11.2], [7.6, 10.8]]) + poli([[16.8, 9.6], [13.8, 10.2], [14.4, 11.2], [16.4, 10.8]]) +
    poli([[10.6, 13.2], [13.4, 13.2], [12, 14.8]]) +
    'M9 16.4Q12 18.6 15 16.4L14.6 17.4Q12 19.2 9.4 17.4z' +
    poli([[11.4, 4.2], [12.6, 4.2], [12.2, 8.2], [11.8, 8.2]]) + poli([[9, 5], [10, 4.6], [10.8, 8], [10.3, 8.2]]) + poli([[15, 5], [14, 4.6], [13.2, 8], [13.7, 8.2]]) +
    poli([[3.6, 12], [7.4, 12.6], [7.2, 13.2], [3.8, 13]]) + poli([[20.4, 12], [16.6, 12.6], [16.8, 13.2], [20.2, 13]]) +
    poli([[4.4, 15.2], [7.6, 14.6], [7.8, 15.2], [4.8, 16.2]]) + poli([[19.6, 15.2], [16.4, 14.6], [16.2, 15.2], [19.2, 16.2]]),
  // 6. Floare mare cu opt lobi și nervuri decupate.
  lobi(8, 8.4, 3.4) + roata(8, (a) => petala(a, 3.4, 8.6, 9)) + roata(8, (a) => cercLa(a + grad(22.5), 7.3, 0.9)) + cerc(12, 12, 2.1) + cerc(12, 12, 1.1),
  // 7. Morișcă cu șapte brațe groase, ca niște lacrimi curbate.
  roata(7, (a) => virgula(a, 1.8, 8.8, 38, 30)),
  // 8. Patru săgeți rotite, ca o morișcă.
  roata(4, (a) => sageata(a, 6.4, 1.5)),
  // 9. Trei cârlige mari, rotite, cu un ciorchine în mijloc.
  roata(3, (a) => virgula(a, 3.4, 9.2, 105, 46)) + roata(3, (a) => cercLa(a, 1.7, 1.15), 30),
  // 10. Spirală din boabe, care cresc spre margine.
  roata(4, (a) => [0, 1, 2, 3].map((j) => elipsa(a + grad(j * 34), 2.6 + j * 2.35, 1.05 + j * 0.45, 0.75 + j * 0.3, a + grad(j * 34) + 1.9)).join('')),
  // 11. Buline: una în mijloc, un rând de șase și unul de doisprezece.
  cerc(12, 12, 1.7) + roata(6, (a) => cercLa(a, 4.9, 1.6)) + roata(12, (a) => cercLa(a, 9.1, 1.55), -75),
  // 12. Floare cu opt petale ascuțite și un punct în mijloc.
  roata(8, (a) => petala(a, 3.3, 10.4, 24)) + cerc(12, 12, 1.9),
]
