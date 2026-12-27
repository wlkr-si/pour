const $ = id => document.getElementById(id)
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

function neighborhood(x, y) {
  const r = Math.max(Math.abs(x), Math.abs(y))
  if (!r) return 0
  const edge = y === -r ? r + x : x === r ? 3*r + y : y === r ? 5*r - x : 7*r - y
  return (2*r - 1) ** 2 + edge
}

function masonry(items, cx, cy, size, labelHeight, compact) {
  const number = neighborhood(cx, cy)
  const seed = Math.imul(number, 2654435761) >>> 0
  const gap = 32
  const count = compact ? (labelHeight ? 8 : 9) : (labelHeight ? 13 : 16)
  const cards = Array.from({length:count}, (_, i) => {
    const slot = (i + seed % count) % count
    const index = (number * count + slot) % items.length
    const item = items[index]
    const ratio = item.width > 0 && item.height > 0 ? item.width / item.height : [1.32, .84, 1.64, 1, 1.18][(index + seed) % 5]
    return {index, ratio:Math.min(2.2, Math.max(.5, ratio))}
  })
  const hero = compact ? (labelHeight ? 336 : 272) : Math.round(400 + Math.min(1.6, cards[0].ratio) * 80)
  const side = compact ? (size - hero - 3*gap) / 2 : 284 + seed % 49
  const free = size - hero - side - (compact ? 3 : 4) * gap
  const study = Math.round(free * (.46 + (seed % 7) / 100))
  const widths = compact ? [side, hero, free] : [side, hero, study, free - study]
  const lanes = widths.map(width => ({width, fill:0, cards:[]}))
  const primary = lanes[1]
  const wings = lanes.filter(lane => lane !== primary)
  const order = [primary, ...wings]
  cards.forEach((card, i) => {
    const remaining = 3 - primary.cards.length
    const available = remaining ? lanes : wings
    const shortest = available.reduce((a, b) => a.fill <= b.fill ? a : b)
    const lane = order[i] || (cards.length - i === remaining ? primary : shortest)
    card.width = lane.width
    card.height = Math.max(132, Math.min(556, lane.width / card.ratio))
    lane.fill += card.height + gap + labelHeight
    if (lane.cards.length % 2) lane.cards.unshift(card)
    else lane.cards.push(card)
  })
  if (seed & 1) lanes.reverse()
  let x = gap / 2
  for (const lane of lanes) {
    const fixed = lane.cards.length * (gap + labelHeight)
    const scale = (size - fixed) / (lane.fill - fixed)
    let y = gap / 2
    for (const card of lane.cards) {
      card.x = x
      card.y = Math.round(y)
      y += card.height * scale + labelHeight + gap
      card.height = Math.round(y) - gap - card.y
    }
    x += lane.width + gap
  }
  return cards
}

function spatialWall(stage, makeCard, labelHeight = 0, {canvasOnly = false, startInGrid = false, finite = false, toggleHost} = {}) {
  const field = stage.parentElement
  const plane = el("div", "plane")
  const motion = matchMedia("(prefers-reduced-motion: reduce)")
  stage.style.setProperty("--label-height", labelHeight + "px")
  const mounted = new Map()
  const chunks = new Map()
  const origin = {x:0, y:0, zoom:1}
  const camera = {...origin}
  let items = [], grid = !canvasOnly && (motion.matches || startInGrid), compact, size, width, height
  let frame = 0, travel, glide
  const hud = el("div", "hud")
  hud.setAttribute("role", "group")
  hud.setAttribute("aria-label", "View controls")
  const level = el("span", "level")
  const minus = action("−", () => zoomBy(1/1.25), "", "zoom-out")
  const plus = action("+", () => zoomBy(1.25), "", "zoom-in")
  minus.setAttribute("aria-label", "Zoom out")
  plus.setAttribute("aria-label", "Zoom in")
  const center = action("Center", () => moveTo(origin), "", "center")
  const toggle = action("", () => setGrid(!grid), "", "grid")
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
  if (!canvasOnly) field.prepend(hud, map)
  if (toggleHost) {
    toggle.hidden = true
    toggleHost.append(toggle)
  }
  const narrow = matchMedia("(max-width: 639px)")
  const dark = matchMedia("(prefers-color-scheme: dark)")
  const offsetY = cx => finite ? 0 : (cx * 487) % size - (compact ? 0 : 1.5 * labelHeight)
  let atlas, tracking, columns, rows
  function layout(cx, cy) {
    if (!finite) return masonry(items, cx, cy, size, labelHeight, compact)
    const col = cx + Math.floor(columns/2)
    const row = cy + Math.floor(rows/2)
    const index = row * columns + col
    if (col < 0 || col >= columns || row < 0 || index >= items.length) return []
    return [{index, width:size-24, height:size-24, x:12, y:12}]
  }

  function paintMap(halfW, halfH) {
    if (canvasOnly || narrow.matches) return
    const {x, y} = camera
    const scale = Math.min(28 / size, 40 / halfW, 26 / halfH)
    if (!atlas || tracking == null && (atlas.scale !== scale || Math.abs(x-atlas.x)*scale > 68 || Math.abs(y-atlas.y)*scale > 44)) {
      const cx = Math.round(x / size), cy = Math.round(y / size)
      atlas = {x:cx*size, y:cy*size, scale}
      const ctx = drawing.getContext("2d")
      ctx.setTransform(2, 0, 0, 2, 136, 88)
      ctx.clearRect(-68, -44, 136, 88)
      ctx.fillStyle = getComputedStyle(map).getPropertyValue("--line-strong")
      const cols = Math.ceil(68 / (size*scale) + .5)
      const rows = Math.ceil(44 / (size*scale) + 1.5)
      for (let i = cx-cols; i <= cx+cols; i++) {
        for (let j = cy-rows; j <= cy+rows; j++) {
          const cards = chunks.get(i + "," + j) || layout(i, j)
          for (const card of cards) {
            const left = ((i-cx-.5)*size + card.x)*scale
            const top = ((j-cy-.5)*size + offsetY(i) + card.y)*scale
            ctx.fillRect(left, top, card.width*scale, (card.height-labelHeight)*scale)
          }
        }
      }
    }
    viewport.style.width = 2 * halfW * atlas.scale + "px"
    viewport.style.height = 2 * halfH * atlas.scale + "px"
    viewport.style.transform = `translate(${(x-atlas.x-halfW)*atlas.scale}px,${(y-atlas.y-halfH)*atlas.scale}px)`
  }

  function teleport(event) {
    const box = drawing.getBoundingClientRect()
    const dx = Math.max(-68, Math.min(68, event.clientX - box.left - box.width/2))
    const dy = Math.max(-44, Math.min(44, event.clientY - box.top - box.height/2))
    moveTo({x:atlas.x + dx/atlas.scale, y:atlas.y + dy/atlas.scale, zoom:camera.zoom}, 160, true)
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
  for (const query of [narrow, dark]) query.addEventListener("change", () => {
    atlas = null
    resize()
  })

  function paint() {
    if (finite) {
      const clamp = (value, count) => Math.max(-(Math.floor(count/2)+.25)*size, Math.min((Math.floor((count-1)/2)+.25)*size, value))
      camera.x = clamp(camera.x, columns)
      camera.y = clamp(camera.y, rows)
    }
    const {x, y, zoom} = camera
    const halfW = width / (2 * zoom)
    const halfH = height / (2 * zoom)
    const pad = 280
    const left = x - halfW, right = x + halfW
    const top = y - halfH, bottom = y + halfH
    const chunkAt = value => Math.floor(value / size + .5)
    const baseX = chunkAt(x) * size, baseY = chunkAt(y) * size
    plane.style.transform = `translate3d(${width/2 + (baseX-x)*zoom}px,${height/2 + (baseY-y)*zoom}px,0) scale(${zoom})`
    const visible = new Set()
    const activeChunks = new Set()
    for (let cx = chunkAt(left-pad); cx <= chunkAt(right+pad); cx++) {
      const offset = offsetY(cx)
      for (let cy = chunkAt(top-pad-offset); cy <= chunkAt(bottom+pad-offset); cy++) {
        const key = cx + "," + cy
        activeChunks.add(key)
        if (!chunks.has(key)) chunks.set(key, layout(cx, cy))
        for (const card of chunks.get(key)) {
          const px = (cx - .5) * size + card.x
          const py = (cy - .5) * size + offset + card.y
          const endX = px + card.width, endY = py + card.height
          if (px > right+pad || endX < left-pad || py > bottom+pad || endY < top-pad) continue
          visible.add(card)
          let node = mounted.get(card)
          if (!node) {
            node = makeCard(items[card.index])
            for (const image of node.querySelectorAll("img")) image.loading = "eager"
            node.dataset.chunk = key
            node.dataset.index = card.index
            node.style.width = card.width + "px"
            node.style.height = card.height + "px"
            mounted.set(card, node)
            plane.append(node)
          }
          if (card.baseX !== baseX || card.baseY !== baseY) {
            node.style.left = px - baseX + "px"
            node.style.top = py - baseY + "px"
            card.baseX = baseX
            card.baseY = baseY
          }
          const hidden = px >= right || endX <= left || py >= bottom || endY <= top
          if (node.inert !== hidden) node.inert = hidden
        }
      }
    }
    for (const [card, node] of mounted) {
      if (!visible.has(card)) {
        node.remove()
        mounted.delete(card)
        delete card.baseX
      }
    }
    for (const key of chunks.keys()) if (!activeChunks.has(key)) chunks.delete(key)
    paintMap(halfW, halfH)
    stage.dataset.visibleCards = mounted.size
    stage.dataset.totalChunks = chunks.size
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

  function moveTo(to, duration = 200, teleport = false) {
    stop()
    if (motion.matches || !teleport && Math.hypot(to.x - camera.x, to.y - camera.y) > size * 2) Object.assign(camera, to)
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
    width = stage.clientWidth
    height = stage.clientHeight
    if (compact !== (width < 600) || finite && !size) {
      compact = width < 600
      size = compact ? (labelHeight ? 1040 : 800) : 1408
      if (finite) {
        size = compact ? Math.max(288, Math.min(336, width)) : 400
        columns = Math.ceil(Math.sqrt(items.length))
        rows = Math.ceil(items.length / columns)
        origin.x = columns % 2 ? 0 : -size/2
        origin.y = rows % 2 ? 0 : -size/2
        Object.assign(camera, origin)
      }
      stage.dataset.chunkSize = size
      plane.replaceChildren()
      mounted.clear()
      chunks.clear()
    }
    paint()
  }
  new ResizeObserver(resize).observe(stage)

  function setGrid(enabled) {
    stop()
    pointers.clear()
    stage.classList.remove("dragging")
    grid = enabled
    atlas = tracking = null
    field.hidden = !items.length
    if (toggleHost) {
      toggle.hidden = field.hidden
      hud.hidden = grid
    }
    field.classList.toggle("grid", grid)
    stage.classList.toggle("spatial", !grid)
    toggle.textContent = grid ? "Canvas" : "Grid"
    for (const control of [minus, level, plus, center]) control.hidden = grid
    plane.replaceChildren()
    chunks.clear()
    mounted.clear()
    stage.replaceChildren()
    if (grid || !items.length) {
      for (const item of items) stage.append(makeCard(item))
      stage.dataset.visibleCards = items.length
      stage.dataset.totalChunks = 0
    } else {
      stage.append(plane)
      resize()
    }
  }
  if (!canvasOnly) motion.addEventListener("change", () => setGrid(motion.matches))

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
    event.preventDefault()
    const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? height : 1
    if (event.ctrlKey) {
      zoomBy(Math.exp(-event.deltaY * unit * .004), ...relative(event.clientX, event.clientY), 120)
    } else {
      stop()
      camera.x += event.deltaX * unit / camera.zoom
      camera.y += event.deltaY * unit / camera.zoom
      draw()
    }
  }, {passive:false})

  stage.addEventListener("focusin", event => {
    if (grid || pointers.size || !event.target.matches(":focus-visible")) return
    const box = event.target.getBoundingClientRect()
    const view = stage.getBoundingClientRect()
    if (view.bottom < window.innerHeight) window.scrollBy(0, view.bottom - window.innerHeight)
    const insetX = Math.min(64, box.width)
    const insetY = Math.min(64, box.height)
    const dx = Math.min(0, box.right - view.left - insetX) + Math.max(0, box.left - view.right + insetX)
    const dy = Math.min(0, box.bottom - view.top - insetY) + Math.max(0, box.top - view.bottom + insetY + 80)
    if (dx || dy) moveTo({x:camera.x + dx/camera.zoom, y:camera.y + dy/camera.zoom, zoom:camera.zoom})
  })
  document.addEventListener("keydown", event => {
    if (grid || field.hidden || event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented ||
        event.target.closest("input,select,textarea,dialog,.strip,[contenteditable]")) return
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

  return next => {
    const refresh = items.length && next.length
    items = next
    if (finite) size = 0
    Object.assign(camera, origin)
    setGrid(grid)
    if (refresh && !motion.matches) stage.animate({opacity:[.4, 1]}, {duration:160, easing:"ease-out"})
  }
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
  const same = (a, b) => a.handle === b.handle && a.board_slug === b.board_slug && a.item_id === b.item_id && a.node_url === b.node_url
  const followedSite = (state, handle) => state?.following.find(item => item.handle === handle)?.node_url
  const contains = (board, ref) => board.references.some(item => same(item, ref) && (!ref.hash || ref.hash === item.hash))
  const storageError = "Couldn’t access your boards. Check this browser’s site storage and try again."
  let state

  function sourceLink(ref) {
    return ref.item_id ? ref.board_url + "?item=" + encodeURIComponent(ref.item_id) : ref.board_url
  }
  function validReference(ref) {
    return validHandle(ref?.handle) && validSlug(ref.board_slug) && ref.node_url && base(ref.node_url) === ref.node_url &&
      ref.board_url === ref.node_url + "/b/" + ref.board_slug + "/" &&
      (ref.item_id == null || validItem(ref.item_id) && validHash(ref.hash))
  }
  function read() {
    const raw = localStorage.getItem(key)
    if (raw === null) return {format:"pour-references", version:1, following:[], boards:[]}
    const saved = JSON.parse(raw)
    if (saved?.format !== "pour-references" || saved.version !== 1 ||
        !Array.isArray(saved.following) || !saved.following.every(item => validHandle(item?.handle) && base(item.node_url)) ||
        !Array.isArray(saved.boards) || !saved.boards.every(board => validItem(board?.id) && typeof board.title === "string" &&
          Array.isArray(board.references) && board.references.every(validReference))) throw Error(storageError)
    return saved
  }
  function snapshot() {
    if (state === undefined) {
      try { state = read() } catch { state = null }
    }
    return state
  }
  function refresh() {
    state = undefined
    for (const button of document.querySelectorAll("[data-social]")) update(button)
    window.dispatchEvent(new Event("pour-social-change"))
  }
  window.addEventListener("storage", event => {
    if (event.key === key || event.key === null) refresh()
  })
  window.addEventListener("pageshow", event => {
    if (event.persisted && state !== undefined) refresh()
  })
  async function write(change) {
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
    } catch {
      notice(storageError)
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
  async function fetchProfile(handle) {
    if (!validHandle(handle)) throw Error("This creator link is incomplete.")
    try {
      const data = await request("/api/handles/" + handle, {redirect:"error", cache:"no-store"})
      const node_url = base(data.node_url)
      if (data.verified !== true || data.handle !== handle || !node_url) throw Error()
      const boards = (data.boards || []).map(listing).filter(board => board?.handle === handle && board.node_url === node_url)
      return {handle, node_url, boards, display_name:data.display_name, bio:data.bio}
    } catch {
      throw Error("Couldn’t verify @" + handle + " with the registry.")
    }
  }
  async function profile(handle, expectedSite) {
    const creator = await fetchProfile(handle)
    if (expectedSite && expectedSite !== creator.node_url) throw Error("@" + handle + " moved sites. Reload to see their current boards.")
    return creator
  }
  async function manifest(handle, slug, expectedSite) {
    const creator = await profile(handle, expectedSite)
    const board = creator.boards.find(board => board.slug === slug)
    if (!board) throw Error("This board isn’t listed by @" + handle + ".")
    const url = board.node_url + "/boards/" + slug + "/board.json"
    try {
      const data = await request(url, {credentials:"omit", redirect:"error", referrerPolicy:"no-referrer", cache:"no-store"})
      if (data.slug !== slug || data.visibility !== "public" || !Array.isArray(data.items)) throw Error()
      const items = data.items.filter(item => validItem(item?.id) && validHash(item.hash))
      return {...board, title:data.title || board.title, description:data.description || "", items}
    } catch {
      throw Object.assign(Error("Couldn’t open this board."), {boardURL:board.node_url + "/b/" + board.slug + "/"})
    }
  }
  async function resolveReference(handle, slug, id, expected) {
    const board = await manifest(handle, slug, expected?.node_url)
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
    ref.item_id = id
    return {...ref, kind, title:item.title || id, item_url:sourceLink(ref), hash, width, height, source:credit(item.source),
      ...(original ? {original_source:original} : {}),
      source_url:http(item.source_url) || undefined, mime:item.mime, colors:item.styleguide ? colors(Object.values(item.styleguide.colors || {})).slice(0, 8) : undefined}
  }
  function preview(ref, large = false) {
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
      return large ? pic(blob, ref.title) : pic(ref.node_url + "/thumbs/" + ref.hash, "", blob)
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
      return await write(next => dialog.open && change(next, fresh))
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
  async function confirmAction(type, handle, slug, id, expected) {
    const save = type === "save"
    const dialog = panel(save ? "Save to board" : "Follow creator")
    const status = el("p", "muted", "Loading preview…")
    status.setAttribute("role", "status")
    dialog.append(status)
    try {
      const creator = save ? null : await profile(handle, expected?.node_url)
      const ref = save ? await resolveReference(handle, slug, id, expected) :
        creator.boards.length ? reference(creator.boards[0]) : null
      if (!dialog.open) return
      const source = el("div", "social-source")
      const info = el("div")
      info.append(el("h3", "", save ? ref.title : creator.display_name || "@" + handle))
      const credit = save && id ? ref.board_title : new URL((creator || ref).node_url).host
      const origin = link(save ? sourceLink(ref) : "/@" + handle, "@" + handle + " · " + credit, "muted")
      origin.dataset.key = "social-source"
      origin.rel = "noreferrer"
      info.append(origin)
      if (!save && creator.bio) info.append(el("p", "muted", creator.bio))
      if (ref) source.append(preview(ref))
      source.append(info)
      status.replaceWith(source)
      if (save) {
        dialog.append(el("p", "muted", "Private to this browser. Only links and credits are saved."))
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
  return {followButton, saveButton, snapshot, listing, manifest, reference, sourceLink, preview, confirmAction, newBoard, remove, unfollow}
})()
