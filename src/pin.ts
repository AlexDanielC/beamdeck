// PIN-ul de 4 cifre care deschide modul Editare. Se ține doar amprenta lui, nu cifrele.
const CHEIE = 'pin'

async function amprenta(pin: string) {
  const date = new TextEncoder().encode(`beamdeck:${pin}`)
  const h = new Uint8Array(await crypto.subtle.digest('SHA-256', date))
  return Array.from(h, (b) => b.toString(16).padStart(2, '0')).join('')
}

export const arePin = () => !!localStorage.getItem(CHEIE)
export async function punePin(pin: string) { localStorage.setItem(CHEIE, await amprenta(pin)) }
export async function pinBun(pin: string) { return localStorage.getItem(CHEIE) === (await amprenta(pin)) }
