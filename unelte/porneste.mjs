// Închide BeamDeck-ul deschis, pune versiunea nouă în loc și o pornește.
import { execFileSync, spawn } from 'node:child_process'
import { copyFileSync } from 'node:fs'
import { resolve } from 'node:path'

const NUME = 'BeamDeck.exe'
const zz = (ms) => new Promise((r) => setTimeout(r, ms))
const pornit = () => execFileSync('tasklist', ['/FI', `IMAGENAME eq ${NUME}`, '/NH'], { encoding: 'utf8' }).includes(NUME)
const inchide = (...extra) => { try { execFileSync('taskkill', ['/IM', NUME, ...extra], { stdio: 'ignore' }) } catch {} }

// Întâi frumos, ca aplicația să apuce să salveze; forțat doar dacă nu răspunde.
if (pornit()) inchide()
for (let i = 0; i < 20 && pornit(); i++) await zz(250)
if (pornit()) { inchide('/F'); await zz(500) }

copyFileSync('target/release/beamdeck.exe', NUME)
spawn(resolve(NUME), { detached: true, stdio: 'ignore' }).unref()
await zz(2500)
if (!pornit()) { console.error('BeamDeck nu a pornit.'); process.exit(1) }
console.log('BeamDeck rulează, versiunea nouă.')
