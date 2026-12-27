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
function http(value) {
  try {
    const url = new URL(value)
    if (["https:", "http:"].includes(url.protocol) && !url.username && !url.password) return url.href
  } catch {}
  return ""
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
function notice(message) {
  const toast = $("notice")
  const parent = document.querySelector("dialog[open]") || document.body
  if (toast.parentElement !== parent) parent.append(toast)
  toast.textContent = message
  clearTimeout(noticeTimer)
  noticeTimer = setTimeout(() => toast.textContent = "", 2800)
}
async function copy(text, done = "Copied") {
  try {
    await navigator.clipboard.writeText(text)
    notice(done)
  } catch {
    window.prompt("Copy this text", text)
  }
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
    dot.style.setProperty("--color", hex)
    if (change) dot.setAttribute("aria-pressed", selected === hex)
    bar.append(dot)
  }
  if (selected) bar.append(action(selected + " ⧉", () => copy(selected), "hex", "copy-color"))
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
const root = document.documentElement
try { root.dataset.theme = localStorage.getItem("pour-theme") || "" } catch {}
$("theme").onclick = () => {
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

function spatialWall(stage, makeCard, labelHeight = 0) {
  const field = stage.parentElement
  const plane = el("div", "plane")
  const motion = matchMedia("(prefers-reduced-motion: reduce)")
  stage.style.setProperty("--label-height", labelHeight + "px")
  const mounted = new Map()
  const chunks = new Map()
  const origin = {x:0, y:0, zoom:1}
  const camera = {...origin}
  let items = [], grid = motion.matches, compact, size, width, height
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
  field.prepend(hud)

  function paint() {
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
      const offset = (cx * 487) % size - (compact ? 0 : 1.5 * labelHeight)
      for (let cy = chunkAt(top-pad-offset); cy <= chunkAt(bottom+pad-offset); cy++) {
        const key = cx + "," + cy
        activeChunks.add(key)
        if (!chunks.has(key)) chunks.set(key, masonry(items, cx, cy, size, labelHeight, compact))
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

  function moveTo(to, duration = 200) {
    stop()
    if (motion.matches || Math.hypot(to.x - camera.x, to.y - camera.y) > size * 2) Object.assign(camera, to)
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
    if (compact !== (width < 600)) {
      compact = width < 600
      size = compact ? (labelHeight ? 1040 : 800) : 1408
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
    field.hidden = !items.length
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
  motion.addEventListener("change", () => setGrid(motion.matches))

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
    Object.assign(camera, origin)
    setGrid(grid)
    if (refresh && !motion.matches) stage.animate({opacity:[.4, 1]}, {duration:160, easing:"ease-out"})
  }
}
