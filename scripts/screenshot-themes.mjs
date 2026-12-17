// Screenshots a page of the app in light and dark, and refuses to save a pair that is the same
// rendering. Run it against the built app: `vite preview` on 4173 and the server on 8000.
//
//   node scripts/screenshot-themes.mjs /offers offers
//
// It sets the theme explicitly (the `dark` class on <html>, which the stylesheet's dark variant
// reads), reads the computed body background after each switch, and exits non-zero when the two
// backgrounds are equal - the failure that let a "light" pair be a second dark pair once already.
import fs from 'node:fs'

const path = process.argv[2] ?? '/offers'
const name = process.argv[3] ?? 'page'
const base = process.env.APP_URL ?? 'http://127.0.0.1:4173'
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

const target = await (await fetch('http://127.0.0.1:9222/json/new?about:blank', { method: 'PUT' })).json()
const ws = new WebSocket(target.webSocketDebuggerUrl)
await new Promise((res) => (ws.onopen = res))
let id = 0
const pending = new Map()
ws.onmessage = (e) => {
  const m = JSON.parse(e.data)
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m)
    pending.delete(m.id)
  }
}
const send = (method, params = {}) =>
  new Promise((res) => {
    const i = ++id
    pending.set(i, res)
    ws.send(JSON.stringify({ id: i, method, params }))
  })
const evaluate = async (expression) =>
  (await send('Runtime.evaluate', { expression, returnByValue: true })).result.result.value

await send('Page.enable')
await send('Page.navigate', { url: `${base}${path}` })
await sleep(6000)

async function capture(theme) {
  const background = await evaluate(
    theme === 'dark'
      ? "document.documentElement.classList.add('dark'), getComputedStyle(document.body).backgroundColor"
      : "document.documentElement.classList.remove('dark'), getComputedStyle(document.body).backgroundColor",
  )
  await sleep(600)
  const shot = await send('Page.captureScreenshot', { format: 'png' })
  const bytes = Buffer.from(shot.result.data, 'base64')
  fs.writeFileSync(`/downloads/${name}-${theme}.png`, bytes)
  return { background, bytes }
}

const light = await capture('light')
const dark = await capture('dark')
const text = await evaluate('document.body.innerText')

console.log(`${name}: light background ${light.background}, dark background ${dark.background}`)
console.log(text.slice(0, 300))

if (light.background === dark.background) {
  if (process.argv.includes('--single-palette')) {
    // The app defines one palette, so there is no second rendering to prove. Keep one frame and say
    // so, rather than filing the same picture twice under two names.
    fs.rmSync(`/downloads/${name}-light.png`, { force: true })
    fs.renameSync(`/downloads/${name}-dark.png`, `/downloads/${name}.png`)
    console.log(`${name}: single palette (${light.background}) - saved one frame as ${name}.png`)
    ws.close()
    process.exit(0)
  }

  console.error(`${name}: the two captures render the same background (${light.background}) - theme switch failed. If the app has one palette on purpose, pass --single-palette.`)
  process.exit(1)
}
if (light.bytes.equals(dark.bytes)) {
  console.error(`${name}: the two captures are byte-identical - theme switch failed`)
  process.exit(1)
}
console.log(`${name}: ok, light and dark differ`)
ws.close()
