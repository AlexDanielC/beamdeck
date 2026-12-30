// Configurația unui aparat pentru un client: o copie pe numele lui, în folderul privat cu configurații.
//
//   npm run configuratie -- "<Model>" "<Client>" [--din "<Alt client>"]
//
// Folderul: Documente\BeamDeck-configuratii (sau BEAMDECK_CONFIGURATII), câte un subfolder pe model,
// cu fișiere „<Model> - <Client>.json”. Fără --din, pornește de la modelul de bază din profiluri/.
// Folderul nu intră niciodată în depozit: are numele clienților.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'

const radacina = path.resolve(import.meta.dirname, '..')
const folder = process.env.BEAMDECK_CONFIGURATII ?? path.join(os.homedir(), 'Documents', 'BeamDeck-configuratii')

const arg = process.argv.slice(2)
const i = arg.indexOf('--din')
const din = i >= 0 ? arg.splice(i, 2)[1] : null
const [model, client] = arg
if (!model || !client || (i >= 0 && !din)) {
  console.log('Folosire: npm run configuratie -- "<Model>" "<Client>" [--din "<Alt client>"]')
  console.log('Modele de bază: ' + baza().map((b) => b.nume).join(', '))
  process.exit(1)
}
// Numele de fișiere din Windows nu au voie să conțină câteva semne.
const curat = (s) => s.replace(/[<>:"/\\|?*]/g, '').trim()
const fisier = (c) => path.join(folder, curat(model), `${curat(model)} - ${curat(c)}.json`)

function baza() {
  return fs.readdirSync(path.join(radacina, 'profiluri'))
    .filter((f) => f.endsWith('.json'))
    .map((f) => ({ f: path.join(radacina, 'profiluri', f), nume: JSON.parse(fs.readFileSync(path.join(radacina, 'profiluri', f), 'utf8')).nume }))
}

let sursa
if (din) {
  sursa = fisier(din)
  if (!fs.existsSync(sursa)) { console.error(`Nu există: ${sursa}`); process.exit(1) }
} else {
  const b = baza().find((x) => x.nume.toLowerCase() === model.toLowerCase())
  if (!b) { console.error(`Nu există modelul de bază „${model}”. Sunt: ${baza().map((x) => x.nume).join(', ')}`); process.exit(1) }
  sursa = b.f
}

const tinta = fisier(client)
if (fs.existsSync(tinta)) { console.error(`Există deja, nu o suprascriu: ${tinta}`); process.exit(1) }
const c = JSON.parse(fs.readFileSync(sursa, 'utf8'))
c.pentru = client
// Semnătura se pune la livrare, cu unealta de licențe; o copie modificată nu o mai poate păstra.
delete c.semnatura
fs.mkdirSync(path.dirname(tinta), { recursive: true })
fs.writeFileSync(tinta, JSON.stringify(c, null, 2) + '\n')
console.log(`Gata: ${tinta}`)
console.log(`Pornită din: ${sursa}`)
