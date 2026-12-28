const $ = id => document.getElementById(id)
const baseStyle = document.querySelector('link[href$="styles/pour.css"]')
if (baseStyle) {
  const fonts = document.createElement("link")
  fonts.rel = "stylesheet"
  fonts.fetchPriority = "low"
  fonts.href = new URL("fonts.css", baseStyle.href)
  document.head.append(fonts)
}
const el = (tag, cls = "", text = "") => {
  const element = document.createElement(tag)
  element.className = cls
  element.textContent = text
  return element
}
function action(label, run, cls = "", key = "") {
  const btn = el("button", cls, label)
  btn.type = "button"
  if (key) btn.dataset.key = key
  btn.onclick = run
  return btn
}
function link(href, text, cls = "") {
  const anchor = el("a", cls, text)
  anchor.href = href
  return anchor
}
function itemCaption(text) {
  const paragraph = el("p", "rationale", text)
  const credit = /^([^\n]+ · )(CC0|NASA media guidelines|CC BY(?:-SA)? [1-4]\.[05])(?:\n([\s\S]*))?$/.exec(text)
  if (!credit) return paragraph
  const [, byline, label] = credit
  let note = credit[3] || "", url
  if (label === "CC0") url = "https://creativecommons.org/publicdomain/zero/1.0/"
  else if (label === "NASA media guidelines") url = "https://www.nasa.gov/nasa-brand-center/images-and-media/"
  else {
    const terms = /^Resized for Pour · (https:\/\/creativecommons\.org\/licenses\/(by(?:-sa)?)\/([1-4]\.[05])(?:\/[a-z]{2})?\/?)(?:\n|$)/.exec(note)
    if (!terms || label !== "CC " + terms[2].toUpperCase() + " " + terms[3]) return paragraph
    url = terms[1]
    note = " · Resized for Pour\n" + note.slice(terms[0].length)
  }
  const license = link(url, label + " ↗")
  license.target = "_blank"
  license.rel = "noopener noreferrer"
  license.dataset.key = "item-license"
  paragraph.replaceChildren(byline, license, !note || note.startsWith(" · ") ? note : "\n" + note)
  return paragraph
}
function sheetLink(path, label, key) {
  const anchor = link(path, label, "sheet-link")
  anchor.dataset.key = key
  anchor.target = "_blank"
  anchor.rel = "noopener noreferrer"
  return anchor
}
const validSlug = name => typeof name === "string" && /^(?!-)[a-z0-9_-]{1,80}$/.test(name) && !name.endsWith("-")
const publicListing = board => validSlug(board?.slug) && (board.visibility == null || board.visibility === "public")
function publicSlugs(boards) {
  if (!Array.isArray(boards)) return []
  return [...new Set(boards.map(board => publicListing(board) ? board.slug : board).filter(validSlug))]
}
function http(value) {
  try {
    const url = new URL(value)
    if (["https:", "http:"].includes(url.protocol) && !url.username && !url.password) return url.href
  } catch {}
  return ""
}
function creditLink(value) {
  const address = http(value)
  if (!address) return
  const url = new URL(address)
  if (/[?#]/.test(address)) {
    if (url.protocol !== "https:" || url.port) return
    const asset = url.hostname === "studio.blender.org" && url.pathname.startsWith("/projects/") && /^\?asset=\d{1,12}$/.test(url.search) && !url.hash
    const article = url.hostname === "journals.plos.org" && /^\/plos[a-z]+\/article$/.test(url.pathname) &&
      /^\?id=10\.1371(?:%2f|\/)(?:journal|image)\.[a-z0-9.]{1,80}$/i.test(url.search) && !url.hash
    const section = ["archive.libregraphicsmag.com","events.ccc.de","fsfe.org","elifesciences.org","creativecommons.org"].includes(url.hostname) &&
      !url.search && /^#[a-z0-9][a-z0-9_-]{0,180}$/i.test(url.hash)
    if (!asset && !article && !section) return
  }
  if (!url.hostname.includes(".") || /(?:^|\.)(localhost|local|internal|test)\.?$/.test(url.hostname) ||
      /^[\d.]+$/.test(url.hostname) || url.hostname.startsWith("[")) return
  return address
}
function publicRights(value) {
  if (!value || typeof value !== "object") return
  const field = (key, limit) => typeof value[key] === "string" ? value[key].replace(/\s+/g, " ").trim().slice(0,limit) : ""
  const license = field("license",120)
  const address = http(value.license_url)
  if (!license || !address?.startsWith("https://") || !creditLink(address.split("#")[0])) return
  return {license, license_url:address, provider:field("provider",512), credit:field("credit",2048), changes:field("changes",512)}
}
function imageCredit(item) {
  const rights = publicRights(item.rights)
  const result = el("div","image-credit")
  const caption = item.caption || ""
  if (caption) result.append(rights ? el("p","rationale",caption) : itemCaption(caption))
  if (!rights) {
    if (item.author && !caption.includes(item.author)) result.append(el("p","credit-details",item.author))
    return result
  }
  const info = el("div","credit-details")
  const credit = item.author && rights.credit === item.author + " (" + rights.license + ")" ? "" : rights.credit
  const full = credit.length > 280 && !caption.includes(credit)
  const distinct = new Set([item.author,rights.provider,full ? "" : credit].filter(text => text && !caption.includes(text)))
  if (distinct.size) info.append(el("p","",Array.from(distinct).join(" · ")))
  const license = link(rights.license_url,rights.license + " ↗")
  license.target = "_blank"
  license.rel = "noopener noreferrer"
  license.dataset.key = "item-license"
  info.append(license)
  if (rights.changes) info.append(" · " + rights.changes)
  if (full) {
    const notice = el("details","")
    const toggle = el("summary","","Full credit")
    toggle.dataset.key = "expand-credit"
    notice.append(toggle,el("p","",credit))
    info.append(notice)
  }
  result.append(info)
  return result
}
function profileWebsite(raw) {
  if (typeof raw !== "string" || !/^https?:\/\//i.test(raw) || /[\s\\]/.test(raw)) return
  const address = http(raw)
  if (!address) return
  const website = link(address, new URL(address).hostname, "website")
  website.dataset.key = "profile-website"
  website.target = "_blank"
  website.rel = "noopener noreferrer"
  return website
}
function profileBoards(boards, pins) {
  const order = new Map()
  if (Array.isArray(pins)) {
    for (const slug of pins) if (typeof slug === "string" && !order.has(slug)) order.set(slug, order.size)
  }
  const rank = board => order.get(board.slug) ?? order.size
  return boards.map(board => ({...board, featured:order.has(board.slug)})).sort((a, b) => rank(a) - rank(b))
}
function boardCredit(featured, saves, flows) {
  const count = (n, label) => n + " " + label + (n === 1 ? "" : "s")
  const caption = el("span", "muted", count(saves, "save") + " · " + count(flows, "flow"))
  if (featured) caption.prepend(el("span", "featured", "Featured"), " · ")
  return caption
}
function pic(url, description, backup) {
  const image = el("img")
  image.alt = description
  image.loading = "lazy"
  image.decoding = "async"
  image.referrerPolicy = "no-referrer"
  image.onerror = () => {
    if (backup) {
      image.src = backup
      backup = null
    } else {
      image.replaceWith(el("span", "unavailable", "Preview unavailable"))
    }
  }
  image.src = url
  return image
}
async function boundedBytes(response, limit = 8_000_000) {
  const reader = response.body.getReader()
  const chunks = []
  let bytes = 0
  while (true) {
    const {value, done} = await reader.read()
    if (done) break
    bytes += value.byteLength
    if (bytes > limit) {
      await reader.cancel()
      throw Error("This file is too large.")
    }
    chunks.push(value)
  }
  return new Uint8Array(await new Blob(chunks).arrayBuffer())
}
async function request(path, options = {}) {
  const response = await fetch(path, {signal: AbortSignal.timeout(15000), ...options})
  const data = await response.json().catch(() => null)
  if (!response.ok || !data) {
    throw Object.assign(new Error(data?.message || "Couldn’t load " + path.split("?")[0]), {status: response.status})
  }
  return data
}
let noticeTimer
function notice(message, duration = 2800) {
  const toast = $("notice")
  const parent = document.querySelector(".social-dialog[open]") || document.querySelector("dialog[open]") || document.body
  if (toast.parentElement !== parent) parent.append(toast)
  toast.textContent = message
  clearTimeout(noticeTimer)
  noticeTimer = setTimeout(() => toast.textContent = "", duration)
}
async function copy(text, done = "Copied") {
  try {
    await navigator.clipboard.writeText(text)
    notice(done)
  } catch {
    window.prompt("Copy this text", text)
  }
}
function portfolioAction() {
  const command = "pour portfolio --out portfolio.png"
  const button = action("Copy portfolio command", () => copy(command), "", "copy-portfolio-command")
  button.title = command
  button.setAttribute("aria-description", "Creates a poster from your local library, including private boards.")
  return button
}
const colors = list => [...new Set((list || []).map(s => (s?.hex || s || "").toString().toUpperCase()).filter(c => /^#[\dA-F]{6}$/.test(c)))]
function lab(hex) {
  const [r, g, b] = hex.slice(1).match(/../g).map(v => {
    const n = parseInt(v, 16) / 255
    return n <= .04045 ? n / 12.92 : ((n + .055) / 1.055) ** 2.4
  })
  const l = Math.cbrt(.4122214708*r + .5363325363*g + .0514459929*b)
  const m = Math.cbrt(.2119034982*r + .6806995451*g + .1073969566*b)
  const s = Math.cbrt(.0883024619*r + .2817188376*g + .6299787005*b)
  return [.2104542553*l + .793617785*m - .0040720468*s, 1.9779984951*l - 2.428592205*m + .4505937099*s, .0259040371*l + .7827717662*m - .808675766*s]
}
function matches(palette, target) {
  if (!target) return true
  const [l, a, b] = lab(target)
  return colors(palette).some(hex => {
    const [x, y, z] = lab(hex)
    return Math.hypot(l-x, a-y, b-z) <= .09
  })
}
function matchesMood(palette, mood) {
  if (!mood) return true
  const first = palette?.[0]
  if (!first) return false
  let {l, a, b} = first
  if (![l, a, b].every(Number.isFinite)) {
    const hex = first.hex || first
    if (!/^#[\da-f]{6}$/i.test(hex)) return false
    ;[l, a, b] = lab(hex)
  }
  const chroma = Math.sqrt(a*a + b*b)
  const angle = Math.atan2(b, a)
  const hue = angle < 0 ? angle + 2*Math.PI : angle
  const warm = hue < 1.92 || hue >= 5.76
  switch (mood) {
    case "warm": return chroma >= .025 && warm
    case "cool": return chroma >= .025 && !warm
    case "dark": return l < .45
    case "light": return l >= .75
    case "vivid": return chroma >= .12
    case "muted": return chroma < .08
    default: return false
  }
}
function moodSelector(change) {
  const select = el("select")
  select.id = select.dataset.key = "mood"
  select.setAttribute("aria-label", "Mood")
  select.add(new Option("All moods", ""))
  for (const mood of ["warm", "cool", "dark", "light", "vivid", "muted"]) {
    select.add(new Option(mood[0].toUpperCase() + mood.slice(1), mood))
  }
  select.onchange = change
  return select
}
function paletteBar(palette, selected, change) {
  const bar = el("div", "palette")
  for (const hex of colors(palette)) {
    const title = (change ? "Filter by " : "Copy ") + hex
    const dot = action("", () => change ? change(selected === hex ? "" : hex) : copy(hex), "swatch", title)
    dot.setAttribute("aria-label", title)
    dot.title = title
    dot.value = hex
    dot.style.setProperty("--color", hex)
    if (change) dot.setAttribute("aria-pressed", selected === hex)
    bar.append(dot)
  }
  if (selected) {
    const button = action(selected + " ⧉", () => copy(selected), "hex", "copy-color")
    button.setAttribute("aria-label", "Copy " + selected)
    bar.append(button)
  }
  return bar
}
function selection(list, limit = 12) {
  const chosen = []
  for (const hex of colors(list)) {
    if (!matches(chosen, hex)) chosen.push(hex)
    if (chosen.length === limit) break
  }
  return chosen
}
function listingLink(board, node, key, limit = 3) {
  const anchor = link(http(node).replace(/\/$/, "") + "/b/" + encodeURIComponent(board.slug) + "/", "")
  anchor.dataset.key = "board-" + key
  const preview = el("div", "board-cover")
  const palette = selection(board.palette, 5)
  const urls = (board.thumbnails || []).map(http).filter(Boolean).slice(0, limit)
  if (urls.length) {
    preview.classList.add("images-" + urls.length)
    for (const url of urls) preview.append(pic(url, ""))
  } else if (palette.length) {
    for (const color of palette) {
      const band = el("div")
      band.style.backgroundColor = color
      preview.append(band)
    }
  } else preview.append(el("span", "unavailable", "Open board ↗"))
  const strip = el("div", "band")
  for (const color of palette) {
    const swatch = el("span")
    swatch.style.backgroundColor = color
    swatch.title = color
    strip.append(swatch)
  }
  anchor.append(preview, strip, el("h2", "", board.title || board.slug))
  return anchor
}
const root = document.documentElement
try { root.dataset.theme = localStorage.getItem("pour-theme") || "" } catch {}
if ($("theme")) $("theme").onclick = () => {
  const dark = root.dataset.theme ? root.dataset.theme === "dark" : matchMedia("(prefers-color-scheme: dark)").matches
  root.dataset.theme = dark ? "light" : "dark"
  try { localStorage.setItem("pour-theme", root.dataset.theme) } catch {}
}

function masonry(items, width, margin, labelHeight) {
  const gap = width < 900 ? 20 : 32
  const room = width - margin * 2
  const count = Math.min(items.length, Math.max(1, Math.floor((room + gap) / (labelHeight ? 308 : 278))))
  const span = Math.min(Math.max(room, labelHeight ? 300 : 220), count * 520 + (count - 1) * gap)
  const unit = (span - gap * (count - 1)) / count
  const extra = count === 1 ? 0 : Math.min(unit * (count === 2 ? .15 : .34), (unit - (labelHeight ? 276 : 200)) * (count - 1))
  const lanes = []
  const bands = Math.max(1, Math.round(Math.sqrt(items.length * 1.8) / count))
  const perBand = Math.ceil(items.length / bands)
  let top = 0, bottom = 0
  for (let band = 0; band < bands; band++) {
    const offset = band % 2 ? (band + 1) / 2 : -band / 2
    let x = (width - span) / 2 + (span + gap) * offset
    const group = []
    for (let i = 0; i < count; i++) {
      const wide = i === Math.floor((count - 1) / 2)
      const w = unit + (wide ? extra : -extra / (count - 1))
      group.push({x, width:w, top:0, bottom:0, cards:[]})
      x += w + gap
    }
    const start = band * perBand
    const end = Math.min(start + perBand, items.length)
    for (let index = start; index < end; index++) {
      const item = items[index]
      const ratio = item.width > 0 && item.height > 0 ? item.width / item.height : [1.28, 1.42, 1.1, 1.5, 1.22][index % 5]
      const above = bands > 1 && index - start >= count && (index - start) % 2 === 0
      const lane = group.reduce((a, b) => (above ? a.top >= b.top : a.bottom <= b.bottom) ? a : b)
      const height = Math.round(Math.min(680, lane.width / Math.min(2.2, Math.max(.56, ratio)))) + labelHeight
      const y = above ? lane.top - gap - height : lane.bottom
      lane.cards.push({index, x:lane.x, y, width:lane.width, height})
      if (above) lane.top = y
      else lane.bottom = y + height + gap
      top = Math.min(top, y)
      bottom = Math.max(bottom, y + height)
    }
    for (const lane of group) {
      lane.cards.sort((a, b) => a.y - b.y)
      lanes.push(lane)
    }
  }
  return {lanes, top, bottom}
}

function spatialWall(stage, makeCard, labelHeight = 0, {canvasOnly = false, startInGrid = false, toggleHost} = {}) {
  const field = stage.parentElement
  const plane = el("div", "plane")
  const motion = matchMedia("(prefers-reduced-motion: reduce)")
  stage.style.setProperty("--label-height", labelHeight + "px")
  const mounted = new Map()
  const narrow = matchMedia("(max-width: 680px)")
  const origin = {x:0, y:0, zoom:1}
  const camera = {...origin}
  const preferGrid = () => !canvasOnly && (startInGrid || motion.matches || narrow.matches)
  let items = [], grid = preferGrid(), width, height
  let frame = 0, travel, glide
  const hud = el("div", "hud")
  hud.setAttribute("role", "group")
  hud.setAttribute("aria-label", "View controls")
  const level = el("span", "level")
  const minus = action("−", () => zoomBy(1/1.25), "", "zoom-out")
  const plus = action("+", () => zoomBy(1.25), "", "zoom-in")
  minus.setAttribute("aria-label", "Zoom out")
  plus.setAttribute("aria-label", "Zoom in")
  const center = action("Recenter", () => moveTo(origin), "", "center")
  const toggle = action("", () => setGrid(!grid), "", "grid")
  center.setAttribute("aria-keyshortcuts", "0")
  minus.setAttribute("aria-keyshortcuts", "-")
  plus.setAttribute("aria-keyshortcuts", "+")
  toggle.setAttribute("aria-controls", stage.id)
  hud.append(minus, level, plus, center, toggle)
  const map = action("", event => {
    if (!event.detail) moveTo(origin)
  }, "minimap", "minimap")
  map.setAttribute("aria-label", "Canvas minimap. Arrow keys to pan, Enter to center")
  const drawing = el("canvas")
  drawing.width = 272
  drawing.height = 176
  const viewport = el("span")
  map.append(drawing, viewport)
  if (!canvasOnly) {
    hud.prepend(map)
    if (toggleHost) toggleHost.append(hud, toggle)
    else field.prepend(hud)
  }
  const dark = matchMedia("(prefers-color-scheme: dark)")
  let atlas, tracking, layout
  function paintMap(halfW, halfH) {
    if (canvasOnly || !drawing.clientWidth) return
    const {lanes, top, bottom} = layout
    if (!atlas) {
      const left = Math.min(...lanes.map(lane => lane.x))
      const right = Math.max(...lanes.map(lane => lane.x + lane.width))
      const scale = Math.min(124 / Math.max(width, right-left), 76 / Math.max(height, bottom-top))
      atlas = {x:(left+right)/2, y:(top+bottom)/2, scale}
      const ctx = drawing.getContext("2d")
      ctx.setTransform(2, 0, 0, 2, 136, 88)
      ctx.clearRect(-68, -44, 136, 88)
      ctx.fillStyle = getComputedStyle(map).getPropertyValue("--line-strong")
      for (const lane of lanes) {
        for (const card of lane.cards) {
          ctx.fillRect((card.x-atlas.x)*scale, (card.y-atlas.y)*scale, card.width*scale, (card.height-labelHeight)*scale)
        }
      }
    }
    const sx = atlas.scale * drawing.clientWidth / 136
    const sy = atlas.scale * drawing.clientHeight / 88
    viewport.style.width = 2 * halfW * sx + "px"
    viewport.style.height = 2 * halfH * sy + "px"
    viewport.style.transform = `translate(${(camera.x+width/2-atlas.x-halfW)*sx}px,${(camera.y+height/2-atlas.y-halfH)*sy}px)`
  }

  function teleport(event) {
    const box = drawing.getBoundingClientRect()
    const dx = Math.max(-.5, Math.min(.5, (event.clientX-box.left)/box.width - .5))
    const dy = Math.max(-.5, Math.min(.5, (event.clientY-box.top)/box.height - .5))
    moveTo({x:atlas.x + dx*136/atlas.scale - width/2, y:atlas.y + dy*88/atlas.scale - height/2, zoom:camera.zoom}, 160)
  }
  map.onpointerdown = event => {
    if (event.button || !event.isPrimary || !atlas) return
    tracking = event.pointerId
    map.setPointerCapture(tracking)
    teleport(event)
  }
  map.onpointermove = event => {
    if (tracking === event.pointerId) teleport(event)
  }
  map.onlostpointercapture = () => tracking = null
  dark.addEventListener("change", () => {
    atlas = null
    resize()
  })

  function paint() {
    const {x, y, zoom} = camera
    const halfW = width / (2 * zoom)
    const halfH = height / (2 * zoom)
    const pad = 160 / zoom
    const left = x + width/2 - halfW, right = left + 2*halfW
    const top = y + height/2 - halfH, bottom = top + 2*halfH
    plane.style.transform = `translate3d(${-left*zoom}px,${-top*zoom}px,0) scale(${zoom})`
    const visible = new Set()
    let columns = 0
    for (const lane of layout.lanes) {
      if (lane.x > right+pad || lane.x + lane.width < left-pad) continue
      const {cards} = lane
      let lo = 0, hi = cards.length
      while (lo < hi) {
        const mid = (lo+hi) >>> 1
        if (cards[mid].y + cards[mid].height < top-pad) lo = mid + 1
        else hi = mid
      }
      if (lo < cards.length && cards[lo].y <= bottom+pad) columns++
      for (let i = lo; i < cards.length && cards[i].y <= bottom+pad; i++) {
        const card = cards[i]
        visible.add(card)
        let node = mounted.get(card)
        if (!node) {
          node = makeCard(items[card.index])
          for (const image of node.querySelectorAll("img")) image.loading = "eager"
          node.dataset.index = card.index
          node.style.width = card.width + "px"
          node.style.height = card.height + "px"
          node.style.left = card.x + "px"
          node.style.top = card.y + "px"
          mounted.set(card, node)
          plane.append(node)
        }
        const hidden = card.x >= right || card.x + card.width <= left || card.y >= bottom || card.y + card.height <= top
        if (node.inert !== hidden) node.inert = hidden
      }
    }
    for (const [card, node] of mounted) {
      if (!visible.has(card)) {
        node.remove()
        mounted.delete(card)
      }
    }
    paintMap(halfW, halfH)
    stage.dataset.visibleCards = mounted.size
    stage.dataset.totalChunks = columns
    stage.dataset.cameraX = x.toFixed(3)
    stage.dataset.cameraY = y.toFixed(3)
    stage.dataset.zoom = zoom.toFixed(4)
    const percentage = Math.round(zoom * 100) + "%"
    if (level.textContent !== percentage) level.textContent = percentage
    if (minus.disabled !== (zoom <= .25)) minus.disabled = zoom <= .25
    if (plus.disabled !== (zoom >= 2)) plus.disabled = zoom >= 2
  }

  function stop() {
    cancelAnimationFrame(frame)
    frame = 0
    travel = glide = null
  }

  function draw() {
    if (!frame) frame = requestAnimationFrame(tick)
  }

  function tick(time) {
    frame = 0
    if (travel) {
      const {from, to, start, duration} = travel
      const t = Math.min(1, Math.max(0, (time-start) / duration))
      const easing = 1 - (1-t) ** 3
      camera.x = from.x + (to.x - from.x) * easing
      camera.y = from.y + (to.y - from.y) * easing
      camera.zoom = 1 / ((1-easing) / from.zoom + easing / to.zoom)
      if (t === 1) {
        Object.assign(camera, to)
        travel = null
      }
    } else if (glide) {
      const dt = Math.min(40, Math.max(0, time - glide.time))
      glide.time = time
      const decay = Math.exp(-dt/170)
      camera.x -= glide.x * 170 * (1-decay) / camera.zoom
      camera.y -= glide.y * 170 * (1-decay) / camera.zoom
      glide.x *= decay
      glide.y *= decay
      if (Math.hypot(glide.x, glide.y) < .02) glide = null
    }
    paint()
    if (travel || glide) draw()
  }

  function moveTo(to, duration = 200) {
    stop()
    if (motion.matches || Math.hypot(to.x - camera.x, to.y - camera.y) > Math.max(width, height) * 2) Object.assign(camera, to)
    else travel = {from:{...camera}, to, start:performance.now(), duration}
    draw()
  }

  function zoomBy(factor, dx = 0, dy = 0, duration) {
    const view = travel?.to || camera
    const zoom = Math.min(2, Math.max(.25, view.zoom * factor))
    const shift = 1/view.zoom - 1/zoom
    moveTo({x:view.x + dx * shift, y:view.y + dy * shift, zoom}, duration)
  }

  function resize() {
    if (grid || field.hidden) return
    if (!layout || width !== stage.clientWidth) {
      stop()
      if (width !== undefined && width !== stage.clientWidth) Object.assign(camera, origin)
      width = stage.clientWidth
      const margin = parseFloat(getComputedStyle(stage).getPropertyValue("--margin")) || 0
      layout = masonry(items, width, margin, labelHeight)
      plane.replaceChildren()
      mounted.clear()
      atlas = null
    }
    if (height !== stage.clientHeight) atlas = null
    height = stage.clientHeight
    paint()
  }
  new ResizeObserver(resize).observe(stage)

  function arrangeGrid() {
    const style = getComputedStyle(stage)
    const gap = parseFloat(style.columnGap)
    const columns = Number(style.getPropertyValue("--columns"))
    const stride = (stage.clientWidth + gap) / columns
    const heights = Array(columns).fill(0)
    const cards = [...stage.children]
    const sizes = cards.map(card => card.getBoundingClientRect().height)
    cards.forEach((card, index) => {
      const shortest = Math.min(...heights)
      const column = heights.findIndex(height => height <= shortest + 1)
      card.style.left = column * stride + "px"
      card.style.top = heights[column] + "px"
      heights[column] += sizes[index] + gap
    })
    stage.style.height = Math.max(...heights) - gap + "px"
  }
  const reading = new ResizeObserver(arrangeGrid)

  function setGrid(enabled) {
    stop()
    reading.disconnect()
    pointers.clear()
    stage.classList.remove("dragging")
    grid = enabled
    atlas = tracking = null
    field.hidden = !items.length
    if (toggleHost) {
      toggle.hidden = field.hidden
      hud.hidden = field.hidden || grid
    }
    field.classList.toggle("grid", grid)
    stage.classList.toggle("spatial", !grid)
    stage.classList.toggle("reading", grid && !labelHeight)
    stage.style.removeProperty("height")
    toggle.textContent = grid ? "Canvas" : "Grid"
    for (const control of [minus, level, plus, center]) control.hidden = grid
    plane.replaceChildren()
    map.hidden = grid
    mounted.clear()
    stage.replaceChildren()
    if (grid || !items.length) {
      for (const item of items) stage.append(makeCard(item))
      if (!labelHeight && items.length) {
        for (const card of stage.children) reading.observe(card)
        arrangeGrid()
      }
      stage.dataset.visibleCards = items.length
      stage.dataset.totalChunks = 0
      delete stage.dataset.cameraX
      delete stage.dataset.cameraY
      delete stage.dataset.zoom
    } else {
      stage.append(plane)
      resize()
    }
  }
  if (!canvasOnly) {
    const selectView = () => setGrid(preferGrid())
    motion.addEventListener("change", selectView)
    narrow.addEventListener("change", selectView)
  }

  const pointers = new Map()
  let dragged = false, previous, velocity
  function gesture() {
    const [a, b = a] = pointers.values()
    return {x:(a.clientX+b.clientX)/2, y:(a.clientY+b.clientY)/2, distance:Math.hypot(a.clientX-b.clientX, a.clientY-b.clientY)}
  }
  function relative(x, y) {
    const rect = stage.getBoundingClientRect()
    return [x - rect.left - width/2, y - rect.top - height/2]
  }
  stage.addEventListener("pointerdown", event => {
    if (grid || event.button !== 0 || pointers.size >= 2) return
    stop()
    pointers.set(event.pointerId, event)
    const target = event.target.closest("a,button") || stage
    target.setPointerCapture(event.pointerId)
    dragged = pointers.size > 1
    if (dragged) for (const id of pointers.keys()) stage.setPointerCapture(id)
    previous = gesture()
    velocity = {x:0, y:0, time:event.timeStamp}
  })
  stage.addEventListener("pointermove", event => {
    if (!pointers.has(event.pointerId)) return
    pointers.set(event.pointerId, event)
    const next = gesture()
    const dx = next.x - previous.x, dy = next.y - previous.y
    if (!dragged && Math.hypot(dx, dy) <= 6) return
    if (!stage.classList.contains("dragging")) {
      stage.classList.add("dragging")
      for (const id of pointers.keys()) stage.setPointerCapture(id)
    }
    dragged = true
    if (pointers.size === 2 && previous.distance > 0) {
      const [ax, ay] = relative(previous.x, previous.y)
      const zoom = Math.min(2, Math.max(.25, camera.zoom * next.distance/previous.distance))
      camera.x += ax * (1/camera.zoom - 1/zoom)
      camera.y += ay * (1/camera.zoom - 1/zoom)
      camera.zoom = zoom
    }
    camera.x -= dx / camera.zoom
    camera.y -= dy / camera.zoom
    const dt = Math.max(8, event.timeStamp - velocity.time)
    velocity = {x:.6*dx/dt + .4*velocity.x, y:.6*dy/dt + .4*velocity.y, time:event.timeStamp}
    previous = next
    draw()
  })
  function release(event) {
    if (!pointers.delete(event.pointerId)) return
    if (pointers.size) {
      previous = gesture()
      velocity = {x:0, y:0, time:event.timeStamp}
      return
    }
    stage.classList.remove("dragging")
    if (event.type === "pointerup" && dragged && !motion.matches && event.timeStamp - velocity.time < 80) {
      const speed = Math.max(1, Math.hypot(velocity.x, velocity.y)/3)
      glide = {x:velocity.x/speed, y:velocity.y/speed, time:performance.now()}
      draw()
    }
  }
  stage.addEventListener("pointerup", release)
  stage.addEventListener("pointercancel", release)
  stage.addEventListener("lostpointercapture", event => {
    if (!stage.hasPointerCapture(event.pointerId)) release(event)
  })
  stage.addEventListener("dragstart", event => {
    if (!grid) event.preventDefault()
  })
  stage.addEventListener("click", event => {
    if (!grid && dragged && event.detail) {
      event.preventDefault()
      event.stopPropagation()
    }
  }, true)
  stage.addEventListener("dblclick", event => {
    if (!grid && !dragged && !event.target.closest(".tile")) zoomBy(1.5, ...relative(event.clientX, event.clientY))
  })
  stage.addEventListener("wheel", event => {
    if (grid) return
    const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? height : 1
    let dy = event.deltaY * unit / camera.zoom
    if (!event.ctrlKey && !event.shiftKey && !event.deltaX) {
      const centerY = camera.y + height/2
      const half = height / (2*camera.zoom)
      const rect = stage.getBoundingClientRect()
      if (event.deltaY < 0 && (centerY - half <= layout.top || rect.top < 0) ||
          event.deltaY > 0 && (centerY + half >= layout.bottom || rect.top >= innerHeight / 2)) return
      dy = dy > 0 ? Math.min(dy, layout.bottom - centerY - half + 24) : Math.max(dy, layout.top - centerY + half)
    }
    event.preventDefault()
    if (event.ctrlKey) {
      zoomBy(Math.exp(-event.deltaY * unit * .004), ...relative(event.clientX, event.clientY), 120)
    } else {
      stop()
      const horizontal = event.shiftKey && !event.deltaX
      camera.x += (horizontal ? event.deltaY : event.deltaX) * unit / camera.zoom
      if (!horizontal) camera.y += dy
      draw()
    }
  }, {passive:false})

  let restoringFocus = false
  stage.addEventListener("focusin", event => {
    if (grid || restoringFocus || pointers.size || !event.target.matches(":focus-visible")) return
    const box = event.target.getBoundingClientRect()
    const view = stage.getBoundingClientRect()
    const insetX = Math.min(view.width - 12, box.width)
    const insetY = Math.min(view.height - 12, box.height)
    const dx = Math.min(0, box.right - view.left - insetX) + Math.max(0, box.left - view.right + insetX)
    const dy = Math.min(0, box.bottom - view.top - insetY) + Math.max(0, box.top - view.bottom + insetY)
    if (dx || dy) moveTo({x:camera.x + dx/camera.zoom, y:camera.y + dy/camera.zoom, zoom:camera.zoom})
  })
  document.addEventListener("keydown", event => {
    if (grid || field.hidden || event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented ||
        event.target.closest("input,select,textarea,dialog,.strip,[contenteditable]")) return
    if (event.target !== document.body && event.target !== toggle &&
        !stage.contains(event.target) && !hud.contains(event.target)) return
    const bounds = stage.getBoundingClientRect()
    const header = document.querySelector("header")?.getBoundingClientRect().bottom || 0
    if (bounds.bottom <= header || bounds.top >= innerHeight) return
    if (!canvasOnly) {
      const controls = hud.getBoundingClientRect()
      if (controls.top < header || controls.bottom > innerHeight) return
    }
    const pan = {ArrowLeft:[-1,0], ArrowRight:[1,0], ArrowUp:[0,-1], ArrowDown:[0,1]}[event.key]
    if (pan) {
      const view = travel?.to || camera
      const step = Math.min(width, height) * .32 / view.zoom
      moveTo({x:view.x + step * pan[0], y:view.y + step * pan[1], zoom:view.zoom})
    } else if (event.key === "+" || event.key === "=") zoomBy(1.25)
    else if (event.key === "-") zoomBy(1/1.25)
    else if (event.key === "0") moveTo(origin)
    else return
    event.preventDefault()
  })

  function show(next, position) {
    const restore = position?.viewport === innerWidth
    const refresh = items.length && next.length
    const sameOrder = refresh && items.length === next.length && next.every((item, index) => {
      const previous = items[index]
      if (item.board) return item.board.slug === previous.board.slug && item.cover?.id === previous.cover?.id
      if (item.slug) return item.slug === previous.slug && item.handle === previous.handle
      return item.id === previous.id
    })
    if (!restore && sameOrder && next.every((item, index) => item === items[index])) return
    items = next
    layout = null
    if (restore) Object.assign(camera, position.camera)
    else if (!sameOrder) Object.assign(camera, origin)
    setGrid(restore ? position.grid : grid)
    if (refresh && !sameOrder && !motion.matches) stage.animate({opacity:[.4, 1]}, {duration:160, easing:"ease-out"})
  }
  show.position = () => ({viewport:innerWidth, grid, camera:{...camera}})
  show.restoreFocus = element => {
    restoringFocus = true
    element?.focus({preventScroll:true})
    restoringFocus = false
  }
  return show
}

function isSearchShortcut(event) {
  return event.key === "/" && !event.defaultPrevented && !event.isComposing &&
    !event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey &&
    !event.target.closest("input,textarea,select,[contenteditable]") && !document.querySelector("dialog[open]")
}
function quickJump(entries, searchField, moods = true) {
  const dialog = el("dialog")
  dialog.id = "quick-jump"
  dialog.setAttribute("aria-label", "Quick jump")
  const field = el("input")
  field.id = field.dataset.key = "jump-search"
  field.placeholder = "Jump to…"
  field.autocomplete = "off"
  field.spellcheck = false
  field.setAttribute("role", "combobox")
  field.setAttribute("aria-label", "Search destinations and actions")
  field.setAttribute("aria-autocomplete", "list")
  field.setAttribute("aria-controls", "jump-results")
  field.setAttribute("aria-expanded", "true")
  const results = el("div")
  results.id = "jump-results"
  results.setAttribute("role", "listbox")
  const close = action("Close", () => dialog.close(), "", "close-jump")
  const bar = el("div", "row")
  bar.append(field, close)
  dialog.append(bar, results)
  document.body.append(dialog)
  let choices, filtered, index

  function select(next) {
    if (!filtered.length) return
    results.children[index]?.setAttribute("aria-selected", "false")
    index = (next + filtered.length) % filtered.length
    while (index >= results.childElementCount) appendRows()
    const option = results.children[index]
    option.setAttribute("aria-selected", "true")
    field.setAttribute("aria-activedescendant", option.id)
    option.scrollIntoView({block:"nearest"})
  }
  function choose(i) {
    if (!filtered[i]) return
    dialog.close()
    $("inspector")?.close()
    filtered[i].run()
  }
  function search() {
    const query = field.value.toLowerCase().trim()
    const words = query.split(/\s+/)
    filtered = choices.filter(entry => words.every(word => entry.search.includes(word)))
    if (query) {
      const rank = entry => entry.name === query ? 0 : entry.name.startsWith(query) ? 1 : entry.name.includes(query) ? 2 : 3
      filtered.sort((a, b) => rank(a) - rank(b))
    }
    results.replaceChildren()
    field.removeAttribute("aria-activedescendant")
    index = 0
    if (filtered.length) {
      appendRows()
      select(0)
    } else results.append(el("p", "muted", "No matches"))
  }
  function appendRows() {
    const start = results.childElementCount
    const end = Math.min(start + 50, filtered.length)
    for (let i = start; i < end; i++) {
      const {label, kind, key} = filtered[i]
      const row = el("div", "jump-option")
      row.id = "jump-" + i
      row.dataset.key = "jump-" + key
      row.setAttribute("role", "option")
      row.append(el("span", "", label), el("span", "meta", kind))
      row.onclick = () => choose(i)
      results.append(row)
    }
  }
  results.onscroll = () => {
    if (results.scrollHeight - results.scrollTop - results.clientHeight < 120) appendRows()
  }
  function open() {
    const wall = $("wall").parentElement
    choices = []
    const add = (kind, label, key, run, extra = "") => {
      choices.push({kind, label, key, run, name:label.toLowerCase(), search:[label, kind, extra].join(" ").toLowerCase()})
    }
    if (!wall.hidden) {
      const grid = wall.classList.contains("grid")
      if (!grid) add("Action", "Center", "center", () => wall.querySelector('[data-key="center"]').click())
      add("Action", grid ? "Canvas" : "Grid", "grid", () => document.querySelector('[data-key="grid"]').click(), "Grid Canvas")
    }
    entries(add)
    if (moods) for (const option of $("mood").options) {
      add("Mood", option.text, "mood-" + (option.value || "all"), () => {
        $("mood").value = option.value
        $("mood").dispatchEvent(new Event("change"))
      })
    }
    field.value = ""
    dialog.showModal()
    field.focus()
    search()
  }
  $("jump").onclick = open
  if (searchField) {
    searchField.setAttribute("aria-keyshortcuts", "/")
    $("jump").setAttribute("aria-keyshortcuts", "Meta+k Control+k")
    $("jump").title = "Quick jump (⌘K or Ctrl+K)"
  }
  field.oninput = search
  field.onkeydown = event => {
    if (event.isComposing) return
    if (event.key === "ArrowDown") select(index + 1)
    else if (event.key === "ArrowUp") select(index - 1)
    else if (event.key === "Enter") choose(index)
    else return
    event.preventDefault()
  }
  dialog.onclick = event => {
    if (event.target === dialog) dialog.close()
  }
  document.addEventListener("keydown", event => {
    if (event.defaultPrevented || event.isComposing || event.altKey) return
    const chord = (event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k"
    const slash = isSearchShortcut(event)
    if (!chord && !slash || document.querySelector(".social-dialog[open], #lightbox[open]")) return
    event.preventDefault()
    if (slash && searchField?.getClientRects().length) searchField.focus()
    else if (!dialog.open) open()
    else field.focus()
  })
}

window.PourSocial = (() => {
  const key = "pour-social-v1"
  const resolving = new Map()
  const validHandle = value => typeof value === "string" && /^[a-z0-9_][a-z0-9_-]{1,22}[a-z0-9_]$/.test(value)
  const validItem = value => typeof value === "string" && /^[a-zA-Z0-9_-]{1,128}$/.test(value)
  const validHash = value => typeof value === "string" && /^[0-9a-f]{64}$/.test(value)
  const base = value => {
    const url = http(value)
    return url && !/[?#]/.test(url) ? url.replace(/\/$/, "") : ""
  }
  const same = (a, b) => a.handle === b.handle && a.board_slug === b.board_slug && a.item_id === b.item_id &&
    a.flow_slug === b.flow_slug && a.node_url === b.node_url
  const followedSite = (state, handle) => state?.following.find(item => item.handle === handle)?.node_url
  const contains = (board, ref) => board.references.some(item => same(item, ref) && (!ref.hash || ref.hash === item.hash))
  const storageError = "Couldn’t access your boards. Check this browser’s site storage and try again."
  let state

  function sourceLink(ref) {
    if (ref.flow_slug) return ref.board_url + "?flow=" + encodeURIComponent(ref.flow_slug)
    return ref.item_id ? ref.board_url + "?item=" + encodeURIComponent(ref.item_id) : ref.board_url
  }
  const screenId = value => typeof value === "string" && /^[a-f0-9]{16}$/.test(value)
  const stepCount = steps => Array.isArray(steps) && steps.length > 0 && steps.length <= 128
  const annotations = ["screen_name", "caption", "interaction"]
  const validAnnotations = step => annotations.every(key => step[key] === undefined ||
    typeof step[key] === "string" && !/[\uD800-\uDFFF]/u.test(step[key]))
  const screenTypes = new Set(["image/jpeg", "image/gif", "image/png", "image/webp", "image/svg+xml",
    "video/mp4", "video/webm", "font/ttf", "font/otf", "text/html"])
  function flowSteps(board, flow) {
    if (!validSlug(flow?.slug) || !Array.isArray(board.flows) || board.flows.filter(f => f?.slug === flow.slug).length !== 1)
      throw Error("This flow isn’t available on the board.")
    if (!Array.isArray(flow.steps) || !flow.steps.length) throw Error("This flow has no steps.")
    const items = new Map()
    for (const item of board.items) {
      if (item) items.set(item.id, items.has(item.id) ? null : item)
    }
    return flow.steps.map(step => {
      const item = items.get(step?.item_id)
      if (!screenId(item?.id) || !validHash(item.hash) || item.kind !== "save" || item.styleguide || !validAnnotations(step) ||
          !screenTypes.has(item.mime) || item.thumb_sha256 && !validHash(item.thumb_sha256))
        throw Error("A screen in this flow is missing or invalid.")
      return {step, item}
    })
  }
  async function stepRevision(steps) {
    if (!stepCount(steps)) throw Error("Choose a flow with 1–128 steps.")
    const encoder = new TextEncoder()
    const lines = steps.map(({step, item}) => {
      const fields = [item.id, item.hash]
      for (const key of annotations) {
        const value = step[key] ?? ""
        fields.push(encoder.encode(value).length, value)
      }
      return fields.join(":")
    })
    const digest = await crypto.subtle.digest("SHA-256", encoder.encode(lines.join("\n")))
    return Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("")
  }
  async function flowRevision(board, flow) {
    return stepRevision(flowSteps(board, flow))
  }
  function validReference(ref) {
    if (!validHandle(ref?.handle) || !validSlug(ref.board_slug) || !ref.node_url || base(ref.node_url) !== ref.node_url ||
        ref.board_url !== ref.node_url + "/b/" + ref.board_slug + "/") return false
    if (ref.kind === "flow") return ref.item_id === undefined && validSlug(ref.flow_slug) && validHash(ref.hash) &&
      stepCount(ref.steps) && ref.steps.every(step => screenId(step?.item_id) && validHash(step.hash) && validAnnotations(step))
    return ref.flow_slug === undefined && ref.steps === undefined && (ref.item_id == null || validItem(ref.item_id) && validHash(ref.hash))
  }
  function sourceFields(value, onItem) {
    const address = http(value)
    const source_url = creditLink(address)
    return {source_url, source_on_item:!source_url && (onItem === true || !!address) ? true : undefined}
  }
  function read() {
    const raw = localStorage.getItem(key)
    if (raw === null) return {format:"pour-references", version:1, following:[], boards:[]}
    const saved = JSON.parse(raw)
    if (saved?.format !== "pour-references" || saved.version !== 1 ||
        !Array.isArray(saved.following) || !saved.following.every(item => validHandle(item?.handle) && base(item.node_url)) ||
        !Array.isArray(saved.boards) || !saved.boards.every(board => validItem(board?.id) && typeof board.title === "string" &&
          Array.isArray(board.references) && board.references.every(validReference))) throw Error(storageError)
    for (const board of saved.boards) {
      for (const ref of board.references) {
        Object.assign(ref,sourceFields(ref.source_url,ref.source_on_item))
        ref.rights = publicRights(ref.rights)
      }
    }
    return saved
  }
  function snapshot() {
    if (state === undefined) {
      try { state = read() } catch { state = null }
    }
    return state
  }
  function refresh(restored = false) {
    state = undefined
    for (const button of document.querySelectorAll("[data-social]")) update(button)
    window.dispatchEvent(new CustomEvent("pour-social-change", {detail:{restored}}))
  }
  window.addEventListener("storage", event => {
    if (event.key === key || event.key === null) refresh()
  })
  window.addEventListener("pageshow", event => {
    if (event.persisted && state !== undefined) refresh(true)
  })
  async function write(change, dialog) {
    if (!navigator.locks) {
      notice("Open Pour over HTTPS in a browser that supports Web Locks to make changes.")
      return false
    }
    try {
      const committed = await navigator.locks.request(key, () => {
        const next = read()
        if (change(next) === false) return false
        localStorage.setItem(key, JSON.stringify(next))
        return true
      })
      refresh()
      return committed
    } catch (error) {
      const message = error.name === "QuotaExceededError" ? "This browser is out of storage. Your saved boards haven’t changed." : storageError
      if (dialog) dialogError(dialog, message)
      else notice(message)
      return false
    }
  }
  function toast(message, destination, title) {
    notice(message, 5000)
    const go = link(destination, title)
    go.dataset.key = "notice-open"
    $("notice").append(" ", go)
  }
  function validThumbnail(node, url) {
    const prefix = node + "/thumbs/"
    return typeof url === "string" && url.startsWith(prefix) && validHash(url.slice(prefix.length))
  }
  function listing(board) {
    const node_url = base(board?.node_url)
    const handle = board?.handle?.replace?.(/^@/, "")
    if (!node_url || !validHandle(handle) || !publicListing(board)) return
    const thumbnails = [...new Set((Array.isArray(board.thumbnails) ? board.thumbnails : [])
      .filter(url => validThumbnail(node_url, url)))]
    return {...board, handle, node_url, thumbnails}
  }
  async function publicJSON(path, signal) {
    const timeout = AbortSignal.timeout(15000)
    const response = await fetch(path, {credentials:"omit", redirect:"error", referrerPolicy:"no-referrer", cache:"no-store",
      signal:signal ? AbortSignal.any([signal, timeout]) : timeout})
    if (!response.ok) throw Error()
    return JSON.parse(new TextDecoder("utf-8", {fatal:true}).decode(await boundedBytes(response)))
  }
  async function fetchProfile(handle, signal) {
    if (!validHandle(handle)) throw Error("This creator link is incomplete.")
    try {
      const data = await publicJSON("/api/handles/" + handle, signal)
      const node_url = base(data.node_url)
      if (data.verified !== true || data.handle !== handle || !node_url) throw Error()
      const boards = (data.boards || []).map(listing).filter(board => board?.handle === handle && board.node_url === node_url)
      return {handle, node_url, boards, display_name:data.display_name, bio:data.bio}
    } catch {
      throw Error("Couldn’t verify @" + handle + " with the registry.")
    }
  }
  async function profile(handle, expectedSite, signal) {
    const creator = await fetchProfile(handle, signal)
    if (expectedSite && expectedSite !== creator.node_url) throw Error("@" + handle + " moved sites. Reload to see their current boards.")
    return creator
  }
  async function manifest(handle, slug, expectedSite, signal) {
    const creator = await profile(handle, expectedSite, signal)
    const board = creator.boards.find(board => board.slug === slug)
    if (!board) throw Error("This board isn’t listed by @" + handle + ".")
    return listedManifest(board, signal)
  }
  async function listedManifest(board, signal) {
    const {slug} = board
    const url = board.node_url + "/boards/" + slug + "/board.json"
    try {
      const data = await publicJSON(url, signal)
      if (data.slug !== slug || data.visibility !== "public" || !Array.isArray(data.items) || data.items.length > 10000) throw Error()
      const ids = new Set()
      const items = data.items.filter(item => {
        if (!validItem(item?.id)) return false
        if (ids.has(item.id)) throw Error()
        ids.add(item.id)
        return validHash(item.hash) && ["save", "note", "styleguide"].includes(item.kind) &&
          (!item.thumb_sha256 || validHash(item.thumb_sha256))
      })
      return {...board, title:data.title || board.title, description:data.description || "", items,
        cover_item_id:data.cover_item_id, flows:Array.isArray(data.flows) ? data.flows : []}
    } catch {
      throw Object.assign(Error("Couldn’t open this board."), {boardURL:board.node_url + "/b/" + board.slug + "/"})
    }
  }
  async function resolveReference(handle, slug, id, expected, signal) {
    const board = await manifest(handle, slug, expected?.node_url, signal)
    if (expected?.kind === "flow" || expected?.flow_slug != null) {
      if (id != null || expected.kind !== "flow" || !validSlug(expected.flow_slug) || !validHash(expected.hash) || !expected.node_url)
        throw Error("This flow link is incomplete.")
      const flow = board.flows.find(entry => entry?.slug === expected.flow_slug)
      const steps = flowSteps(board, flow)
      const hash = await stepRevision(steps)
      if (hash !== expected.hash) throw Error("This flow changed. Open it again to review the latest steps.")
      return flowReference(board, flow, hash, steps)
    }
    const item = id == null ? null : board.items.find(item => item.id === id)
    if (id != null && !item) throw Error("This save is no longer on the board.")
    if (expected?.hash && item?.hash !== expected.hash) throw Error("This save changed. Reload to see the new version.")
    return reference(board, item)
  }
  function reference(board, item) {
    const {handle, node_url, slug, title} = board
    const ref = {handle, node_url, board_slug:slug, board_title:title, board_url:node_url + "/b/" + slug + "/"}
    if (!item) return {...ref, kind:"board", title, thumbnails:board.thumbnails.slice(0, 3)}
    const {id, hash, kind, width, height} = item
    const credit = source => {
      const node = base(source?.node_url)
      if (typeof source?.handle !== "string" || !validSlug(source.board_slug) || !validItem(source.item_id) || !node) return
      return {handle:source.handle, node_url:node, board_slug:source.board_slug, item_id:source.item_id}
    }
    const original = credit(item.original_source)
    const note = kind === "note" && typeof item.note === "string" && item.note.trim() ? item.note : undefined
    const author = typeof item.author === "string" && item.author.trim() ? item.author : undefined
    const caption = typeof item.caption === "string" ? item.caption.trim().slice(0, 2048) || undefined : undefined
    ref.item_id = id
    return {...ref, kind, title:item.title || id, item_url:sourceLink(ref), hash, width, height, source:credit(item.source),
      thumb_sha256:validHash(item.thumb_sha256) ? item.thumb_sha256 : undefined,
      ...(original ? {original_source:original} : {}),
      note, author, caption, ...sourceFields(item.source_url), mime:item.mime, rights:publicRights(item.rights),
      tags:Array.isArray(item.tags) ? item.tags.filter(t => typeof t === "string" && t.length <= 80).slice(0,24) : undefined,
      colors:item.styleguide ? colors(Object.values(item.styleguide.colors || {})).slice(0, 8) : undefined}
  }
  function flowCredit(source) {
    if (!source || source.node_url.length > 300) return
    const handle = source.handle.replace(/^@/, "")
    if (validHandle(handle)) return source
    const site = new URL(source.node_url)
    if (site.protocol === "https:" && site.hostname === handle && handle.length <= 253 && handle.includes(".") &&
        /[a-z]/.test(handle.split(".").at(-1)) && handle.split(".").every(label => label.length <= 63 && validSlug(label) && !label.includes("_")))
      return source
  }
  function flowReference(board, flow, hash, selection) {
    const text = (value, limit = 256) => typeof value === "string" ? value.trim().slice(0, limit) : ""
    const {handle, node_url, slug:board_slug} = board
    const steps = selection.map(({step, item}) => {
      const ref = reference(board, item)
      const {screen_name = "", caption = "", interaction = ""} = step
      return {item_id:item.id, hash:item.hash, mime:item.mime, thumb_sha256:ref.thumb_sha256,
        width:Number.isSafeInteger(item.width) ? item.width : 0, height:Number.isSafeInteger(item.height) ? item.height : 0,
        title:text(item.title) || item.id, screen_name, caption, interaction, author:text(ref.author) || undefined,
        item_caption:ref.caption !== caption ? ref.caption : undefined, rights:ref.rights,
        source:flowCredit(ref.source), original_source:flowCredit(ref.original_source),
        source_url:ref.source_url?.length <= 2048 ? ref.source_url : undefined, source_on_item:ref.source_on_item}
    })
    const ref = {kind:"flow", handle, node_url, board_slug, board_title:text(board.title) || board_slug,
      board_url:node_url + "/b/" + board_slug + "/", flow_slug:flow.slug, title:text(flow.title) || flow.slug,
      app_name:text(flow.app_name), hash, steps}
    if (node_url.length > 300 || new Blob([JSON.stringify(ref)]).size > 1_000_000) throw Error("This flow is too large to save in this browser.")
    return ref
  }
  function preview(ref, large = false) {
    if (ref.kind === "flow") return pic(ref.node_url + "/thumbs/" + ref.steps[0].hash, "")
    if (ref.kind === "styleguide") {
      const specimen = el("span", "social-specimen")
      specimen.append(el("span", "", "Aa"))
      const band = el("span", "band")
      for (const hex of colors(ref.colors)) {
        const color = el("span")
        color.style.background = hex
        band.append(color)
      }
      specimen.append(band)
      return specimen
    }
    if (validHash(ref.hash)) {
      const blob = ref.node_url + "/blobs/" + ref.hash
      if (large && ref.mime?.startsWith("video/")) {
        const video = el("video")
        video.src = blob
        video.controls = true
        video.dataset.key = "play-save"
        return video
      }
      return large ? pic(blob, ref.title) : pic(ref.node_url + "/thumbs/" + ref.hash, "")
    }
    const thumb = ref.thumbnails?.[0]
    if (validThumbnail(ref.node_url, thumb)) return pic(thumb, "")
    return el("span", "unavailable", "Board")
  }
  function update(button) {
    const {social, handle, board, item, site, hash} = button.dataset
    const saved = snapshot()
    const follow = social === "follow"
    const previous = followedSite(saved, handle)
    const active = follow ? !!site && site === previous :
      saved?.boards.some(group => contains(group, {handle, node_url:site, board_slug:board, item_id:item, hash}))
    const moved = follow && site && previous && !active
    button.textContent = follow ? (active ? "Following" : "Follow") : (active ? "Saved" : "Save")
    button.setAttribute("aria-label", follow ? (active ? "Unfollow @" : "Follow @") + handle + (moved ? " at their new site" : "") :
      (active ? "Manage saved " : "Save ") + (button.dataset.title || (item ? "item" : "board " + board.replaceAll("-", " "))) + " by @" + handle)
    button.setAttribute("aria-pressed", !!active)
    button.title = follow ? (active ? "Unfollow @" : "Follow @") + handle + " in this browser" : "Choose a private board"
    if (moved) button.setAttribute("aria-haspopup", "dialog")
    else if (follow) button.removeAttribute("aria-haspopup")
  }
  function bind(button, site) {
    if (site) button.dataset.site = site
    else {
      const handle = button.dataset.handle
      if (!resolving.has(handle)) resolving.set(handle, profile(handle).finally(() => resolving.delete(handle)))
      resolving.get(handle).then(creator => {
        button.dataset.site = creator.node_url
        update(button)
      }).catch(() => {})
    }
    update(button)
    return button
  }
  async function follow(handle, site, dialog) {
    const approved = dialog?.dataset.previous
    const creator = await profile(handle, site)
    const current = creator.node_url
    const committed = await write(next => {
      if (dialog && !dialog.open) return false
      const previous = followedSite(next, handle)
      if (previous === current) return false
      if (previous && previous !== approved) {
        notice("The followed site changed. Review the creator again.")
        return false
      }
      next.following = next.following.filter(entry => entry.handle !== handle)
      next.following.unshift({handle, node_url:current, followed_at:Date.now()})
    })
    if (!committed) return
    dialog?.close()
    toast("Following @" + handle + " in this browser.", "/discover?view=following", "View feed")
  }
  async function unfollow(handle, site) {
    if (await write(next => {
      if (followedSite(next, handle) !== site) return false
      next.following = next.following.filter(entry => entry.handle !== handle)
    })) notice("Unfollowed @" + handle)
  }
  function followButton(handle, node = "") {
    const button = action("", async () => {
      if (button.ariaBusy === "true") return
      button.ariaBusy = "true"
      try {
        const site = button.dataset.site
        if (button.getAttribute("aria-pressed") === "true") await unfollow(handle, site)
        else if (followedSite(snapshot(), handle) || !site) await confirmAction("follow", handle, undefined, undefined, {node_url:site})
        else await follow(handle, site)
      } catch (error) { notice(error.message) }
      finally { button.ariaBusy = "false" }
    }, "social-follow", "follow-" + handle)
    Object.assign(button.dataset, {social:"follow", handle})
    return bind(button, node)
  }
  function saveButton(handle, board, item, expected = {}) {
    const hash = item && expected.hash
    const button = action("", () => confirmAction("save", handle, board, item, {node_url:button.dataset.site, hash}), "social-save",
      "save-" + handle + "-" + board + (item ? "-" + item : ""))
    Object.assign(button.dataset, {social:"save", handle, board})
    if (item) button.dataset.item = item
    if (hash) button.dataset.hash = hash
    if (expected.title) button.dataset.title = expected.title
    button.setAttribute("aria-haspopup", "dialog")
    return bind(button, expected.node_url)
  }
  function panel(title) {
    const dialog = el("dialog", "social-dialog")
    dialog.setAttribute("aria-labelledby", "social-heading")
    const row = el("div", "row")
    const heading = el("h2", "", title)
    heading.id = "social-heading"
    const close = action("Close", () => dialog.close(), "", "social-close")
    row.append(heading, close)
    dialog.append(row)
    dialog.onclose = () => {
      if (dialog.contains($("notice"))) document.body.append($("notice"))
      dialog.remove()
    }
    dialog.setAttribute("closedby", "any")
    document.body.append(dialog)
    dialog.showModal()
    return dialog
  }
  function syncDialog(dialog, render) {
    render()
    window.addEventListener("pour-social-change", render)
    dialog.addEventListener("close", () => window.removeEventListener("pour-social-change", render), {once:true})
  }
  function dialogError(dialog, message) {
    if (!dialog.open) return
    const alert = dialog.querySelector(".board-error")
    alert.textContent = message
    alert.scrollIntoView({block:"nearest"})
  }
  async function saveInto(dialog, ref, change) {
    if (!dialog.open || dialog.ariaBusy === "true") return false
    dialog.ariaBusy = "true"
    try {
      const fresh = ref && await resolveReference(ref.handle, ref.board_slug, ref.item_id, ref)
      return await write(next => dialog.open && change(next, fresh), dialog)
    } catch (error) {
      dialogError(dialog, error.message)
      return false
    } finally {
      dialog.ariaBusy = "false"
    }
  }
  function boardForm(dialog, ref) {
    const form = el("form", "board-form")
    const input = el("input")
    input.placeholder = "New board name"
    input.setAttribute("aria-label", "New board name")
    input.dataset.key = "board-name"
    input.maxLength = 80
    input.autocomplete = "off"
    input.required = true
    const create = action(ref ? "Create and save" : "Create board", null, "primary", "create-board")
    create.type = "submit"
    const error = el("p", "board-error")
    error.setAttribute("role", "alert")
    form.append(input, create, error)
    form.onsubmit = async event => {
      event.preventDefault()
      const title = input.value.trim()
      const id = crypto.getRandomValues(new Uint32Array(3)).join("-")
      if (!title) error.textContent = "Give your board a name."
      else if (await saveInto(dialog, ref, (next, fresh) => {
        if (next.boards.some(board => board.title.toLowerCase() === title.toLowerCase())) {
          error.textContent = "You already have a board with this name."
          return false
        }
        next.boards.unshift({id, title, created_at:Date.now(), references:fresh ? [{...fresh, saved_at:Date.now()}] : []})
      })) {
        dialog.close()
        toast(ref ? "Saved to " + title : "Created " + title, "/discover?view=saved#" + id, "Open board")
        return
      }
      input.focus()
    }
    input.oninput = () => error.textContent = ""
    dialog.append(form)
  }
  function newBoard() {
    const dialog = panel("New board")
    dialog.append(el("p", "muted", "Private to this browser. Only links and credits are saved."))
    boardForm(dialog)
    dialog.querySelector("input").focus()
  }
  function chooseBoard(dialog, ref) {
    const choices = el("div", "board-choices")
    dialog.append(choices)
    function choice(board) {
      const saved = contains(board, ref)
      const button = action("", async () => {
        let open = false
        const committed = await saveInto(dialog, saved ? null : ref, (next, fresh) => {
          const target = next.boards.find(item => item.id === board.id)
          if (!target) {
            dialogError(dialog, "This board is no longer available. Choose another board.")
            return false
          }
          open = contains(target, ref)
          if (open) return false
          if (saved) {
            dialogError(dialog, "Removed in another tab. Choose Save to add it again.")
            return false
          }
          if (fresh.kind === "flow" && target.references.some(item => same(item, fresh))) {
            dialogError(dialog, "This board already has another version of the flow. Choose a different board or create one.")
            return false
          }
          target.references = target.references.filter(item => !same(item, fresh))
          target.references.unshift({...fresh, saved_at:Date.now()})
        })
        if (!open && !committed) return
        dialog.close()
        if (open) location.assign("/discover?view=saved#" + board.id)
        else toast("Saved to " + board.title, "/discover?view=saved#" + board.id, "Open board")
      }, "", "choose-" + board.id)
      const info = el("span")
      info.append(el("span", "", board.title), el("span", "meta", board.references.length === 1 ? "1 reference" : board.references.length + " references"))
      const first = board.references[0]
      button.append(first ? preview(first) : el("span", "blank-cover"), info, el("span", "", saved ? "Saved ↗" : "Save"))
      return button
    }
    syncDialog(dialog, () => {
      const focused = choices.contains(document.activeElement) && document.activeElement.dataset.key
      choices.replaceChildren(...(snapshot()?.boards || []).map(choice))
      if (focused) choices.querySelector('[data-key="' + focused + '"]')?.focus({preventScroll:true})
    })
    boardForm(dialog, ref)
  }
  function confirmFollow(dialog, creator) {
    const {handle, node_url} = creator
    const info = el("p", "muted")
    const feed = link("/discover?view=following", "Already following · View feed", "primary")
    feed.dataset.key = "open-following"
    const submit = action("Follow", async () => {
      if (submit.ariaBusy === "true") return
      submit.ariaBusy = "true"
      try { await follow(handle, node_url, dialog) }
      catch (error) { dialogError(dialog, error.message) }
      finally { submit.ariaBusy = "false" }
    }, "primary", (document.querySelector('[data-key="follow-' + handle + '"]') ? "confirm-follow-" : "follow-") + handle)
    const error = el("p", "board-error")
    error.setAttribute("role", "alert")
    dialog.append(info, submit, feed, error)
    syncDialog(dialog, () => {
      const previous = followedSite(snapshot(), handle)
      const moved = previous && previous !== node_url
      dialog.dataset.previous = previous || ""
      info.textContent = moved ? "Switch from " + previous + " to " + node_url + "? Saved links stay unchanged." : "Your follows stay in this browser."
      submit.textContent = moved ? "Follow new site" : "Follow"
      submit.hidden = previous === node_url
      feed.hidden = !submit.hidden
    })
  }
  function flowStrip(ref) {
    const strip = el("ol", "flow-picker")
    strip.tabIndex = 0
    strip.dataset.key = "flow-steps"
    strip.setAttribute("aria-label", "Flow steps")
    for (const [index, step] of ref.steps.entries()) {
      const cell = el("li")
      cell.append(preview({...step, node_url:ref.node_url}), el("span", "", (index + 1) + " · " + (step.screen_name || step.title)))
      strip.append(cell)
    }
    return strip
  }
  async function confirmAction(type, handle, slug, id, expected, query) {
    const flow = type === "save-flow"
    const save = flow || type === "save"
    const dialog = panel(flow ? "Save flow" : save ? "Save to board" : "Follow creator")
    const status = el("p", "muted", "Loading preview…")
    status.setAttribute("role", "status")
    dialog.append(status)
    try {
      if (query && (flow || query.has("flow") || query.has("flow_slug") || query.has("revision") || query.has("site") || query.getAll("action").length > 1)) {
        const keys = ["action", "handle", "board", "flow", "revision", "site"]
        if (!flow || keys.some(key => query.getAll(key).length !== 1) || [...query.keys()].some(key => !keys.includes(key)) ||
            !validHandle(handle) || !validSlug(slug) || !validSlug(query.get("flow")) || !validHash(query.get("revision")) ||
            !query.get("site") || base(query.get("site")) !== query.get("site"))
          throw Error("Invalid flow link. Open the flow on the creator’s site and choose Save flow again.")
        expected = {kind:"flow", flow_slug:query.get("flow"), hash:query.get("revision"), node_url:query.get("site")}
      }
      if (flow && expected?.kind !== "flow") throw Error("This flow link is incomplete.")
      const creator = save ? null : await profile(handle, expected?.node_url)
      const ref = save ? await resolveReference(handle, slug, id, expected) :
        creator.boards.length ? reference(creator.boards[0]) : null
      if (!dialog.open) return
      const source = el("div", "social-source")
      const info = el("div")
      info.append(el("h3", "", save ? ref.title : creator.display_name || "@" + handle))
      const credit = save && (id || flow) ? ref.board_title : new URL((creator || ref).node_url).host
      const origin = link(save ? sourceLink(ref) : "/@" + handle, "@" + handle + " · " + credit, "muted")
      origin.dataset.key = "social-source"
      origin.rel = "noreferrer"
      info.append(origin)
      if (!save && creator.bio) info.append(el("p", "muted", creator.bio))
      if (ref && !flow) source.append(preview(ref))
      source.append(info)
      status.replaceWith(source)
      if (save) {
        if (flow) {
          const count = ref.steps.length
          dialog.append(flowStrip(ref), el("p", "muted", count + (count === 1 ? " step" : " steps") + " · Private to this browser"))
        } else dialog.append(el("p", "muted", "Private to this browser. Only links and credits are saved."))
        chooseBoard(dialog, ref)
      } else confirmFollow(dialog, creator)
    } catch (error) {
      status.textContent = error.message
      if (error.boardURL) {
        const original = link(error.boardURL, "Visit the creator’s site ↗")
        original.dataset.key = "original-board"
        original.rel = "noreferrer"
        dialog.append(original)
      }
    }
  }
  async function remove(id, ref) {
    const committed = await write(next => {
      const group = next.boards.find(group => group.id === id)
      if (!group || !contains(group, ref)) return false
      group.references = group.references.filter(item => !same(item, ref))
    })
    if (!committed) return
    notice("Removed from board", 10000)
    const undo = action("Undo", async () => {
      if (await write(next => {
        const group = next.boards.find(group => group.id === id)
        if (!group || group.references.some(item => same(item, ref))) return false
        group.references.push(ref)
        group.references.sort((a,b) => b.saved_at - a.saved_at)
      })) notice("Restored to board")
    }, "", "undo-remove")
    $("notice").append(undo)
    undo.focus({preventScroll:true})
  }
  return {followButton, saveButton, snapshot, listing, manifest, listedManifest, reference, flowSteps, flowRevision, resolveReference, sourceLink, preview, confirmAction, newBoard, remove, unfollow}
})()
