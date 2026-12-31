// Simulatorul: 4 beam-uri pe schelă, desenate din semnalul DMX.
// Ținut intenționat ușor: fără umbre, fără texturi, desenează doar când se schimbă ceva.
import * as T from 'three'
import type { Lumina, LuminaWash, Montaj } from './motor'

const RAD = Math.PI / 180
const INALTIME = 4
const CASE = { sus: 0.75, z: 1.9 }
const SALA = { x: 9, fata: 11, spate: -4, sus: 7 }

const varf = /* glsl */ `
  uniform float larg;
  varying float lung; varying float jur; varying vec3 n; varying vec3 spre;
  void main() {
    lung = uv.y; jur = uv.x;
    vec3 loc = position;
    loc.xz *= mix(larg, 1.0, uv.y);
    vec4 p = modelViewMatrix * vec4(loc, 1.0);
    n = normalMatrix * normal; spre = -p.xyz;
    gl_Position = projectionMatrix * p;
  }`
const punct = /* glsl */ `
  uniform vec3 culoare; uniform vec3 culoare2; uniform bool jumatati;
  uniform float putere; uniform float larg; uniform float dungi; uniform float rot;
  varying float lung; varying float jur; varying vec3 n; varying vec3 spre;
  void main() {
    float miez = pow(abs(dot(normalize(n), normalize(spre))), 1.6);
    float a = miez * mix(0.16, 0.8, pow(lung, 3.0)) * putere / sqrt(larg);
    // Gobo-ul și prisma împart fasciculul în raze.
    if (dungi > 0.0) a *= 0.25 + 1.1 * smoothstep(0.0, 0.8, sin((jur + rot) * 6.2832 * dungi));
    // Roata oprită între două culori: jumătate de fascicul din fiecare.
    gl_FragColor = vec4((jumatati && jur < 0.5 ? culoare2 : culoare) * a, 1.0);
    #include <colorspace_fragment>
  }`
// Pata de lumină, cu margine moale.
const varfPata = /* glsl */ `
  varying vec2 p;
  void main() { p = uv * 2.0 - 1.0; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`
const punctPata = /* glsl */ `
  uniform vec3 culoare; uniform vec3 culoare2; uniform bool jumatati;
  uniform float putere; uniform float larg; uniform float moale; uniform float rot; uniform float tremur;
  uniform bool prisma; uniform bool areGobo; uniform sampler2D gobo; varying vec2 p;
  float pata(vec2 q) {
    float r = length(q);
    if (areGobo && moale < 0.5) return r < 0.55 ? texture2D(gobo, q / 1.1 + vec2(0.5 + tremur, 0.5)).r : 0.0;
    return smoothstep(0.55, mix(0.4, 0.0, moale), r) + 0.25 * pow(max(0.0, 1.0 - r), 2.0);
  }
  void main() {
    float a = 0.0;
    if (prisma) {
      for (int k = 0; k < 8; k++) {
        float u = (float(k) / 8.0 + rot) * 6.2832;
        a += pata((p - 0.4 * vec2(cos(u), sin(u))) * 5.0) * 0.6;
      }
    } else a = pata(p);
    a *= putere;
    gl_FragColor = vec4((jumatati && p.x < 0.0 ? culoare2 : culoare) * a, 1.0);
    #include <colorspace_fragment>
  }`

/**
 * Motoarele capului, ca la un beam adevărat: pornesc, accelerează până la viteza maximă și frânează înainte să ajungă.
 * Viteza se potrivește cu cea după care motorul așteaptă să aprindă lumina la loc după blackout.
 */
const VITEZA_MAX = 250
const ACCELERATIE = 2500

/** Un loc pe schelă, de la stânga la dreapta: un beam sau un wash, după numărul lui. */
export type LocScena = { beam: number } | { wash: number }
/** Wash-ul bate larg, în jos și spre sală, la unghiul ăsta față de verticală. */
const UNGHI_WASH = 32 * RAD
interface Wash { lentila: T.MeshBasicMaterial; con: T.MeshBasicMaterial; pata: T.MeshBasicMaterial; lumina?: LuminaWash }

interface Cap {
  lumina?: Lumina; culoare: string; rot: number
  /** Unde stă capul acum (lateral, înălțime), pe drumul spre ce cere semnalul, și cât de repede merge. */
  poz?: [number, number]; vit: [number, number]
  peCase: boolean; baza: T.MeshLambertMaterial; pan: T.Group; cap: T.Group; con: T.Mesh; lentila: T.Mesh; pata: T.Mesh; mat: T.ShaderMaterial }

export class Scena {
  private randare: T.WebGLRenderer
  private scena = new T.Scene()
  private camera = new T.PerspectiveCamera(46, 1, 0.1, 60)
  private capete: Cap[] = []
  private washuri: Wash[] = []
  /** Tot ce ține de montaj: schela, case-urile și beam-urile. */
  private montaj = new T.Group()
  private asezare = ''
  private cerere = 0
  private ultimaClipa = 0
  private gobouri: T.Texture[] = []
  /** Culorile de pe roată, în ordine, pentru roata care se rotește singură. */
  culori: string[] = []
  /** Desenele gobo-urilor configurației (cale SVG), în ordinea roții. */
  private desene: string[] = []
  set gobo(desene: string[]) {
    if (desene.join('|') === this.desene.join('|')) return
    this.desene = desene
    this.gobouri.forEach((g) => g?.dispose())
    this.gobouri = []
  }
  private observator: ResizeObserver

  constructor(private gazda: HTMLElement, alege: (i: number) => void) {
    this.randare = new T.WebGLRenderer({ antialias: true, powerPreference: 'low-power' })
    this.randare.setPixelRatio(1)
    gazda.appendChild(this.randare.domElement)
    this.camera.position.set(0, 2.1, 12.5)
    this.camera.lookAt(0, 2.5, 0)
    this.decor()
    this.scena.add(this.montaj)
    const panza = this.randare.domElement
    panza.addEventListener('pointermove', (e) => { panza.style.cursor = this.laPunct(e) < 0 ? '' : 'pointer' })
    panza.addEventListener('pointerdown', (e) => {
      const i = this.laPunct(e)
      if (i >= 0 && e.button === 0) alege(i)
    })
    this.observator = new ResizeObserver(() => this.dimensiune())
    this.observator.observe(gazda)
    this.dimensiune()
  }

  private decor() {
    this.scena.background = new T.Color('#07080a')
    this.scena.fog = new T.Fog('#07080a', 14, 30)
    this.scena.add(new T.HemisphereLight('#d5dbe4', '#4a4f57', 3))
    const podea = new T.Mesh(
      new T.PlaneGeometry(40, 40),
      new T.MeshLambertMaterial({ color: '#15181c' }),
    )
    podea.rotation.x = -Math.PI / 2
    const scenaJoasa = new T.Mesh(
      new T.BoxGeometry(8.6, 0.4, 3),
      new T.MeshLambertMaterial({ color: '#22272e' }),
    )
    scenaJoasa.position.set(0, 0.2, -0.6)
    this.scena.add(podea, scenaJoasa)
  }

  /** Pune aparatele pe schelă sau pe case, în ordinea de pe schelă. Reface desenul doar dacă s-a schimbat așezarea. */
  aranjeaza(montaje: Montaj[], ordine?: LocScena[]) {
    // Fără ordine (sau cu beam-uri lipsă din ea), beam-urile stau în ordinea numerelor.
    const locuri = (ordine ?? []).filter((l) => !('beam' in l) || l.beam < montaje.length)
    for (let i = 0; i < montaje.length; i++) if (!locuri.some((l) => 'beam' in l && l.beam === i)) locuri.push({ beam: i })
    const asezare = locuri.map((l) => ('beam' in l ? (montaje[l.beam].pe_case ? 'c' : 's') + l.beam : 'w' + l.wash)).join(' ')
    if (asezare === this.asezare) return
    this.asezare = asezare
    this.montaj.traverse((o) => {
      if (o instanceof T.Mesh) { o.geometry.dispose(); (o.material as T.Material).dispose() }
    })
    this.montaj.clear()
    // Până la 5 aparate, la 1,9 m unul de altul; mai multe se strâng, ca rândul să încapă tot în imagine.
    const n = locuri.length
    const pas = n > 1 ? Math.min(1.9, 7.6 / (n - 1)) : 0
    const x = (l: LocScena) => (locuri.indexOf(l) - (n - 1) / 2) * pas
    if (/[sw]/.test(asezare)) this.schela(n > 2 ? Math.max(3.9, (pas * (n - 1)) / 2 + 1.05) : 2.2)
    this.capete = montaje.map((m, i) => this.beam(x(locuri.find((l) => 'beam' in l && l.beam === i)!), m.pe_case))
    const washuri = locuri.filter((l): l is { wash: number } => 'wash' in l)
    this.washuri = []
    for (const l of washuri) this.washuri[l.wash] = this.wash(x(l))
  }

  /** Wash-ul: o cutie prinsă de schelă, cu lumina largă în jos și spre sală. */
  private wash(x: number): Wash {
    const aparat = new T.Group()
    aparat.position.set(x, INALTIME, 0)
    const corp = new T.MeshLambertMaterial({ color: '#2c323a' })
    const prindere = new T.Mesh(new T.BoxGeometry(0.06, 0.2, 0.06), corp)
    prindere.position.y = -0.1
    const cutie = new T.Group()
    cutie.position.y = -0.36
    // Spre sală (+z): rotirea negativă pe x duce jos-ul spre public.
    cutie.rotation.x = -UNGHI_WASH
    const carcasa = new T.Mesh(new T.BoxGeometry(0.56, 0.24, 0.34), corp)
    const lentila = new T.MeshBasicMaterial({ color: '#0d0f12' })
    const fata = new T.Mesh(new T.PlaneGeometry(0.5, 0.3), lentila)
    fata.rotation.x = Math.PI / 2
    fata.position.y = -0.125
    cutie.add(carcasa, fata)
    aparat.add(prindere, cutie)
    // Lumina: un con larg și transparent până la podea, plus pata de pe ring.
    const lumina = () => new T.MeshBasicMaterial({ transparent: true, depthWrite: false, blending: T.AdditiveBlending, opacity: 0, side: T.DoubleSide })
    const lung = (INALTIME - 0.36) / Math.cos(UNGHI_WASH)
    const matCon = lumina()
    const con = new T.Mesh(new T.CylinderGeometry(0.24, lung * Math.tan(22 * RAD), lung, 32, 1, true).translate(0, -lung / 2, 0), matCon)
    con.position.y = -0.48
    con.frustumCulled = false
    cutie.add(con)
    const matPata = lumina()
    matPata.side = T.FrontSide
    const pata = new T.Mesh(new T.CircleGeometry(1, 40), matPata)
    pata.rotation.x = -Math.PI / 2
    pata.scale.set(lung * Math.tan(22 * RAD), lung * Math.tan(22 * RAD) / Math.cos(UNGHI_WASH), 1)
    pata.position.set(x, 0.03, (INALTIME - 0.36) * Math.tan(UNGHI_WASH))
    this.montaj.add(aparat, pata)
    return { lentila, con: matCon, pata: matPata }
  }

  /** Culoarea și puterea fiecărui wash, din semnalul trimis. */
  deseneazaWash(lumini: LuminaWash[]) {
    lumini.forEach((l, j) => { const w = this.washuri[j]; if (w) { w.lumina = l; this.aprindeWash(w, l.intensitate) } })
    this.cere()
  }

  private aprindeWash(w: Wash, cat: number) {
    const c = new T.Color(w.lumina?.hex ?? '#000000')
    w.lentila.color.copy(c).multiplyScalar(0.05 + 0.95 * cat)
    w.con.color.copy(c)
    w.con.opacity = 0.13 * cat
    w.pata.color.copy(c)
    w.pata.opacity = 0.42 * cat
  }

  /** Schela: două picioare și grinda pe care sunt prinse beam-urile. */
  private schela(jumatate: number) {
    const metal = new T.MeshLambertMaterial({ color: '#6b7480' })
    const bara = (lungime: number, x: number, y: number, z: number, orizontal: boolean) => {
      const b = new T.Mesh(new T.CylinderGeometry(0.028, 0.028, lungime, 8), metal)
      if (orizontal) b.rotation.z = Math.PI / 2
      b.position.set(x, y, z)
      this.montaj.add(b)
    }
    for (const dy of [0, 0.26]) for (const dz of [-0.13, 0.13]) bara(jumatate * 2, 0, INALTIME + 0.12 + dy, dz, true)
    for (const x of [-jumatate, jumatate])
      for (const dx of [-0.13, 0.13]) for (const dz of [-0.13, 0.13]) bara(INALTIME + 0.4, x + dx, INALTIME / 2 + 0.2, dz, false)
  }

  private beam(x: number, peCase: boolean): Cap {
    // Totul e construit atârnat; pe case, ansamblul se răstoarnă cu meniul tot spre public.
    const aparat = new T.Group()
    aparat.position.set(x, peCase ? CASE.sus + 0.08 : INALTIME, peCase ? CASE.z : 0)
    if (peCase) aparat.rotation.z = Math.PI

    const corp = new T.MeshLambertMaterial({ color: '#2c323a' })
    const matBaza = corp.clone()
    const baza = new T.Mesh(new T.BoxGeometry(0.42, 0.16, 0.36), matBaza)
    const meniu = new T.Mesh(new T.PlaneGeometry(0.16, 0.07), new T.MeshBasicMaterial({ color: '#5f86a8' }))
    meniu.position.z = 0.185
    aparat.add(baza, meniu)
    if (peCase) {
      const lada = new T.Mesh(new T.BoxGeometry(0.75, CASE.sus, 0.6), new T.MeshLambertMaterial({ color: '#3a4049' }))
      lada.position.set(x, CASE.sus / 2, CASE.z)
      this.montaj.add(lada)
    }

    const pan = new T.Group()
    pan.position.y = -0.08
    const cap = new T.Group()
    cap.position.y = -0.36
    for (const dx of [-0.2, 0.2]) {
      const brat = new T.Mesh(new T.BoxGeometry(0.06, 0.42, 0.18), corp)
      brat.position.set(dx, -0.2, 0)
      pan.add(brat)
    }
    const tub = new T.Mesh(new T.CylinderGeometry(0.15, 0.13, 0.46, 16), corp)
    const lentila = new T.Mesh(new T.CircleGeometry(0.125, 20), new T.MeshBasicMaterial())
    lentila.rotation.x = Math.PI / 2
    lentila.position.y = -0.235
    const uniforms = {
      culoare: { value: new T.Color() }, culoare2: { value: new T.Color() }, jumatati: { value: false }, putere: { value: 0 }, larg: { value: 1 }, dungi: { value: 0 }, rot: { value: 0 }, tremur: { value: 0 },
      moale: { value: 0 }, prisma: { value: false }, areGobo: { value: false }, gobo: { value: null as T.Texture | null },
    }
    const lumina = (vertexShader: string, fragmentShader: string, side: T.Side) =>
      new T.ShaderMaterial({
        vertexShader, fragmentShader, uniforms, side,
        transparent: true, depthWrite: false, blending: T.AdditiveBlending,
      })
    const mat = lumina(varf, punct, T.DoubleSide)
    // Con cu vârful la lentilă, lung de 1 m; se întinde până unde lovește lumina.
    const forma = new T.CylinderGeometry(0.1, 0.15, 1, 28, 1, true).translate(0, -0.5, 0)
    const con = new T.Mesh(forma, mat)
    con.position.y = -0.24
    con.frustumCulled = false
    cap.add(tub, lentila, con)
    pan.add(cap)

    const pata = new T.Mesh(
      new T.PlaneGeometry(0.62, 0.62),
      lumina(varfPata, punctPata, T.FrontSide),
    )
    aparat.add(pan)
    this.montaj.add(aparat, pata)
    return { culoare: 'ffffff', rot: 0, vit: [0, 0], peCase, baza: matBaza, pan, cap, con, lentila, pata, mat }
  }

  /** Beam-ul de sub mouse: întâi corpurile, apoi fasciculele. -1 dacă nu e niciunul. */
  private laPunct(e: PointerEvent) {
    const { clientWidth: w, clientHeight: h } = this.randare.domElement
    const ecran = (v: T.Vector3) => {
      v.project(this.camera)
      return new T.Vector2((v.x + 1) * 0.5 * w, (1 - v.y) * 0.5 * h)
    }
    const m = new T.Vector2(e.offsetX, e.offsetY)
    const metru = h / (2 * Math.tan((this.camera.fov / 2) * RAD))
    let ales = -1
    let celMaiAproape = Math.max(18, (0.42 * metru) / this.camera.position.z)
    this.capete.forEach((c, i) => {
      const d = ecran(c.cap.getWorldPosition(new T.Vector3())).distanceTo(m)
      if (d < celMaiAproape) { celMaiAproape = d; ales = i }
    })
    if (ales >= 0) return ales
    celMaiAproape = 1
    this.capete.forEach((c, i) => {
      if (!c.con.visible) return
      // Fasciculul e luat pe bucăți, ca perspectiva să nu-l deformeze.
      let inainte: { p: T.Vector2; raza: number } | undefined
      for (let k = 0; k <= 12; k++) {
        const loc = new T.Vector3(0, -k / 12, 0).applyMatrix4(c.con.matrixWorld)
        const departe = -loc.clone().applyMatrix4(this.camera.matrixWorldInverse).z
        if (departe < 0.3) break
        const acum = { raza: Math.max(9, (0.15 * metru) / departe), p: ecran(loc) }
        if (inainte) {
          const ab = acum.p.clone().sub(inainte.p)
          const t = Math.min(1, Math.max(0, m.clone().sub(inainte.p).dot(ab) / (ab.lengthSq() || 1)))
          const d = inainte.p.clone().addScaledVector(ab, t).distanceTo(m) / Math.max(acum.raza, inainte.raza)
          if (d < celMaiAproape) { celMaiAproape = d; ales = i }
        }
        inainte = acum
      }
    })
    return ales
  }

  /** Marchează pe schelă beam-urile comandate acum. */
  marcheaza(alese: number[]) {
    this.capete.forEach((c, i) => {
      const da = alese.includes(i)
      c.baza.color.set(da ? '#ffe7bd' : '#2c323a')
      c.baza.emissive.set(da ? '#6b5c3f' : '#000000')
    })
    this.cere()
  }

  /** Unde lovește raza podeaua, tavanul sau pereții. */
  private lovitura(o: T.Vector3, d: T.Vector3) {
    let t = 40
    const n = new T.Vector3(0, 1, 0)
    const plan = (axa: 'x' | 'y' | 'z', loc: number, sens: number) => {
      if (d[axa] * sens >= -1e-4) return
      const k = (loc - o[axa]) / d[axa]
      if (k > 0 && k < t) { t = k; n.set(0, 0, 0); n[axa] = sens }
    }
    plan('y', 0, 1); plan('y', SALA.sus, -1)
    plan('x', -SALA.x, 1); plan('x', SALA.x, -1)
    plan('z', SALA.spate, 1); plan('z', SALA.fata, -1)
    return { t, n }
  }

  deseneaza(lumini: Lumina[]) {
    lumini.forEach((l, i) => {
      const c = this.capete[i]
      if (!c) return
      c.lumina = l
      c.poz ??= [l.lateral, l.inaltime]
      c.con.visible = c.pata.visible = l.intensitate > 0
      this.coloreaza(c, l.hex, l.hex2)
      const u = c.mat.uniforms
      u.larg.value = (l.prisma ? 5 : 1) * (l.frost ? 1.7 : 1)
      u.dungi.value = l.frost ? 0 : l.prisma ? 8 : l.gobo ? 5 : 0
      u.moale.value = l.frost ? 1 : 0
      u.prisma.value = l.prisma
      u.areGobo.value = l.gobo > 0
      if (l.gobo) u.gobo.value = this.desen(l.gobo - 1)
      c.pata.scale.setScalar(u.larg.value)
      this.aprinde(c, l.intensitate)
      this.aseaza(c, i)
    })
    this.cere()
  }

  /** Întoarce capul în poziția în care e acum și pune fasciculul și pata de lumină unde cad. */
  private aseaza(c: Cap, i: number) {
    const [lateral, inaltime] = c.poz!
    c.pan.rotation.y = (c.peCase ? -lateral : lateral) * RAD
    c.cap.rotation.x = -(c.peCase ? 180 - inaltime : inaltime) * RAD
    c.pan.updateWorldMatrix(true, true)
    const o = c.con.getWorldPosition(new T.Vector3())
    const d = new T.Vector3(0, -1, 0).transformDirection(c.con.matrixWorld)
    const { t, n } = this.lovitura(o, d)
    c.con.scale.set(1, t, 1)
    c.pata.position.copy(o).addScaledVector(d, t).addScaledVector(n, 0.02 + i * 0.002)
    c.pata.lookAt(c.pata.position.clone().add(n))
  }

  /** Un pas al motoarelor spre poziția cerută; spune dacă încă se mișcă. */
  private misca(c: Cap, i: number, dt: number) {
    const l = c.lumina
    if (!l || !c.poz) return false
    const tinta = [l.lateral, l.inaltime]
    let merge = false
    for (const k of [0, 1]) {
      const rest = tinta[k] - c.poz[k]
      // Cât de repede poate merge acum ca să mai apuce să frâneze până la țintă.
      const dorit = Math.sign(rest) * Math.min(VITEZA_MAX, Math.sqrt(2 * ACCELERATIE * Math.abs(rest)))
      const schimbare = dorit - c.vit[k]
      c.vit[k] += Math.sign(schimbare) * Math.min(Math.abs(schimbare), ACCELERATIE * dt)
      c.poz[k] += c.vit[k] * dt
      if (Math.abs(tinta[k] - c.poz[k]) < 0.05 && Math.abs(c.vit[k]) < 8) { c.poz[k] = tinta[k]; c.vit[k] = 0 } else merge = true
    }
    this.aseaza(c, i)
    return merge
  }

  private coloreaza(c: Cap, hex: string, hex2: string | null) {
    const u = c.mat.uniforms
    u.culoare.value.set(hex)
    u.culoare2.value.set(hex2 ?? hex)
    u.jumatati.value = !!hex2
    // Lentila arată amestecul celor două.
    c.culoare = hex2 ? new T.Color(hex).lerp(new T.Color(hex2), 0.5).getHexString() : hex.slice(1)
  }

  private aprinde(c: Cap, cat: number) {
    c.mat.uniforms.putere.value = cat
    ;(c.lentila.material as T.MeshBasicMaterial).color.set('#' + c.culoare).multiplyScalar(0.06 + 0.94 * cat)
  }

  /** Desenul unui gobo, ca imagine alb-negru; se face o singură dată. */
  private desen(i: number) {
    return (this.gobouri[i] ??= (() => {
      const panza = document.createElement('canvas')
      panza.width = panza.height = 96
      const x = panza.getContext('2d')!
      x.fillStyle = '#000'; x.fillRect(0, 0, 96, 96)
      x.scale(4, 4); x.fillStyle = '#fff'
      x.fill(new Path2D(this.desene[i] ?? ''), 'evenodd')
      return new T.CanvasTexture(panza)
    })())
  }

  /** Ce se mișcă singur în aparat, fără ca semnalul să se schimbe: strobo, roata, rotirea prismei, gobo tremurat. */
  private anima(acum: number) {
    const dt = Math.min(0.1, (acum - this.ultimaClipa) / 1000)
    this.ultimaClipa = acum
    let merge = false
    // Pași mici, ca drumul să fie același și când laptopul desenează rar.
    const pasi = Math.max(1, Math.ceil(dt * 120))
    this.capete.forEach((c, i) => {
      for (let k = 0; k < pasi; k++) if (this.misca(c, i, dt / pasi)) merge = true
    })
    for (const c of this.capete) {
      const l = c.lumina
      if (!l || !l.intensitate) continue
      if (l.roata && this.culori.length) {
        // Pe roată, între două culori întregi trece o jumătate din fiecare.
        const n = this.culori.length
        const loc = ((acum / 1000) * l.roata) % n
        const k = Math.floor(loc)
        this.coloreaza(c, this.culori[k], loc - k < 0.5 ? null : this.culori[(k + 1) % n])
        if (!l.strobo) this.aprinde(c, l.intensitate)
      }
      if (l.strobo) this.aprinde(c, ((acum / 1000) * l.strobo) % 1 < 0.4 ? l.intensitate : 0)
      if (l.prisma) c.rot = (c.rot + l.rotire * 0.8 * dt) % 1
      c.mat.uniforms.rot.value = c.rot
      c.mat.uniforms.tremur.value = l.tremurat ? 0.12 * Math.sin(acum / 25) : 0
      merge ||= l.strobo > 0 || l.roata > 0 || l.tremurat || (l.prisma && l.rotire !== 0)
    }
    for (const w of this.washuri) {
      const l = w?.lumina
      if (!l?.strobo || !l.intensitate) continue
      this.aprindeWash(w, ((acum / 1000) * l.strobo) % 1 < 0.4 ? l.intensitate : 0)
      merge = true
    }
    return merge
  }

  private cere() {
    if (!this.cerere) this.cerere = requestAnimationFrame((acum) => {
      this.cerere = 0
      const merge = this.anima(acum)
      this.randare.render(this.scena, this.camera)
      if (merge) this.cere()
    })
  }

  private dimensiune() {
    const { clientWidth: w, clientHeight: h } = this.gazda
    if (!w || !h) return
    this.randare.setSize(w, h)
    this.camera.aspect = w / h
    // Toată schela rămâne în cadru și când fereastra e îngustă.
    this.camera.fov = Math.min(80, Math.max(35, (2 * Math.atan(5.1 / 12.5 / this.camera.aspect)) / RAD))
    this.camera.updateProjectionMatrix()
    this.cere()
  }

  opreste() {
    cancelAnimationFrame(this.cerere)
    this.observator.disconnect()
    this.gobouri.forEach((g) => g?.dispose())
    this.randare.dispose()
    this.randare.forceContextLoss()
    this.randare.domElement.remove()
  }
}
