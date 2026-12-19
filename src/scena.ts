// Simulatorul: 4 beam-uri pe schelă, desenate din semnalul DMX.
// Ținut intenționat ușor: fără umbre, fără texturi, desenează doar când se schimbă ceva.
import * as T from 'three'
import type { Lumina, Profil } from './motor'

const RAD = Math.PI / 180
const INALTIME = 4
const SALA = { x: 9, fata: 11, spate: -4, sus: 7 }

const varf = /* glsl */ `
  varying float lung; varying vec3 n; varying vec3 spre;
  void main() {
    lung = uv.y;
    vec4 p = modelViewMatrix * vec4(position, 1.0);
    n = normalMatrix * normal; spre = -p.xyz;
    gl_Position = projectionMatrix * p;
  }`
const punct = /* glsl */ `
  uniform vec3 culoare; uniform float putere;
  varying float lung; varying vec3 n; varying vec3 spre;
  void main() {
    float miez = pow(abs(dot(normalize(n), normalize(spre))), 1.6);
    float a = miez * mix(0.16, 0.8, pow(lung, 3.0)) * putere;
    gl_FragColor = vec4(culoare * a, 1.0);
    #include <colorspace_fragment>
  }`
// Pata de lumină, cu margine moale.
const varfPata = /* glsl */ `
  varying vec2 p;
  void main() { p = uv * 2.0 - 1.0; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`
const punctPata = /* glsl */ `
  uniform vec3 culoare; uniform float putere; varying vec2 p;
  void main() {
    float r = length(p);
    float a = (smoothstep(0.55, 0.4, r) + 0.25 * pow(max(0.0, 1.0 - r), 2.0)) * putere;
    gl_FragColor = vec4(culoare * a, 1.0);
    #include <colorspace_fragment>
  }`

interface Cap { x: number; baza: T.MeshLambertMaterial; pan: T.Group; cap: T.Group; con: T.Mesh; lentila: T.Mesh; pata: T.Mesh; mat: T.ShaderMaterial }

export class Scena {
  private randare: T.WebGLRenderer
  private scena = new T.Scene()
  private camera = new T.PerspectiveCamera(46, 1, 0.1, 60)
  private capete: Cap[] = []
  private cerere = 0
  private observator: ResizeObserver

  constructor(private gazda: HTMLElement, private profil: Profil, cate: number, alege: (i: number, adauga: boolean) => void) {
    this.randare = new T.WebGLRenderer({ antialias: true, powerPreference: 'low-power' })
    this.randare.setPixelRatio(1)
    gazda.appendChild(this.randare.domElement)
    this.camera.position.set(0, 2.1, 12.5)
    this.camera.lookAt(0, 2.5, 0)
    this.decor()
    for (let i = 0; i < cate; i++) this.capete.push(this.beam((i - (cate - 1) / 2) * 1.9))
    const panza = this.randare.domElement
    panza.addEventListener('pointermove', (e) => { panza.style.cursor = this.laPunct(e) < 0 ? '' : 'pointer' })
    panza.addEventListener('pointerdown', (e) => {
      const i = this.laPunct(e)
      if (i >= 0 && e.button === 0) alege(i, e.ctrlKey || e.shiftKey)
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

    // Schela: două picioare și grinda pe care sunt prinse beam-urile.
    const metal = new T.MeshLambertMaterial({ color: '#6b7480' })
    const bara = (lungime: number, x: number, y: number, z: number, orizontal: boolean) => {
      const b = new T.Mesh(new T.CylinderGeometry(0.028, 0.028, lungime, 8), metal)
      if (orizontal) b.rotation.z = Math.PI / 2
      b.position.set(x, y, z)
      this.scena.add(b)
    }
    for (const dy of [0, 0.26]) for (const dz of [-0.13, 0.13]) bara(7.8, 0, INALTIME + 0.12 + dy, dz, true)
    for (const x of [-3.9, 3.9])
      for (const dx of [-0.13, 0.13]) for (const dz of [-0.13, 0.13]) bara(INALTIME + 0.4, x + dx, INALTIME / 2 + 0.2, dz, false)
  }

  private beam(x: number): Cap {
    const corp = new T.MeshLambertMaterial({ color: '#2c323a' })
    const matBaza = corp.clone()
    const baza = new T.Mesh(new T.BoxGeometry(0.42, 0.16, 0.36), matBaza)
    baza.position.set(x, INALTIME, 0)
    this.scena.add(baza)

    const pan = new T.Group()
    pan.position.set(x, INALTIME - 0.08, 0)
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
    const uniforms = { culoare: { value: new T.Color() }, putere: { value: 0 } }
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
    this.scena.add(pan, pata)
    return { x, baza: matBaza, pan, cap, con, lentila, pata, mat }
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
      const d = ecran(new T.Vector3(c.x, INALTIME - 0.3, 0)).distanceTo(m)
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
      // Pan mai mare = spre dreapta, văzut din sală (de confirmat pe aparat).
      c.pan.rotation.y = l.pan * RAD - Math.PI
      c.cap.rotation.x = -(l.tilt - this.profil.tilt_grade / 2) * RAD
      c.pan.updateMatrixWorld(true)
      const o = c.con.getWorldPosition(new T.Vector3())
      const d = new T.Vector3(0, -1, 0).transformDirection(c.con.matrixWorld)
      const { t, n } = this.lovitura(o, d)
      const aprins = l.intensitate > 0
      c.con.visible = c.pata.visible = aprins
      c.con.scale.set(1, t, 1)
      c.mat.uniforms.culoare.value.set(l.hex)
      c.mat.uniforms.putere.value = l.intensitate
      ;(c.lentila.material as T.MeshBasicMaterial).color.set(l.hex).multiplyScalar(0.06 + 0.94 * l.intensitate)
      c.pata.position.copy(o).addScaledVector(d, t).addScaledVector(n, 0.02 + i * 0.002)
      c.pata.lookAt(c.pata.position.clone().add(n))
    })
    this.cere()
  }

  private cere() {
    if (!this.cerere) this.cerere = requestAnimationFrame(() => { this.cerere = 0; this.randare.render(this.scena, this.camera) })
  }

  private dimensiune() {
    const { clientWidth: w, clientHeight: h } = this.gazda
    if (!w || !h) return
    this.randare.setSize(w, h)
    this.camera.aspect = w / h
    // Toată schela rămâne în cadru și când fereastra e îngustă.
    this.camera.fov = Math.min(80, Math.max(42, (2 * Math.atan(5.1 / 12.5 / this.camera.aspect)) / RAD))
    this.camera.updateProjectionMatrix()
    this.cere()
  }

  opreste() {
    cancelAnimationFrame(this.cerere)
    this.observator.disconnect()
    this.randare.dispose()
    this.randare.forceContextLoss()
    this.randare.domElement.remove()
  }
}
