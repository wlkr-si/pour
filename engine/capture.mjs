import { spawn } from 'node:child_process'
import { lookup } from 'node:dns/promises'
import { once } from 'node:events'
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs'
import http from 'node:http'
import https from 'node:https'
import { BlockList } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'

const input = JSON.parse(readFileSync(0, 'utf8'))
const page = new URL(input.url)
const local = ['127.0.0.1', 'localhost'].includes(page.hostname)
const crawl = input.pages > 0
if (crawl && (!Number.isInteger(input.pages) || input.pages > 12 || (local && process.env.POUR_CRAWL_TEST_ORIGIN !== page.origin))) process.exit(1)
function route(raw) {
  const url = new URL(raw, page)
  if (url.origin !== page.origin || !['http:', 'https:'].includes(url.protocol) || url.username || url.password || url.href.length > 8192) throw Error()
  url.hash = ''
  return url.href
}
const blocked = new BlockList()
for (const cidr of ['0.0.0.0/8', '10.0.0.0/8', '100.64.0.0/10', '127.0.0.0/8', '169.254.0.0/16', '172.16.0.0/12', '192.0.0.0/24', '192.0.2.0/24', '192.88.99.0/24', '192.168.0.0/16', '198.18.0.0/15', '198.51.100.0/24', '203.0.113.0/24', '224.0.0.0/3']) {
  const [ip, bits] = cidr.split('/')
  blocked.addSubnet(ip, Number(bits))
}
let remaining = 32000000
let requests = 0
async function resource(url) {
  if (++requests > 128 || !['http:', 'https:'].includes(url.protocol) || url.username || url.password || ((local || crawl) && url.origin !== page.origin)) throw Error()
  const ip = local ? '127.0.0.1' : (await lookup(url.hostname, { family: 4 })).address
  if (!local && (blocked.check(ip) || url.port)) throw Error()
  const transport = url.protocol === 'https:' ? https : http
  const response = await new Promise((resolve, reject) => {
    transport.get(url, {
      agent: false, family: 4, lookup: (_, options, callback) => callback(null, ip, 4),
      signal: AbortSignal.timeout(6500), headers: { 'User-Agent': 'Mozilla/5.0 (compatible; Pour/1.0)', 'Accept-Encoding': 'identity' }
    }, resolve).on('error', reject)
  })
  const chunks = []
  let size = 0
  for await (const chunk of response) {
    remaining -= chunk.length
    size += chunk.length
    if (remaining < 0 || size > 10000000) throw Error()
    chunks.push(chunk)
  }
  const responseHeaders = []
  for (const name of ['content-type', 'content-encoding', 'location', 'access-control-allow-origin', 'content-security-policy']) {
    if (response.headers[name]) responseHeaders.push({ name, value: response.headers[name] })
  }
  return { responseCode: response.statusCode, responseHeaders, body: Buffer.concat(chunks).toString('base64') }
}

function tokens() {
  const sets = Object.fromEntries(['colors', 'fonts', 'type_scale', 'radii', 'spacing'].map(key => [key, new Set()]))
  const add = (key, value) => {
    if (value && value !== '0px' && sets[key].size < 24) sets[key].add(value.slice(0, 128))
  }
  for (const el of [...document.querySelectorAll('body,body *')].slice(0, 1500)) {
    if (!el.getClientRects().length) continue
    const style = getComputedStyle(el)
    for (const color of [style.color, style.backgroundColor, style.borderTopColor]) {
      if (color.startsWith('rgb(')) add('colors', '#' + color.match(/[0-9]+/g).slice(0, 3).map(n => Number(n).toString(16).padStart(2, '0')).join(''))
    }
    add('fonts', style.fontFamily.split(',')[0].trim().replace(/["']/g, ''))
    add('type_scale', style.fontSize)
    add('radii', style.borderRadius)
    for (const value of [style.padding, style.margin, style.gap]) if (value !== 'normal') add('spacing', value)
  }
  return Object.fromEntries(Object.entries(sets).map(([key, set]) => [key, [...set]]))
}

async function capture(child) {
  let id = 0
  let buffer = ''
  let sessionId
  const waiting = new Map()
  function call(method, params = {}) {
    return new Promise((resolve, reject) => {
      waiting.set(++id, { resolve, reject })
      child.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + '\0')
    })
  }
  let loaded
  let main
  let status = 0
  async function receive(message) {
    const { method, params, id, result, error } = message
    if (id) {
      const request = waiting.get(id)
      waiting.delete(id)
      if (error) request?.reject(Error())
      else request?.resolve(result)
    } else if (message.sessionId !== sessionId) return
    else if (method === 'Page.loadEventFired') loaded?.()
    else if (method === 'Fetch.requestPaused') {
      const { request, requestId, resourceType } = params
      try {
        if (request.method !== 'GET' || !['Document', 'Stylesheet', 'Script', 'Image', 'Font', 'XHR', 'Fetch'].includes(resourceType)) throw Error()
        const data = await resource(new URL(request.url))
        if (message.sessionId !== sessionId) return
        if (resourceType === 'Document' && params.frameId === main) status = data.responseCode
        await call('Fetch.fulfillRequest', { requestId, ...data })
      } catch {
        if (message.sessionId !== sessionId) return
        await call('Fetch.failRequest', { requestId, errorReason: 'BlockedByClient' })
      }
    }
  }
  child.stdio[4].setEncoding('utf8').on('data', data => {
    const frames = (buffer + data).split('\0')
    buffer = frames.pop()
    for (const frame of frames) receive(JSON.parse(frame)).catch(() => {})
  })
  async function visit(url) {
    sessionId = undefined
    status = 0
    const { targetId } = await call('Target.createTarget', { url: 'about:blank' })
    sessionId = (await call('Target.attachToTarget', { targetId, flatten: true })).sessionId
    await call('Page.enable')
    main = (await call('Page.getFrameTree')).frameTree.frame.id
    await call('Emulation.setDeviceMetricsOverride', { width: input.mobile ? 390 : 1440, height: input.mobile ? 844 : crawl ? 900 : 960, deviceScaleFactor: 1, mobile: !!input.mobile })
    await call('Browser.setDownloadBehavior', { behavior: 'deny' })
    await call('Fetch.enable', { patterns: [{ urlPattern: '*' }] })
    const ready = new Promise(resolve => { loaded = resolve })
    const nav = await call('Page.navigate', { url })
    if (nav.errorText) throw Error()
    await ready
    if (status < 200 || status >= 300) throw Error()
    await delay(300)
    const { executionContextId } = await call('Page.createIsolatedWorld', { frameId: main })
    const expression = 'document.fonts.ready.then(() => ({ title: document.title.slice(0, 300), url: location.href, links: ' +
      (crawl ? 'Array.from(document.links).slice(0, 256).map(a => a.href).filter(s => typeof s === "string" && s.length <= 8192)' : '[]') +
      ', styleguide: ' + (input.styleguide ? '(' + tokens.toString() + ')()' : 'null') + ' }))'
    const { result } = await call('Runtime.evaluate', { expression, contextId: executionContextId, returnByValue: true, awaitPromise: true })
    const { data } = await call('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false })
    if (!result.value || data.length > 10000000) throw Error()
    sessionId = undefined
    await call('Target.closeTarget', { targetId })
    return { ...result.value, data }
  }
  if (!crawl) return visit(page.href)
  const queue = new Set()
  route(page.href)
  if (input.routes) {
    for (const raw of input.routes.split(',')) {
      if (!raw.startsWith('/') || raw.startsWith('//') || raw.includes('\\')) throw Error()
      queue.add(route(raw))
    }
    if (queue.size > input.pages) throw Error()
  } else queue.add(route(page.href))
  const screens = []
  const merged = {}
  const seen = new Set()
  let size = 0
  for (const next of queue) {
    if (seen.has(next)) continue
    const timer = setTimeout(() => child.kill('SIGKILL'), 14000)
    const { links, styleguide, title, data, url } = await visit(next).finally(() => clearTimeout(timer))
    const final = route(url)
    if (seen.has(final)) continue
    seen.add(final)
    size += data.length
    if (size > 48000000) throw Error()
    screens.push({ title, url: final, data })
    for (const [key, values] of Object.entries(styleguide)) {
      merged[key] = [...new Set([...(merged[key] || []), ...values])]
    }
    if (!input.routes) {
      for (const link of links) {
        if (queue.size >= input.pages) break
        try {
          const href = route(link)
          if (!seen.has(href)) queue.add(href)
        } catch {}
      }
    }
  }
  return { screens, styleguide: merged }
}

const executable = process.env.POUR_CHROMIUM || ['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/Applications/Chromium.app/Contents/MacOS/Chromium', '/usr/bin/chromium', '/usr/bin/google-chrome', '/usr/bin/chromium-browser'].find(existsSync) || 'chromium'
const dir = mkdtempSync(join(tmpdir(), 'pour-clip-'))
const child = spawn(executable, [
  '--headless=new', '--use-mock-keychain', '--password-store=basic', '--no-first-run', '--no-default-browser-check', '--disable-background-networking', '--disable-extensions', '--disable-sync',
  '--disable-quic', '--disable-gpu', '--disable-breakpad', '--disable-crash-reporter', '--disable-dev-shm-usage', '--remote-debugging-pipe',
  '--user-data-dir=' + dir, '--proxy-server=http://unreachable.invalid:1', '--proxy-bypass-list=<-loopback>', '--host-resolver-rules=MAP * ~NOTFOUND',
  '--force-webrtc-ip-handling-policy=disable_non_proxied_udp', 'about:blank'
], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'], env: { PATH: process.env.PATH, HOME: dir, TMPDIR: dir } })
const closed = once(child, 'close')
const timer = setTimeout(() => child.kill('SIGKILL'), crawl ? 72000 : 14000)
child.stdio[3].on('error', () => {})
try {
  const result = await Promise.race([capture(child), closed.then(() => { throw Error() })])
  process.stdout.write(JSON.stringify(result))
} catch {
  process.exitCode = 1
} finally {
  child.kill()
  await closed.catch(() => {})
  clearTimeout(timer)
  rmSync(dir, { recursive: true, force: true, maxRetries: 3 })
}
