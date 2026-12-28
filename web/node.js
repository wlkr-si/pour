const nodeHome = new URL(document.querySelector("header .logo").href)
nodeHome.pathname = nodeHome.pathname.replace(/\/$/, "") + "/"
nodeHome.search = nodeHome.hash = ""
const nodePath = path => nodeHome.pathname + path
const previews = new Map()
for (const image of document.querySelectorAll("#fallback .tile img")) {
  const hash = image.src.match(/\/previews\/([0-9a-f]{64})(?:\.jpg)?$/)?.[1]
  if (!hash) continue
  if (image.complete && !image.naturalWidth) image.src = nodePath("thumbs/" + hash)
  else previews.set(hash, image.src)
}
const hostedHandle = nodeHome.pathname.match(/^\/nodes\/(atelier|mono|pour-[a-z0-9-]{1,19})\/$/)?.[1]
const params = new URLSearchParams(location.search)
const route = location.pathname.startsWith(nodeHome.pathname) ? location.pathname.slice(nodeHome.pathname.length) : ""
const slug = route.match(/^b\/([a-z0-9_-]+)(?:\/index\.html|\/)?$/)?.[1] || params.get("board")
const embedded = params.get("embed") === "1"
const addressedFlow = slug && (embedded || !params.has("item")) && params.has("flow")
if (embedded) root.dataset.embed = "true"
const pathFor = board => nodePath("boards/" + encodeURIComponent(board.slug))
const boardLink = board => nodePath("b/" + encodeURIComponent(board.slug) + "/")
const validSwatch = value => typeof (value?.hex ?? value) === "string" && /^#[0-9a-f]{6}$/i.test(value.hex ?? value)
const paletteFor = item => [...(Array.isArray(item.palette) ? item.palette : []), ...Object.values(item.styleguide?.colors || {})]
  .filter(validSwatch)
const boardColors = board => board.items.flatMap(paletteFor)
const validItemId = id => typeof id === "string" && /^[a-zA-Z0-9_-]{1,128}$/.test(id)
let handle, manifest, registry, registryReady, showWall, boards = [], nodeBoards = [], hues = [], activeColor = ""
const colorGroups = new Map()
const filters = {section:"", kind:"", tag:""}
const itemKind = item => item.styleguide ? "styleguide" : item.kind || "save"
const itemTags = item => Array.isArray(item.tags) ? item.tags.filter(tag => typeof tag === "string" && tag.trim()) : []
const itemKeywords = item => [item.section, item.note, item.caption, item.author, item.rights?.provider, item.rights?.license, ...itemTags(item)].join(" ")
function shareURL(board, item) {
  const url = board ? new URL(boardLink(board), nodeHome) : new URL(nodeHome)
  if (validItemId(item?.id)) url.searchParams.set("item", item.id)
  return url
}
function flowURL(board, flow) {
  const url = shareURL(board)
  url.searchParams.set("flow", flow.slug)
  return url
}
function nodeAddress(value) {
  const address = http(value)
  if (!address) return ""
  const url = new URL(address)
  return url.search || url.hash ? "" : url.href.replace(/\/$/, "")
}
async function findRegistry(name) {
  if (!/^[a-z0-9_][a-z0-9_-]{1,22}[a-z0-9_]$/.test(name)) return
  const address = nodeAddress(nodeHome.href)
  if (!address || nodeAddress(manifest.node_url) !== address) return
  const loopback = ["127.0.0.1", "localhost", "[::1]"].includes(nodeHome.hostname)
  const origin = name === hostedHandle ? nodeHome.origin :
    nodeHome.pathname === "/" && !loopback && nodeHome.protocol === "https:" ? "https://pour.sh" : ""
  if (!origin) return
  try {
    const profile = await request(origin + "/api/handles/" + name, {
      credentials:"omit", redirect:"error", referrerPolicy:"no-referrer", cache:"no-store", signal:AbortSignal.timeout(3500)
    })
    if (profile.verified !== true || profile.handle !== name || nodeAddress(profile.node_url) !== address) return
    const listed = profile.boards ?? []
    if (!Array.isArray(listed)) return
    const boards = new Set(listed.map(window.PourSocial.listing)
      .filter(board => board?.handle === name && nodeAddress(board.node_url) === address)
      .map(board => board.slug))
    return {origin, boards}
  } catch {}
}
function collectionLink(label, key, intent, board, item) {
  if (!registry || board && (!nodeBoards.includes(board.slug) || !registry.boards.has(board.slug)) ||
      item && (!validItemId(item.id) || !/^[a-f0-9]{64}$/.test(item.hash))) return
  const url = new URL("/discover", registry.origin)
  url.searchParams.set("action", intent)
  url.searchParams.set("handle", handle.slice(1))
  if (board) url.searchParams.set("board", board.slug)
  if (item) url.searchParams.set("item", item.id)
  const control = link(url, label, intent === "save" || intent === "save-flow" || !slug ? "primary" : "node-action")
  control.dataset.key = key
  control.referrerPolicy = "no-referrer"
  return control
}
async function addFlowSave(actions, board, flow, before) {
  if (!await registryReady) return
  const revision = await window.PourSocial.flowRevision(board, flow).catch(() => "")
  if (!/^[0-9a-f]{64}$/.test(revision)) return
  const save = collectionLink("Save flow", "save-flow-" + flow.slug, "save-flow", board)
  if (!save) return
  const url = new URL(save.href)
  url.searchParams.set("flow", flow.slug)
  url.searchParams.set("revision", revision)
  url.searchParams.set("site", nodeAddress(nodeHome.href))
  save.href = url
  actions.insertBefore(save, before)
}
function guideFonts(guide) {
  return Object.values(guide.fonts || {}).filter(font => typeof font === "string" &&
    /^[\p{L}\p{N} '",._-]{1,128}$/u.test(font) && CSS.supports("font-family", font))
}
function face(sample, font) {
  if (font) sample.style.fontFamily = font + (/mono/i.test(font) ? ", var(--mono)" : ", var(--sans)")
}
function guideCard(item, open) {
  const tile = el("span", "specimen")
  const sample = el("span", "sample", "Aa")
  const fonts = guideFonts(item.styleguide || {})
  face(sample, fonts[0])
  const band = el("span", "band")
  for (const hex of colors(paletteFor(item)).slice(0, 8)) {
    const swatch = open ? action("", () => copy(hex), "", "copy-" + item.id + "-" + hex.slice(1)) : el("span")
    if (open) {
      swatch.title = "Copy " + hex
      swatch.setAttribute("aria-label", swatch.title)
    }
    swatch.style.backgroundColor = hex
    band.append(swatch)
  }
  if (open) {
    open.className = "open-guide"
    tile.append(open)
  }
  tile.append(el("span", "meta", item.title || "Style guide"), sample, el("span", "families", fonts.join(" · ")), band)
  return tile
}
function scaleEntries(group) {
  if (Array.isArray(group)) return group.map(value => {
    const parts = typeof value === "string" && value.match(/^([^:]+):\s*(.+)$/)
    return parts ? parts.slice(1) : ["", value]
  })
  return Object.entries(group || {})
}
function dimension(value) {
  if (typeof value !== "number" && typeof value !== "string") return
  const match = String(value).match(/^(\d*\.?\d+)(px|rem|em|%)?$/)
  if (!match) return
  const number = Number(match[1])
  const unit = match[2] || "px"
  const px = number * (unit === "%" ? .14 : unit === "px" ? 1 : 14)
  if (Number.isFinite(px)) return {label:number + unit, px}
}
function specimenSheet(guide, palette) {
  const sheet = el("section", "specimen-sheet")
  const fonts = guideFonts(guide)
  const section = (title, content) => {
    if (!content.childElementCount) return
    const block = el("div")
    block.append(el("h2", "", title), content)
    sheet.append(block)
  }
  section("Colors", palette)
  const type = el("div", "type-scale")
  const samples = scaleEntries(guide.type_scale)
  if (!samples.length) for (const font of fonts) samples.push(["", {family:font, size:24}])
  for (const [name, raw] of samples) {
    const [measure, weight, family] = (typeof raw === "object" ? "" : String(raw)).split(/\s*,\s*/)
    const [size, height] = measure.split("/")
    const length = dimension(raw?.size ?? size)
    if (!length?.px) continue
    const leading = dimension(raw?.line_height ?? height)
    const key = typeof raw?.family === "string" ? raw.family : family
    const named = fonts.find(font => font === key || font === guide.fonts?.[key])
    const fallback = key === "mono" ? fonts.find(font => /mono/i.test(font)) : fonts[0]
    const font = key ? named || fallback || fonts[0] : fonts[type.childElementCount % (fonts.length || 1)]
    const row = el("div")
    const sample = el("span", "", font || "Aa")
    face(sample, font)
    sample.style.fontSize = Math.min(length.px, 96) + "px"
    const bold = raw?.weight ?? weight
    if (/^[1-9]00$/.test(bold)) sample.style.fontWeight = bold
    row.append(el("span", "meta", name), sample, el("code", "", length.label + (leading ? " / " + leading.label : "")))
    type.append(row)
  }
  section("Type scale", type)
  const radii = el("div", "radius-scale")
  for (const [name, raw] of scaleEntries(guide.radii)) {
    if (typeof raw !== "number" && typeof raw !== "string") continue
    const lengths = String(raw).split(/\s+/).map(dimension)
    if (lengths.length > 4 || lengths.some(value => !value)) continue
    const chip = el("div")
    const shape = el("span")
    const value = lengths.map(length => length.label).join(" ")
    shape.style.borderRadius = value
    chip.append(shape, el("code", "", value), el("span", "meta", name))
    radii.append(chip)
  }
  section("Corner radius", radii)
  const spacing = el("div", "spacing-scale")
  const gaps = scaleEntries(guide.spacing).flatMap(([name, raw]) => {
    const parts = typeof raw === "string" ? raw.split(/\s+/) : [raw]
    return [...new Set(parts)].map(value => ({name, gap:dimension(value)})).filter(entry => entry.gap)
  })
  const largest = gaps.reduce((max, entry) => Math.max(max, entry.gap.px), 1)
  for (const {name, gap} of gaps) {
    const row = el("div")
    const bar = el("span")
    bar.style.width = gap.px / largest * 100 + "%"
    row.append(el("span", "meta", name), bar, el("code", "", gap.label))
    spacing.append(row)
  }
  section("Spacing", spacing)
  if (!sheet.childElementCount) sheet.append(el("p", "muted", "No samples in this guide."))
  return sheet
}
function mediaStatus(key) {
  const status = el("p", "meta")
  status.dataset.key = key
  status.setAttribute("role", "status")
  status.hidden = true
  return status
}
function media(item, large = false) {
  if (item.kind === "note") {
    const note = el("span", "note")
    if (item.section?.trim()) note.append(el("span", "meta", item.section))
    note.append(el("span", "note-text", item.note || item.title))
    if (item.author) note.append(el("span", "author", item.author))
    return note
  }
  const hash = encodeURIComponent(item.hash)
  if (item.kind === "styleguide" || item.styleguide) return guideCard(item)
  const thumb = nodePath("thumbs/" + hash)
  const preview = previews.get(hash)
  if (large && item.mime?.startsWith("video/")) {
    const movie = el("video")
    movie.controls = true
    movie.preload = "none"
    movie.poster = preview || thumb
    movie.src = nodePath("blobs/" + hash)
    return movie
  }
  const image = pic(preview || thumb, item.title, preview ? thumb : undefined)
  if (preview) image.addEventListener("error", () => previews.delete(hash), {once:true})
  if (item.width && item.height) image.style.aspectRatio = item.width + " / " + item.height
  if (!large) return image
  image.loading = "eager"
  image.fetchPriority = "high"
  return image
}
function fullMedia(item, status) {
  const image = media(item, true)
  if (!(image instanceof HTMLImageElement)) return image
  const full = pic(nodePath("blobs/" + encodeURIComponent(item.hash)), item.title)
  full.loading = "eager"
  full.style.aspectRatio = image.style.aspectRatio
  let visible = image
  let failed = false
  function announce(text) {
    status.textContent = text
    status.hidden = !text
  }
  function previewStatus() {
    announce(failed ? "Full-size image unavailable. Showing preview." : "Showing preview while the full-size image loads.")
  }
  announce("Loading full-size image…")
  image.onload = () => {
    if (image.isConnected) previewStatus()
  }
  image.onerror = () => {
    if (!image.isConnected) return
    visible = el("span", "unavailable", failed ? "Preview unavailable" : "Loading image…")
    image.replaceWith(visible)
    if (failed) announce("Full-size image unavailable.")
  }
  full.decode().then(() => {
    if (!visible.isConnected) return
    visible.replaceWith(full)
    announce("")
  }, () => {
    if (!visible.isConnected) return
    failed = true
    if (visible === image && image.complete && image.naturalWidth) previewStatus()
    else if (visible === image) announce("Full-size image unavailable. Loading preview…")
    else {
      visible.textContent = "Preview unavailable"
      announce("Full-size image unavailable.")
    }
  })
  return image
}
function closestSave(board, current) {
  const palette = item => colors(paletteFor(item)).slice(0, 5).map(lab)
  const source = palette(current)
  const distance = (from, to) => from.reduce((sum, [l, a, b]) =>
    sum + Math.min(...to.map(([x, y, z]) => Math.hypot(l-x, a-y, b-z))), 0) / from.length
  const start = board.items.indexOf(current)
  let best, score = Infinity
  for (let i = 1; i < board.items.length; i++) {
    const other = board.items[(start+i) % board.items.length]
    if (other.kind !== "save" || other.styleguide) continue
    best ||= other
    if (!source.length) break
    const target = palette(other)
    if (!target.length) continue
    const delta = distance(source, target) + distance(target, source)
    if (delta < score) {
      best = other
      score = delta
    }
  }
  return best
}
function compare(board, current, step) {
  inspected = null
  const match = closestSave(board, current)
  const back = action("Back", () => {
    inspect(board, current, step)
    $("detail").querySelector('[data-key="compare"]').focus()
  }, "", "back-to-save")
  const bar = el("div", "compare-bar")
  bar.append(back, el("h2", "", board.title))
  const pair = [current, match].map(item => {
    const figure = el("figure")
    figure.dataset.key = "compare-" + item.id
    const title = el("h2", "", item.title || item.id)
    const size = item.width && item.height ? "Original: " + item.width + " × " + item.height : ""
    const status = mediaStatus("compare-media-status-" + item.id)
    const meta = el("div")
    meta.append(el("p", "meta", size), status)
    const palette = paletteBar(colors(paletteFor(item)).slice(0, 5))
    for (const swatch of palette.children) swatch.textContent = swatch.title.slice(-6).toLowerCase()
    figure.append(fullMedia(item, status), title, meta, palette)
    return figure
  })
  $("detail").classList.add("compare")
  $("detail").replaceChildren(bar, ...pair)
  $("inspector").scrollTop = 0
  back.focus()
}
const trimmed = value => typeof value === "string" ? value.trim() : ""
function cameraName(exif) {
  const make = trimmed(exif?.make)
  const model = trimmed(exif?.model)
  const brand = text => text.toLowerCase().split(/\s+/, 1)[0]
  return brand(make) === brand(model) ? model : [make, model].filter(Boolean).join(" ")
}
function cameraLine(exif) {
  const focal = Number(exif.focal_mm), aperture = Number(exif.aperture), iso = Number(exif.iso)
  return [cameraName(exif), trimmed(exif.lens), Number.isFinite(focal) && focal > 0 && focal + "mm",
    Number.isFinite(aperture) && aperture > 0 && "f/" + (Number.isInteger(aperture) ? aperture.toFixed(1) : aperture),
    Number.isInteger(iso) && iso > 0 && "ISO " + iso, trimmed(exif.taken_at)].filter(Boolean).join(" · ")
}
function copyButton(label, value, cls, key, title) {
  let timer
  const button = action(label, async () => {
    const text = typeof value === "function" ? value() : value
    try {
      await navigator.clipboard.writeText(text)
      button.textContent = "Copied"
      clearTimeout(timer)
      timer = setTimeout(() => button.textContent = label, 1000)
    } catch {
      window.prompt("Copy this text", text)
    }
  }, cls, key)
  if (title) {
    button.title = title
    button.setAttribute("aria-label", title)
  }
  return button
}
const weightedSwatch = s => s.weight == null || Number.isFinite(s.weight) && s.weight > 0
const labDistanceSquared = (u, v) => (u[0]-v[0])**2 + (u[1]-v[1])**2 + (u[2]-v[2])**2
function unifiedPalette(items, count = 8) {
  const photos = items.some(item => itemKind(item) === "save" && Array.isArray(item.palette) && item.palette.some(validSwatch))
  const samples = new Map()
  for (const item of items) {
    if (photos && itemKind(item) === "note") continue
    const values = Array.isArray(item.palette) && item.palette.length ? item.palette : Object.values(item.styleguide?.colors || {})
    const swatches = values.filter(validSwatch).filter(weightedSwatch)
    const total = swatches.reduce((sum, s) => sum + (s.weight ?? 1), 0)
    for (const swatch of swatches) {
      const hex = (swatch.hex ?? swatch).toUpperCase()
      if (!samples.has(hex)) samples.set(hex, {hex, lab:lab(hex), rgb:hex.slice(1).match(/../g).map(v => parseInt(v, 16)), mass:0})
      samples.get(hex).mass += Math.max(1, Math.round((swatch.weight ?? 1) / total * 1e6))
    }
  }
  const points = [...samples.values()]
  if (!points.length) return []
  const centers = [points[0]]
  while (centers.length < Math.min(points.length, count)) {
    let farthest, best = -1
    for (const p of points) {
      const d = labDistanceSquared(p.lab, centers.at(-1).lab)
      p.nearest = Math.min(p.nearest ?? Infinity, d)
      if (p.nearest > best) {
        best = p.nearest
        farthest = p
      }
    }
    centers.push(farthest)
  }
  for (let pass = 0; pass < 8; pass++) {
    const sums = centers.map(() => ({rgb:[0,0,0], mass:0}))
    for (const point of points) {
      let index = 0, best = Infinity
      for (let i = 0; i < centers.length; i++) {
        const d = labDistanceSquared(point.lab, centers[i].lab)
        if (d < best) {
          best = d
          index = i
        }
      }
      point.group = index
      const sum = sums[index]
      sum.mass += point.mass
      for (let i = 0; i < 3; i++) sum.rgb[i] += point.rgb[i] * point.mass
    }
    for (const [index, sum] of sums.entries()) {
      if (!sum.mass) continue
      const hex = "#" + sum.rgb.map(v => Math.round(v / sum.mass).toString(16).padStart(2, "0")).join("").toUpperCase()
      centers[index] = {hex, lab:lab(hex), mass:sum.mass}
    }
  }
  for (const p of points) {
    const center = centers[p.group]
    center.members ??= new Set()
    center.members.add(p.hex)
  }
  return centers.filter(c => c.members?.size).sort((a,b) => a.lab[0] - b.lab[0] || a.hex.localeCompare(b.hex))
}
function linearRgb(hex) {
  return hex.slice(1).match(/../g).map(v => {
    const channel = parseInt(v, 16) / 255
    return channel <= .04045 ? channel / 12.92 : ((channel + .055) / 1.055) ** 2.4
  })
}
function luminance(hex) {
  const [r,g,b] = linearRgb(hex)
  return .2126*r + .7152*g + .0722*b
}
function srgbHex(channels) {
  return "#" + channels.map(channel => {
    const v = Math.max(0, Math.min(1, channel))
    const value = v <= .0031308 ? 12.92*v : 1.055*v ** (1/2.4) - .055
    return Math.round(value*255).toString(16).padStart(2, "0")
  }).join("")
}
const auditPaper = "#F5F4F1", auditObsidian = "#181817"
function contrastRatio(light, base) {
  return (Math.max(light, base) + .05) / (Math.min(light, base) + .05)
}
function contrastGrade(ratio) {
  return ratio >= 7 ? "AAA" : ratio >= 4.5 ? "AA" : ratio >= 3 ? "AA Large" : "Fail"
}
function contrastRow(name, reference, light) {
  const ratio = contrastRatio(light, luminance(reference))
  const level = contrastGrade(ratio)
  const row = el("div", "contrast")
  const label = el("span", "meta", name)
  label.title = reference
  label.style.setProperty("--color", reference)
  row.append(label, el("span", "", ratio.toFixed(2) + ":1"), el("span", "meta", level === "Fail" ? "Low" : level))
  return row
}
function sampleColor(hex, key) {
  const code = hex.slice(1).toLowerCase()
  const chip = copyButton(code, "#" + code, "sample-color", key, "Copy #" + code)
  chip.style.setProperty("--color", hex)
  return chip
}
function oklch([l, a, b]) {
  const c = Math.hypot(a, b)
  const h = c < .000001 ? 0 : (Math.atan2(b, a) * 180 / Math.PI + 360) % 360
  return {l, c, h}
}
function coordinates({l, c, h}) {
  const coords = el("dl")
  for (const [key, value] of [["L", (l * 100).toFixed(1) + "%"], ["C", c.toFixed(3)], ["H", Math.round(h) % 360 + "°"]]) {
    coords.append(el("dt", "muted", key), el("dd", "", value))
  }
  return coords
}
function swatchMood({l, c, h}) {
  return c >= .12 ? "Vivid" : l < .45 ? "Dark" : l >= .75 ? "Light" :
    c < .08 ? "Muted" : h < 110 || h >= 330 ? "Warm" : "Cool"
}
function colorColumn(sample, dialog) {
  const {hex} = sample
  const code = hex.slice(1).toLowerCase()
  const color = oklch(sample.lab)
  const column = el("figure")
  const light = luminance(hex)
  const filter = action("Filter board", () => {
    dialog.close()
    filterColor(hex)
  }, "", "filter-palette-" + code)
  filter.setAttribute("aria-label", "Filter board by #" + code)
  column.append(sampleColor(hex, "copy-palette-" + code), el("figcaption", "", swatchMood(color)), coordinates(color),
    contrastRow("Paper", auditPaper, light), contrastRow("Obsidian", auditObsidian, light), filter)
  return column
}
function gamutHex(l, c, h) {
  const x = Math.cos(h * Math.PI / 180), y = Math.sin(h * Math.PI / 180)
  function rgb(chroma) {
    const a = chroma*x, b = chroma*y
    const s = (l + .3963377774*a + .2158037573*b) ** 3
    const m = (l - .1055613458*a - .0638541728*b) ** 3
    const t = (l - .0894841775*a - 1.291485548*b) ** 3
    return [4.0767416621*s - 3.3077115913*m + .2309699292*t,
      -1.2684380046*s + 2.6097574011*m - .3413193965*t,
      -.0041960863*s - .7034186147*m + 1.707614701*t]
  }
  const inGamut = channels => channels.every(v => v >= -1e-7 && v <= 1.0000001)
  if (!inGamut(rgb(c))) {
    let low = 0, high = c
    for (let i = 0; i < 20; i++) {
      const mid = (low + high) / 2
      if (inGamut(rgb(mid))) low = mid
      else high = mid
    }
    c = low
  }
  return srgbHex(rgb(c))
}
const schemes = {
  complementary:[0,180], analogous:[-30,0,30], triadic:[0,120,240], split:[0,150,210], ramp:[]
}
function harmony(seed, scheme) {
  const {l, c, h} = oklch(seed.lab)
  if (scheme === "ramp") return Array.from({length:9}, (_, i) => gamutHex(.95 - .77*i/8, c, h))
  return schemes[scheme].map(offset => offset ? gamutHex(l, c, h + offset) : seed.hex.toLowerCase())
}
function nearestSaves(saves, target) {
  const matches = []
  for (const {item, palette} of saves) {
    let distance = Infinity
    for (const color of palette) distance = Math.min(distance, labDistanceSquared(target, color))
    if (matches.length === 3 && distance > matches[2].distance) continue
    if (matches.some(match => match.item.id === item.id)) continue
    matches.push({item, distance})
    matches.sort((a, b) => a.distance - b.distance || a.item.id.localeCompare(b.item.id))
    if (matches.length > 3) matches.pop()
  }
  return matches
}
function harmonyPanel(board, samples, dialog) {
  const panel = el("div", "harmonies")
  const saves = board.items.filter(item => itemKind(item) === "save" && item.hash).map(item => ({
    item, palette:colors(paletteFor(item).filter(weightedSwatch)).map(lab)
  })).filter(save => save.palette.length)
  const controls = el("div", "row harmony-controls")
  const seeds = el("div", "palette")
  seeds.setAttribute("role", "group")
  seeds.setAttribute("aria-label", "Seed color")
  let seed = samples.find(s => s.hex === activeColor) ||
    samples.reduce((a, b) => oklch(a.lab).c >= oklch(b.lab).c ? a : b)
  for (const sample of samples) {
    const hex = sample.hex.toLowerCase()
    const button = action("", () => {
      seed = sample
      render()
    }, "swatch", "harmony-seed-" + hex.slice(1))
    button.title = "Use " + hex + " as seed"
    button.setAttribute("aria-label", button.title)
    button.value = sample.hex
    button.style.setProperty("--color", sample.hex)
    seeds.append(button)
  }
  const scheme = el("select")
  scheme.dataset.key = "harmony-scheme"
  scheme.setAttribute("aria-label", "OkLCh harmony scheme")
  for (const name of Object.keys(schemes)) {
    scheme.add(new Option(name === "ramp" ? "Tonal ramp" : name[0].toUpperCase() + name.slice(1), name))
  }
  scheme.onchange = render
  const colorsRow = el("div", "actions")
  colorsRow.append(el("span", "muted", "Seed"), seeds)
  const choice = el("label", "actions", "OkLCh")
  choice.append(scheme)
  controls.append(colorsRow, choice)
  const sheet = el("div", "color-sheet")
  const line = el("div", "palette-actions palette-command")
  panel.append(controls, sheet, line)
  function render() {
    for (const button of seeds.children) button.setAttribute("aria-pressed", button.value === seed.hex)
    const palette = harmony(seed, scheme.value)
    sheet.style.setProperty("--samples", palette.length)
    sheet.replaceChildren()
    for (const [index, hex] of palette.entries()) {
      const target = lab(hex)
      const column = el("figure")
      const matches = el("div", "harmony-matches")
      for (const {item} of nearestSaves(saves, target)) {
        const open = action("", () => {
          dialog.close()
          inspect(board, item)
        }, "tile", "harmony-match-" + index + "-" + item.id)
        open.setAttribute("aria-label", "Open " + (item.title || item.id))
        open.append(media(item))
        matches.append(open)
      }
      column.append(sampleColor(hex, "copy-harmony-" + index), coordinates(oklch(target)), matches)
      sheet.append(column)
    }
    const command = "pour harmony '" + seed.hex.toLowerCase() + "' --scheme " + scheme.value
    line.replaceChildren(el("code", "", command), copyButton("Copy pour harmony", command, "", "copy-harmony-command"))
  }
  render()
  return panel
}
function colorBand(samples) {
  const band = el("div", "band")
  band.setAttribute("aria-label", "OkLab board palette")
  for (const sample of samples.filter(validSwatch)) {
    const swatch = el("span")
    swatch.title = sample.hex ?? sample
    swatch.style.backgroundColor = swatch.title
    band.append(swatch)
  }
  return band
}
function hasPublicSheets(board) {
  return manifest.sheets === true && nodeBoards.includes(board.slug) && (!board.visibility || board.visibility === "public")
}
function tasteLink(board, key) {
  return sheetLink(boardLink(board) + "taste.png", "Open Taste Card PNG", key)
}
function tastePanel(board, samples) {
  const moods = new Map(["Warm", "Cool", "Dark", "Light", "Vivid", "Muted"].map(name => [name, 0]))
  const tags = new Map(), cameras = new Map(), sources = new Map()
  const orientation = {Portrait:0, Landscape:0, Square:0}
  let saves = 0, notes = 0, guides = 0, classified = 0
  function tally(counts, name) {
    if (name) counts.set(name, (counts.get(name) || 0) + 1)
  }
  for (const item of board.items) {
    for (const tag of new Set(itemTags(item).map(trimmed))) tally(tags, tag)
    const source = item.source_url && http(item.source_url)
    if (source) tally(sources, new URL(source).hostname.replace(/\.$/, ""))
    const kind = itemKind(item)
    if (kind === "note") notes++
    if (kind === "styleguide") guides++
    if (kind !== "save") continue
    saves++
    tally(cameras, cameraName(item.exif))
    const {width, height} = item
    if (width > 0 && height > 0) {
      orientation[width > height ? "Landscape" : width < height ? "Portrait" : "Square"]++
    }
    const first = item.palette?.[0]
    if (!validSwatch(first)) continue
    const values = [first.l, first.a, first.b]
    tally(moods, swatchMood(oklch(values.every(Number.isFinite) ? values : lab(first.hex ?? first))))
    classified++
  }
  const panel = el("div", "taste")
  if (samples.length) panel.append(colorBand(samples))
  const layout = el("div", "taste-layout")
  const chart = el("div", "taste-moods")
  chart.append(el("h3", "", "Mood"))
  for (const [name, count] of moods) {
    const percent = classified ? count / classified * 100 : 0
    const row = el("div", "taste-mood")
    row.title = count + " of " + classified + " saves with a palette"
    const track = el("div", "taste-track")
    const fill = el("span")
    fill.style.width = percent + "%"
    track.append(fill)
    row.append(el("span", "", name), track, el("span", "", Number(percent.toFixed(2)) + "%"))
    chart.append(row)
  }
  const details = el("dl")
  function detail(label, values) {
    if (!values.length) return
    details.append(el("dt", "muted", label), el("dd", "", values.join(" · ")))
  }
  function top(counts, limit) {
    return [...counts].sort(([a, x], [b, y]) => y - x || (a < b ? -1 : 1)).slice(0, limit)
      .map(([name, n]) => name + "\u00a0(" + n + ")")
  }
  const total = (n, name) => n + " " + name + (n === 1 ? "" : "s")
  detail("Board", [total(saves, "save"), total(notes, "note"), total(board.flows?.length || 0, "flow"), total(guides, "style guide")])
  detail("Orientation", Object.entries(orientation).map(([name, count]) => name + " " + count))
  detail("Top tags", top(tags, 8))
  detail("Cameras", top(cameras, 5))
  detail("Sources", top(sources, 5))
  layout.append(chart, details)
  panel.append(layout)
  if (validSlug(slug)) {
    const command = "pour stats --board " + slug + " --out taste-card.png"
    const line = el("div", "palette-actions palette-command")
    line.append(el("code", "", command), copyButton("Copy pour stats", command, "", "copy-stats-command"))
    if (hasPublicSheets(board)) line.prepend(tasteLink(board, "palette-taste-png"))
    panel.append(line)
  }
  return panel
}
function* closePairs(swatches) {
  for (const [i, first] of swatches.entries()) {
    for (let j = i + 1; j < swatches.length; j++) {
      const next = swatches[j]
      if (next.lab[0] - first.lab[0] >= .04) break
      if (Math.sqrt(labDistanceSquared(first.lab, next.lab)) < .04) yield [first.hex, next.hex]
    }
  }
}
function paletteAudit(items) {
  const photos = items.some(item => item.kind === "save" && item.palette?.length)
  const seen = new Map(), repeated = new Set()
  for (const item of items) {
    if (photos && item.kind === "note" || !Array.isArray(item.palette)) continue
    for (const sample of item.palette) {
      if (!validSwatch(sample) || !weightedSwatch(sample)) continue
      const hex = (sample.hex ?? sample).toLowerCase()
      if (seen.get(hex) === item) repeated.add(hex)
      seen.set(hex, item)
    }
  }
  const swatches = [...seen.keys()].map(hex => ({hex, lab:lab(hex)}))
    .sort((a, b) => a.lab[0] - b.lab[0] || a.hex.localeCompare(b.hex))
  const paper = luminance(auditPaper), obsidian = luminance(auditObsidian)
  const low = swatches.filter(({hex}) => {
    const light = luminance(hex)
    return Math.max(contrastRatio(light, paper), contrastRatio(light, obsidian)) < 4.5
  })
  const section = el("section", "palette-audit")
  const heading = el("h3", "", "Accessibility check")
  heading.id = "audit-title"
  section.setAttribute("aria-labelledby", heading.id)
  const summary = el("div")
  const count = swatches.length
  const result = count === 1 ? (low.length ? "No swatches pass" : "1 swatch passes") :
    (count - low.length) + " of " + count + " swatches pass"
  summary.append(heading, el("p", "", count ? result + " AA on Paper or Obsidian." : "No swatches to check."))
  const findings = el("div", "audit-findings")
  function report(label, hexes, key) {
    const row = el("p")
    for (const hex of hexes) row.append(" ", el("code", "", hex))
    if (hexes.length > 4) {
      const details = el("details")
      const toggle = el("summary", "", hexes.length + " " + label.toLowerCase())
      toggle.dataset.key = key
      details.append(toggle, row)
      findings.append(details)
    } else {
      row.prepend(el("span", "muted", label))
      findings.append(row)
    }
  }
  if (low.length) report("Below 4.5:1 on both", low.map(s => s.hex), "audit-low-contrast")
  if (repeated.size) report("Repeated in the same item", [...repeated], "audit-repeated")
  const pairs = closePairs(swatches)
  let pair = pairs.next().value
  const more = action("Show more pairs", () => showPairs(20), "", "audit-more-pairs")
  function showPairs(limit) {
    for (let i = 0; i < limit && pair; i++) {
      const row = el("p")
      row.append(el("code", "", pair[0]), " and ", el("code", "", pair[1]), " are very close.")
      more.before(row)
      pair = pairs.next().value
    }
    more.hidden = !pair
  }
  if (pair) {
    findings.append(more)
    showPairs(1)
  } else if (!repeated.size && count) findings.append(el("p", "muted", "No near-duplicate swatches"))
  section.append(summary, findings)
  if (validSlug(slug)) {
    const copy = copyButton("Copy audit command", "pour audit " + slug, "", "copy-audit-command")
    copy.setAttribute("aria-live", "polite")
    section.append(copy)
  }
  return section
}
const machado = {
  Protanopia: [
     .152286,  1.052583, -.204868,
     .114503,   .786281,  .099216,
    -.003882,  -.048116, 1.051998
  ],
  Deuteranopia: [
     .367322,  .860646, -.227968,
     .280085,  .672501,  .047413,
    -.011820,  .042940,  .968881
  ],
  Tritanopia: [
    1.255528, -.076749, -.178779,
    -.078411,  .930809,  .147602,
     .004733,  .691367,  .303900
  ]
}
function simulateColorVision(samples) {
  const normal = samples.map(s => s.hex.toLowerCase())
  const rows = [{name:"Normal", colors:normal, marked:new Set()}]
  const rgb = samples.map(s => linearRgb(s.hex))
  const collisions = []
  for (const [name, matrix] of Object.entries(machado)) {
    const colors = rgb.map(([r,g,b]) => srgbHex([0,3,6].map(i => matrix[i]*r + matrix[i+1]*g + matrix[i+2]*b)))
    const simulated = colors.map(lab)
    const marked = new Set()
    for (let i = 0; i < samples.length; i++) {
      for (let j = i + 1; j < samples.length; j++) {
        if (Math.sqrt(labDistanceSquared(samples[i].lab, samples[j].lab)) < .08) continue
        if (Math.sqrt(labDistanceSquared(simulated[i], simulated[j])) < .05) {
          marked.add(i)
          marked.add(j)
          collisions.push({name, a:normal[i], b:normal[j]})
        }
      }
    }
    rows.push({name, colors, marked})
  }
  return {rows, collisions}
}
function paletteCommand(key, title, command) {
  const line = el("div", "palette-command")
  const button = copyButton("Copy", command, "", key, title)
  button.setAttribute("aria-live", "polite")
  line.append(el("code", "", command), button)
  return line
}
function colorVisionPanel(board) {
  const samples = unifiedPalette(board.items, 5)
  if (!samples.length) return el("p", "muted", "No visible colors in this board.")
  const {rows, collisions} = simulateColorVision(samples)
  const panel = el("div", "color-vision")
  const chart = el("div", "cvd-chart")
  chart.style.setProperty("--samples", samples.length)
  const paper = luminance(auditPaper), obsidian = luminance(auditObsidian)
  for (const {name, colors, marked} of rows) {
    const row = el("figure", "cvd-row")
    row.append(el("figcaption", "", name))
    for (const [index, hex] of colors.entries()) {
      const swatch = el("code", "", hex.slice(1))
      swatch.title = hex
      swatch.style.backgroundColor = hex
      const light = luminance(hex)
      swatch.style.color = contrastRatio(light, obsidian) >= contrastRatio(light, paper) ? auditObsidian : auditPaper
      if (marked.has(index)) {
        const marker = el("span", "cvd-marker")
        marker.setAttribute("role", "img")
        marker.setAttribute("aria-label", "Collision")
        swatch.append(marker)
      }
      row.append(swatch)
    }
    chart.append(row)
  }
  const count = collisions.length
  const report = el("div", "cvd-report")
  report.append(el("h3", "", count + " CVD collision" + (count === 1 ? "" : "s") + (count ? " detected" : "")))
  for (const {name, a, b} of collisions) {
    const pair = el("p")
    pair.append(el("code", "", a), " and ", el("code", "", b), " look alike with " + name.toLowerCase() + ".")
    report.append(pair)
  }
  panel.append(chart, report)
  if (validSlug(slug)) {
    const actions = el("div", "palette-actions")
    actions.append(paletteCommand("copy-cvd-command", "Copy color vision card command", "pour palette " + slug + " --cvd --out cvd.png"),
      paletteCommand("copy-palette-diff-command", "Copy palette comparison command", "pour palette-diff " + slug + " <other> --out diff.png"))
    panel.append(actions)
  }
  return panel
}
function boxSample(pixels, width, height, vertical) {
  const size = vertical ? height : width
  const lines = vertical ? width : height
  const step = vertical ? width * 4 : 4
  const output = new Uint8ClampedArray(64 * lines * 4)
  const radius = Math.max(1, size / 64) / 2
  for (let i = 0; i < 64; i++) {
    const center = (i + .5) * size / 64
    const start = Math.max(0, Math.round(center - radius))
    const end = Math.min(size, Math.round(center + radius))
    const weight = Math.round(2**22 / (end - start)) / 2**22
    for (let line = 0; line < lines; line++) {
      const source = (vertical ? line : line * width) * 4
      const dest = (vertical ? i * width + line : line * 64 + i) * 4
      for (let c = 0; c < 4; c++) {
        let sum = 0
        for (let j = start; j < end; j++) sum += pixels[source + j * step + c]
        output[dest + c] = Math.round(sum * weight)
      }
    }
  }
  return output
}
async function thumbnailPalette(hash) {
  const image = new Image()
  image.src = nodePath("thumbs/" + hash)
  await image.decode()
  const width = image.naturalWidth, height = image.naturalHeight
  if (width > 400 || height > 16384) throw new Error("Unexpected thumbnail size")
  const canvas = el("canvas")
  canvas.width = width
  canvas.height = height
  const context = canvas.getContext("2d")
  context.drawImage(image, 0, 0)
  const pixels = context.getImageData(0, 0, width, height).data
  for (let i = 0; i < pixels.length; i += 4) {
    const alpha = pixels[i + 3] / 255
    if (alpha < 1) for (let c = i; c < i + 3; c++) pixels[c] *= alpha
  }
  const small = height - 64 > 2 * (width - 64)
    ? boxSample(boxSample(pixels, width, height, true), width, 64, false)
    : boxSample(boxSample(pixels, width, height, false), 64, height, true)
  const palette = []
  for (let i = 0; i < small.length; i += 4) {
    const alpha = small[i + 3]
    if (alpha < 32) continue
    let hex = "#"
    for (let c = i; c < i + 3; c++) hex += Math.floor(small[c] * 255 / alpha).toString(16).padStart(2, "0")
    palette.push(hex)
  }
  return unifiedPalette([{palette}], 6)
}
function contrastMatrix(samples) {
  const colors = new Set(samples.map(sample => sample.hex))
  colors.delete(auditPaper)
  colors.delete(auditObsidian)
  const swatches = [...colors, auditPaper, auditObsidian].map(hex => ({hex:hex.toLowerCase(), light:luminance(hex)}))
  const panel = el("div", "contrast-matrix")
  const scroll = el("div", "matrix-scroll")
  scroll.tabIndex = 0
  scroll.setAttribute("role", "region")
  scroll.setAttribute("aria-label", "Contrast matrix")
  const table = el("table")
  table.setAttribute("aria-label", "WCAG 2.1 contrast by background row and foreground column")
  const head = table.createTHead().insertRow()
  head.append(el("th", "meta", "Bg ↓  Fg →"))
  const body = table.createTBody()
  function header({hex}, scope) {
    const cell = el("th")
    cell.scope = scope
    cell.style.setProperty("--color", hex)
    cell.setAttribute("aria-label", (scope === "row" ? "Background " : "Foreground ") + hex)
    cell.append(el("code", "", hex.slice(1)))
    return cell
  }
  let aa = 0, aaa = 0
  for (const bg of swatches) {
    head.append(header(bg, "col"))
    const row = body.insertRow()
    row.append(header(bg, "row"))
    for (const fg of swatches) {
      const cell = row.insertCell()
      if (bg === fg) continue
      const ratio = contrastRatio(bg.light, fg.light)
      const grade = contrastGrade(ratio)
      if (grade === "AA" || grade === "AAA") aa++
      if (grade === "AAA") aaa++
      cell.style.backgroundColor = bg.hex
      cell.style.color = fg.hex
      cell.dataset.ratio = ratio
      cell.dataset.grade = grade
      const value = ratio.toFixed(2)
      const label = el("span", "", value)
      label.append(" ", el("span", "", grade === "Fail" ? "—" : grade === "AA Large" ? "AA+" : grade))
      cell.append(label)
      cell.title = fg.hex + " on " + bg.hex + " · " + value + ":1 · " + grade
      cell.setAttribute("aria-label", value + " to 1, " + grade)
    }
  }
  const summary = el("div", "row matrix-summary")
  summary.append(el("h3", "", aa + " AA pairs · " + aaa + " AAA pairs"),
    el("p", "meta", "WCAG 2.1 · AA+ Large text only · — Fail"))
  scroll.append(table)
  panel.append(summary, scroll)
  if (validSlug(slug)) {
    const actions = el("div", "palette-actions")
    actions.append(paletteCommand("copy-contrast-command", "Copy contrast command", "pour contrast " + slug + " --out contrast.png"))
    panel.append(actions)
  }
  return panel
}
function contrastPanel(board) {
  const samples = unifiedPalette(board.items, 6)
  const item = board.items[0]
  if (board.items.length !== 1 || item.kind !== "save" || samples.length === 6 || !/^[a-f0-9]{64}$/.test(item.hash)) {
    return contrastMatrix(samples)
  }
  const loading = el("p", "muted", "Sampling colors…")
  thumbnailPalette(item.hash).catch(() => samples).then(colors => loading.replaceWith(contrastMatrix(colors)))
  return loading
}
function paletteButton(board, samples) {
  const dialog = el("dialog")
  dialog.id = "board-palette"
  dialog.setAttribute("aria-labelledby", "palette-title")
  const trigger = action("Palette", () => {
    if (!dialog.childElementCount) build()
    dialog.showModal()
    dialog.scrollTop = 0
  }, "", "palette")
  trigger.setAttribute("aria-haspopup", "dialog")
  trigger.setAttribute("aria-controls", dialog.id)
  dialog.onkeydown = event => event.stopPropagation()
  dialog.oncancel = event => {
    event.preventDefault()
    dialog.close()
    trigger.focus({preventScroll:true})
  }
  function specimenPanel() {
    const specimen = el("div")
    specimen.append(paletteAudit(board.items))
    if (!samples.length) return specimen
    const sheet = el("div", "color-sheet")
    sheet.style.setProperty("--samples", samples.length)
    const color = el("code")
    const colorCommand = () => `pour color "${color.textContent}"`
    const copyColor = copyButton("Copy color command", colorCommand, "", "copy-color-command")
    copyColor.setAttribute("aria-live", "polite")
    const swatches = samples.map(sample => {
      const column = colorColumn(sample, dialog)
      sheet.append(column)
      return column.querySelector(".sample-color")
    })
    function select(index) {
      color.textContent = samples[index].hex.toLowerCase()
      copyColor.title = colorCommand()
      for (const [i, swatch] of swatches.entries()) {
        swatch.setAttribute("aria-pressed", i === index)
        swatch.tabIndex = i === index ? 0 : -1
      }
    }
    for (const [index, swatch] of swatches.entries()) {
      swatch.onfocus = () => select(index)
      swatch.addEventListener("click", () => select(index))
      swatch.setAttribute("aria-keyshortcuts", "ArrowLeft ArrowRight")
      swatch.onkeydown = event => {
        const step = {ArrowLeft:-1, ArrowRight:1}[event.key]
        if (!step || event.altKey || event.ctrlKey || event.metaKey) return
        event.preventDefault()
        swatches[(index + step + swatches.length) % swatches.length].focus()
      }
    }
    select(0)
    const actions = el("div", "row palette-actions")
    const css = cssTokens({color:samples.map(s => s.hex.toLowerCase())}, false)
    const commandLine = el("div", "palette-command")
    commandLine.append(color, copyColor)
    actions.append(commandLine, copyButton("Copy CSS variables", css, "", "copy-palette-css"))
    if (validSlug(slug)) {
      const command = "pour palette " + slug + " --out palette.png"
      actions.prepend(paletteCommand("copy-palette-command", "Copy pour palette command", command))
    }
    const legend = el("div", "row meta")
    const surfaces = el("span", "", "WCAG 2.1 AA ≥ 4.5:1 · Paper ")
    surfaces.append(el("code", "", auditPaper.toLowerCase()), " · Obsidian ", el("code", "", auditObsidian.toLowerCase()))
    legend.append(el("span", "", "OkLCh · Lightness / Chroma / Hue"), surfaces)
    specimen.append(legend, sheet, actions)
    return specimen
  }
  function build() {
    const header = el("div", "row palette-head")
    const title = el("h2", "", "Palette")
    title.id = "palette-title"
    const close = action("Close", () => dialog.close(), "", "close-palette")
    close.autofocus = true
    close.setAttribute("aria-keyshortcuts", "Escape")
    header.append(title, el("span", "muted", board.title || slug), close)
    const modes = el("div", "actions palette-modes")
    modes.setAttribute("role", "tablist")
    modes.setAttribute("aria-label", "Palette view")
    modes.onkeydown = event => {
      const tabs = [...modes.querySelectorAll("button:enabled")]
      const index = tabs.indexOf(event.target)
      const next = {ArrowLeft:(index + tabs.length - 1) % tabs.length, ArrowRight:(index + 1) % tabs.length,
        Home:0, End:tabs.length - 1}[event.key]
      if (next == null) return
      event.preventDefault()
      tabs[next].focus({preventScroll:true})
      tabs[next].click()
    }
    dialog.append(header, modes)
    const views = new Map()
    function mode(name, buildPanel) {
      const key = "palette-" + name.toLowerCase().replaceAll(" ", "-")
      const panel = el("div")
      panel.id = key + "-panel"
      panel.setAttribute("role", "tabpanel")
      panel.setAttribute("aria-labelledby", key)
      const button = action(name, () => {
        if (!panel.childElementCount) panel.append(buildPanel())
        for (const [tab, view] of views) {
          tab.setAttribute("aria-selected", tab === button)
          tab.tabIndex = tab === button ? 0 : -1
          view.hidden = tab !== button
        }
        dialog.scrollTop = 0
      }, "", key)
      button.id = key
      button.setAttribute("role", "tab")
      button.setAttribute("aria-controls", panel.id)
      views.set(button, panel)
      modes.append(button)
      dialog.append(panel)
      return button
    }
    const specimen = mode("Specimen", specimenPanel)
    mode("Harmonies", () => harmonyPanel(board, samples, dialog)).disabled = !samples.length
    mode("Taste", () => tastePanel(board, samples))
    mode("Color vision", () => colorVisionPanel(board))
    mode("Contrast", () => contrastPanel(board))
    specimen.click()
  }
  $("exporter").before(dialog)
  return trigger
}
function inspectorColors(item) {
  const palette = el("div", "palette")
  const hexes = colors(paletteFor(item))
  if (!hexes.length) return {palette}
  let selected
  const filter = action("Filter by color", () => {
    inspector.close()
    filterColor(selected, item)
  }, "filter-color", "filter-color")
  function select(hex) {
    selected = hex
    filter.style.setProperty("--color", hex)
    filter.title = "Filter by " + hex
    filter.setAttribute("aria-label", "Filter by color " + hex)
    for (const button of palette.children) button.setAttribute("aria-pressed", button.value === hex)
  }
  for (const hex of hexes) {
    const label = hex.slice(1).toLowerCase()
    const button = copyButton(label, hex, "swatch", "copy-" + label, "Copy " + hex)
    button.addEventListener("click", () => select(hex))
    button.style.setProperty("--color", hex)
    button.value = hex
    palette.append(button)
  }
  if (embedded) return {palette}
  select(hexes.includes(activeColor) ? activeColor : hexes[0])
  return {palette, filter}
}
const inspector = $("inspector")
let inspected, opener, sequence
const currentItemId = () => new URLSearchParams(location.search).get("item")
function inspect(board, item, step, trigger, fromAddress = false) {
  const opening = !inspector.open
  if (opening) {
    opener = trigger || document.activeElement
    sequence = fromAddress ? board.items : board.items.filter(included)
  }
  inspected = {board, item}
  const index = sequence.indexOf(item)
  const guide = item.styleguide || (item.kind === "styleguide" ? {} : null)
  let preview = guide ? null : media(item, true)
  const aside = el("aside")
  const note = item.kind === "note"
  const title = note && item.note?.startsWith(item.title) ? "Note" : item.title
  const heading = el("h2", "", step?.screen_name || title || item.id)
  heading.id = "save-title"
  const back = link(shareURL(board), board.title, "meta node-board-link")
  back.dataset.key = "save-board-link"
  aside.append(back, heading)
  if (step) aside.append(el("p", "", [step.caption, step.interaction].filter(Boolean).join(" · ")))
  const camera = item.exif && cameraLine(item.exif)
  if (camera) aside.append(el("p", "meta camera", camera))
  const caption = trimmed(item.caption)
  if ((caption || item.author || item.rights) && itemKind(item) === "save") aside.append(imageCredit({...item, caption}))
  const controls = el("div", "actions node-save-actions")
  const save = collectionLink("Save", "save-item", "save", board, item)
  if (save) controls.append(save)
  controls.append(shareButton(board, !save, {item, step}))
  if (item.kind === "save" && !guide) {
    const original = link(nodePath("blobs/" + encodeURIComponent(item.hash)), "Full size ↗", "node-action")
    original.dataset.key = "full-size"
    original.target = "_blank"
    original.rel = "noopener"
    controls.append(original)
    if (save && item.mime?.startsWith("image/")) {
      const similar = link(new URL("/discover?like=" + item.hash, registry.origin), "More like this", "node-action")
      similar.dataset.key = "more-like-this"
      similar.rel = "noreferrer"
      controls.append(similar)
      const report = collectionLink("Report", "report-image", "report", board, item)
      if (report) {
        const url = new URL(report.href)
        url.searchParams.set("hash",item.hash)
        report.href = url
        controls.append(report)
      }
    }
  }
  aside.append(controls)
  const tags = itemTags(item)
  if (tags.length) aside.append(el("p", "muted", tags.join(" · ")))
  const {palette, filter} = inspectorColors(item)
  if (guide) preview = specimenSheet(guide, palette)
  else if (palette.childElementCount) aside.append(palette)
  if (filter) aside.append(filter)
  const source = http(item.source_url)
  if (source) {
    const original = link(source, "Original source ↗")
    original.dataset.key = "original-source"
    original.referrerPolicy = "no-referrer"
    aside.append(original)
  }
  const origin = item.source
  const originBoard = attributionURL(origin)
  if (originBoard) {
    const creator = trimmed(origin.handle).replace(/^@/, "")
    const attribution = link(originBoard, creator ? "From @" + creator : "Original board")
    attribution.dataset.key = "source-board"
    attribution.referrerPolicy = "no-referrer"
    aside.append(attribution)
  }
  const original = originalAttribution(item, originBoard, source)
  if (original) {
    const attribution = link(original.url, original.label)
    attribution.dataset.key = "original-source-board"
    attribution.referrerPolicy = "no-referrer"
    aside.append(attribution)
  }
  if (item.kind === "save" && !item.styleguide && board.items.some(other => other !== item && other.kind === "save" && !other.styleguide)) {
    aside.append(action("Compare", () => compare(board, item, step), "", "compare"))
  }
  if (note) aside.append(action("Copy quote", () => copy(item.note || item.title, "Quote copied"), "", "copy-quote"))
  $("save-nav").hidden = sequence.length < 2 || index < 0
  $("save-position").textContent = index + 1 + " / " + sequence.length
  $("detail").classList.remove("compare")
  $("detail").replaceChildren(preview, aside)
  if (opening) inspector.showModal()
  else if (!inspector.contains(document.activeElement)) $("close").focus({preventScroll:true})
  inspector.scrollTop = 0
  if (slug && !embedded && !fromAddress && validItemId(item.id) && currentItemId() !== item.id) {
    if (opening) history.pushState({pourSave:true}, "", shareURL(board, item))
    else history.replaceState(history.state, "", shareURL(board, item))
  }
}
function advance(offset) {
  if (!inspected || $("save-nav").hidden) return
  const index = sequence.indexOf(inspected.item)
  inspect(inspected.board, sequence[(index + offset + sequence.length) % sequence.length])
}
$("previous-save").onclick = () => advance(-1)
$("next-save").onclick = () => advance(1)
inspector.onkeydown = event => {
  if (event.altKey || event.ctrlKey || event.metaKey || event.isComposing || !inspected || event.target.closest("video")) return
  if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return
  event.preventDefault()
  advance(event.key === "ArrowLeft" ? -1 : 1)
}
$("close").onclick = () => inspector.close()
inspector.onclose = () => {
  if (inspector.open) return
  $("detail").replaceChildren()
  if (opener?.isConnected) opener.focus({preventScroll:true})
  opener = inspected = sequence = null
  if (!slug || embedded || !currentItemId()) return
  if (history.state?.pourSave) history.back()
  else history.replaceState(null, "", shareURL(boards[0]))
}
inspector.onclick = event => {
  if (event.target === inspector) inspector.close()
}
function openAddressedSave() {
  const id = currentItemId()
  if (!slug || embedded || !boards.length) return
  const board = boards[0]
  const item = validItemId(id) && board.items.find(entry => entry.id === id)
  if (shareDialog.open && shareTarget?.item && shareTarget.item !== item) shareDialog.close()
  if (item) {
    if (inspected?.item !== item) inspect(board, item, undefined, undefined, true)
  } else {
    if (inspector.open) inspector.close()
    if (id) notice("This save isn’t on the board.")
  }
}
window.addEventListener("popstate", openAddressedSave)
function tile(board, item, step, index, open) {
  const button = action("", open || (event => inspect(board, item, step, event.currentTarget)), "tile", step ? "step-" + index + "-" + item.id : "save-" + item.id)
  const label = item.kind === "note" ? [item.note || item.title, item.author].filter(Boolean).join(" · ") : item.title
  button.setAttribute("aria-label", step?.screen_name || label || item.id)
  if (!step && item.kind === "styleguide") {
    const card = el("div", "tile")
    card.append(guideCard(item, button))
    return card
  }
  button.append(media(item))
  if (!step && item.kind === "note") return button
  const caption = el("span", "caption")
  caption.append(el("span", "", step ? (index + 1) + "  " + (step.screen_name || item.title) : item.title))
  if (!step) {
    for (const hex of colors(paletteFor(item)).slice(0, 5)) {
      const dot = el("i")
      dot.style.background = hex
      caption.append(dot)
    }
  }
  button.append(caption)
  if (step?.caption) button.append(el("span", "muted", step.caption))
  return button
}
const presentation = $("presentation")
const previousStep = presentation.querySelector('[data-key="previous-step"]')
const nextStep = presentation.querySelector('[data-key="next-step"]')
const presentationMediaStatus = mediaStatus("presentation-media-status")
$("step-caption").after(presentationMediaStatus)
function present(flow, steps, start = 0) {
  let index = start
  const number = value => String(value).padStart(2, "0")
  function show(i) {
    if (i < 0 || i >= steps.length) return
    index = i
    const {item, step} = steps[i]
    presentationMediaStatus.textContent = ""
    presentationMediaStatus.hidden = true
    const screen = fullMedia(item, presentationMediaStatus)
    $("screen").replaceChildren(screen)
    $("step-progress").textContent = number(i + 1) + " / " + number(steps.length)
    $("step-name").textContent = step.screen_name || item.title || item.id
    $("step-caption").textContent = step.caption || ""
    $("step-interaction").textContent = step.interaction || ""
    const first = i === 0, last = i === steps.length - 1
    if ((first && previousStep.matches(":focus")) || (last && nextStep.matches(":focus"))) presentation.focus()
    previousStep.disabled = first
    nextStep.disabled = last
  }
  previousStep.onclick = () => show(index - 1)
  nextStep.onclick = () => show(index + 1)
  presentation.onkeydown = event => {
    event.stopPropagation()
    if (event.altKey || event.ctrlKey || event.metaKey || event.isComposing) return
    if (event.key === "ArrowLeft") show(index - 1)
    else if (event.key === "ArrowRight" || event.key === " ") show(index + 1)
    else return
    event.preventDefault()
  }
  presentation.setAttribute("aria-label", flow.title || flow.slug)
  show(start)
  presentation.showModal()
}
presentation.onclose = () => {
  if (presentation.open) return
  $("screen").replaceChildren()
  presentation.onkeydown = previousStep.onclick = nextStep.onclick = null
}
function boardFlows(board) {
  return (Array.isArray(board.flows) ? board.flows : []).flatMap(flow => {
    try {
      return [{flow, steps:window.PourSocial.flowSteps(board, flow)}]
    } catch {
      return []
    }
  })
}
function showFlow(board, entry, focused = false) {
  const {flow, steps} = entry
  const row = el("section", "flow")
  const strip = el("div", "strip")
  const title = flow.title || flow.slug
  row.setAttribute("aria-label", title)
  if (!embedded) {
    const heading = el(focused ? "h1" : "h2", "", title)
    const controls = el("div", "actions flow-actions")
    const button = action("Present", () => present(flow, steps), "muted", "present-" + flow.slug)
    button.setAttribute("aria-haspopup", "dialog")
    button.setAttribute("aria-controls", "presentation")
    const share = shareButton(board, false, {entry})
    controls.append(button, share)
    addFlowSave(controls, board, flow, share)
    if (!focused) {
      const direct = link(flowURL(board, flow), title)
      direct.dataset.key = "open-flow-" + flow.slug
      heading.replaceChildren(direct)
    }
    const count = steps.length + (steps.length === 1 ? " step" : " steps")
    const identity = el("div")
    identity.append(heading, el("p", "meta", [flow.app_name, count].filter(Boolean).join(" · ")))
    const bar = el("div", "flow-heading")
    bar.append(identity, controls)
    row.append(bar)
  }
  steps.forEach(({item, step}, i) => {
    const open = focused && !embedded ? () => present(flow, steps, i) : undefined
    strip.append(tile(board, item, step, i, open))
  })
  row.append(strip)
  $("flows").append(row)
}
function boardCard({board, cover}) {
  const card = link(boardLink(board), "", "tile board")
  card.dataset.key = "board-" + board.slug
  card.append(cover ? media(cover) : el("span", "unavailable", "Empty board"),
    el("h2", "", board.title),
    boardCredit(board.featured, board.items.length, board.flows?.length || 0))
  return card
}
function boardTags(board) {
  const tags = new Set()
  function add(entry) {
    for (const tag of itemTags(entry)) tags.add(tag.trim().toLowerCase())
  }
  add(board)
  for (const item of board.items) add(item)
  for (const flow of board.flows || []) add(flow)
  return tags
}
function paletteDistance(from, to) {
  let distance = 0, mass = 0
  for (const sample of from) {
    const nearest = Math.min(...to.map(other => labDistanceSquared(sample.lab, other.lab)))
    distance += Math.sqrt(nearest) * sample.mass
    mass += sample.mass
  }
  return distance / mass
}
function boardSimilarity(palette, tags, otherPalette, otherTags) {
  const shared = [...tags].filter(tag => otherTags.has(tag)).length
  const union = tags.size + otherTags.size - shared
  const weight = (union ? 1 : 0) + (palette.length || otherPalette.length ? 2 : 0)
  let score = union ? shared / union : 0
  if (palette.length && otherPalette.length) {
    const distance = paletteDistance(palette, otherPalette) + paletteDistance(otherPalette, palette)
    score += 2 * Math.max(0, 1 - distance)
  }
  return weight ? score / weight : 0
}
function relatedCard({slug, title, cover, count, palette}) {
  const card = link(boardLink({slug}), "", "tile")
  card.dataset.key = "related-" + slug
  const preview = el("div", "board-cover")
  preview.append(cover ? media(cover) : el("span", "unavailable", "Empty board"))
  card.append(preview)
  if (palette.length) {
    card.append(colorBand(Array.from({length:5}, (_, i) => palette[Math.floor(i * palette.length / 5)])))
  }
  card.append(el("h3", "", title || slug), el("span", "muted", count + (count === 1 ? " save" : " saves")))
  return card
}
async function showRelated(board, samples) {
  if (nodeBoards.length < 2 || !nodeBoards.includes(slug) || board.visibility && board.visibility !== "public") return
  const siblings = nodeBoards.filter(name => name !== slug)
  const tags = boardTags(board)
  const ranked = []
  async function candidate(name) {
    const other = await request(pathFor({slug:name}) + "/board.json", {priority:"low"})
    if (other.slug !== name || other.visibility && other.visibility !== "public" || !Array.isArray(other.items)) return
    const palette = unifiedPalette(other.items)
    const saves = other.items.filter(item => itemKind(item) === "save")
    const cover = other.items.find(item => item.id === other.cover_item_id) || saves[0] || other.items[0]
    const score = boardSimilarity(samples, tags, palette, boardTags(other))
    const swatches = palette.sort((a, b) => b.mass - a.mass).slice(0, 5).sort((a, b) => a.lab[0] - b.lab[0])
    ranked.push({slug:name, title:other.title, cover, count:saves.length, palette:swatches.map(s => s.hex), score})
  }
  for (let i = 0; i < siblings.length; i += 4) {
    await Promise.allSettled(siblings.slice(i, i + 4).map(candidate))
  }
  if (!ranked.length) return
  ranked.sort((a, b) => b.score - a.score || a.slug.localeCompare(b.slug))
  const section = el("section", "related")
  const heading = el("h2", "", handle ? "More from " + handle : "Related boards")
  heading.id = "related-title"
  section.setAttribute("aria-labelledby", heading.id)
  const cards = el("div", "related-boards")
  cards.append(...ranked.slice(0, 4).map(relatedCard))
  section.append(heading, cards)
  document.querySelector("main").after(section)
}
let allFlows = [], flows = []
function renderFlows() {
  $("flows").replaceChildren()
  if ($("flows").hidden || !flows.length) return
  for (const entry of flows) showFlow(boards[0], entry)
}
const flowToggle = action("Flows", () => {
  $("flows").hidden = !$("flows").hidden
  flowToggle.setAttribute("aria-expanded", !$("flows").hidden)
  renderFlows()
}, "", "toggle-flows")
flowToggle.setAttribute("aria-controls", "flows")
flowToggle.setAttribute("aria-expanded", "false")
const mood = moodSelector(render)
$("count").after(flowToggle, mood)
const search = el("input")
let keywords = []
const clear = action("Clear", resetFilters, "", "clear-filters")
clear.setAttribute("aria-keyshortcuts", "Escape")
function hasFilters() {
  return keywords.length || activeColor || mood.value || filters.section || filters.tag || filters.kind
}
function clearSelection(color = "") {
  keywords = []
  search.value = ""
  filters.section = filters.tag = filters.kind = mood.value = ""
  activeColor = color
}
function resetFilters() {
  const focus = document.activeElement
  clearSelection()
  render()
  if (focus === clear || !focus.isConnected) mood.focus({preventScroll:true})
}
document.addEventListener("keydown", event => {
  if (event.key !== "Escape" || event.defaultPrevented || event.isComposing || document.querySelector("dialog[open]") || !hasFilters()) return
  event.preventDefault()
  resetFilters()
})
function filterColor(hex, item) {
  activeColor = hex
  if (item ? !included(item) : !boards[0].items.some(included)) clearSelection(hex)
  render()
  $("hues").querySelector('[aria-pressed="true"]')?.focus({preventScroll:true})
}
function setupFilters(board) {
  const summary = $("summary")
  const view = $("node-view")
  const toggle = action("Filters", () => setFiltersOpen(summary.hidden), "", "toggle-filters")
  toggle.setAttribute("aria-controls", "summary")
  function setFiltersOpen(open) {
    summary.hidden = !open
    toggle.setAttribute("aria-expanded", open)
  }
  view.prepend($("count"), toggle, flowToggle)
  view.hidden = false
  setFiltersOpen(false)
  document.addEventListener("keydown", event => {
    if (isSearchShortcut(event)) setFiltersOpen(true)
  }, {capture:true})
  search.id = search.dataset.key = "board-search"
  search.type = "search"
  search.placeholder = "Search board"
  search.setAttribute("aria-label", search.placeholder)
  search.oninput = () => {
    keywords = search.value.toLowerCase().match(/\S+/g) || []
    render()
  }
  summary.prepend(search)
  const sections = new Set(), kinds = new Set(), tags = new Map()
  for (const item of board.items) {
    if (typeof item.section === "string" && item.section.trim()) sections.add(item.section)
    kinds.add(itemKind(item))
    for (const tag of new Set(itemTags(item))) tags.set(tag, (tags.get(tag) || 0) + 1)
  }
  function choice(field, value, label = value) {
    const button = action(label, () => {
      filters[field] = filters[field] === value ? "" : value
      render()
    }, "", value ? field + "-" + value : "all-" + field + "s")
    button.dataset.filter = field
    button.value = value
    return button
  }
  if (sections.size) {
    $("sections").append(choice("section", "", "All sections"))
    for (const name of sections) $("sections").append(choice("section", name))
    $("sections").hidden = false
  }
  mood.after(clear)
  const row = el("div", "board-filters")
  function group(label) {
    const group = el("div", "actions")
    group.setAttribute("role", "group")
    group.setAttribute("aria-label", label)
    row.append(group)
    return group
  }
  if (kinds.has("note") || kinds.has("styleguide")) {
    const kind = group("Kind")
    kind.append(choice("kind", "", "All"))
    for (const [key, label] of [["save", "Images"], ["note", "Notes"], ["styleguide", "Guides"]]) {
      if (!kinds.has(key)) continue
      const dot = el("span", "muted", "·")
      dot.setAttribute("aria-hidden", "true")
      kind.append(dot, choice("kind", key, label))
    }
  }
  if (tags.size) {
    const links = group("Tags")
    const ranked = [...tags.keys()].sort((a,b) => tags.get(b) - tags.get(a) || a.localeCompare(b))
    for (const tag of ranked.slice(0, 8)) links.append(choice("tag", tag))
  }
  $("filters").classList.add("board-tools")
  if (row.childElementCount) summary.append(row)
}
function included(item) {
  if (filters.section && item.section !== filters.section || filters.kind && itemKind(item) !== filters.kind ||
      filters.tag && !itemTags(item).includes(filters.tag) || !matchesMood(item.palette, mood.value)) return false
  if (keywords.length) {
    const text = [item.title, itemKeywords(item)].join(" ").toLowerCase()
    if (!keywords.every(word => text.includes(word))) return false
  }
  if (!activeColor) return true
  const palette = paletteFor(item)
  const group = colorGroups.get(activeColor)
  return group && colors(palette).some(hex => group.has(hex)) || matches(palette, activeColor)
}
function overview(board) {
  if ((activeColor || mood.value) && !board.items.some(included)) return []
  const cover = board.items.find(item => item.id === board.cover_item_id) ||
    board.items.find(item => item.kind === "save" && included(item)) || board.items.find(included)
  return [{board, cover, width:cover?.width, height:cover?.height}]
}
function render() {
  if (!showWall) return
  const allColors = activeColor && !hues.includes(activeColor) ? [activeColor, ...hues] : hues
  const selected = boards[0]
  const displayed = slug ? selected.items.filter(included) : boards.flatMap(overview)
  const label = !slug ? "board" : displayed.some(item => itemKind(item) !== "save") ? "item" : "save"
  if (slug) {
    const ids = new Set(displayed.map(item => item.id))
    flows = allFlows.filter(({steps}) => steps.some(({item}) => ids.has(item.id)))
    renderFlows()
  }
  $("count").textContent = displayed.length + " " + label + (displayed.length === 1 ? "" : "s")
  $("filters").classList.toggle("color-active", !!activeColor)
  const filterToggle = $("node-view").querySelector('[data-key="toggle-filters"]')
  if (filterToggle) filterToggle.textContent = hasFilters() ? "Filters active" : "Filters"
  flowToggle.hidden = !flows.length
  clear.hidden = !hasFilters()
  for (const button of $("filters").querySelectorAll("[data-filter]")) {
    button.setAttribute("aria-pressed", filters[button.dataset.filter] === button.value)
  }
  $("hues").replaceChildren(paletteBar(allColors, activeColor, hex => {
    const selected = hex || activeColor
    activeColor = hex
    render()
    const bar = $("hues")
    const target = bar.querySelector(`[value="${selected}"]`) || bar.querySelector(".swatch")
    target?.focus()
  }))
  $("filters").hidden = false
  showWall(displayed)
  $("state").textContent = displayed.length ? "" : hasFilters() ? "No matches for these filters." : slug ? "This board has no saves yet." : "No public boards yet."
}
function publicSource(value) {
  const address = http(value)
  if (!address) return ""
  const url = new URL(address)
  if (!url.hostname.includes(".") || /(?:^|\.)(?:localhost|local|internal|test)\.?$/.test(url.hostname) ||
      /^[\d.]+$/.test(url.hostname) || url.hostname.startsWith("[") || /[?#]/.test(url.href)) return ""
  return url.href
}
function attributionURL(source, forBrief = false) {
  const base = forBrief ? publicSource(source?.node_url) : nodeAddress(source?.node_url)
  if (!base || !validSlug(source.board_slug)) return ""
  const url = new URL("b/" + source.board_slug + "/", base.replace(/\/$/, "") + "/")
  if (validItemId(source.item_id)) url.searchParams.set("item", source.item_id)
  return url.href
}
function originalAttribution(item, immediate, direct, forBrief = false) {
  const source = item.original_source
  if (typeof source?.handle !== "string" || !validItemId(source.item_id)) return
  const url = attributionURL(source, forBrief)
  if (!url || url === immediate || url === direct) return
  const creator = trimmed(source.handle).replace(/^@/, "").replace(/\s+/g, " ")
  return {url, label:creator ? "Originally by @" + creator : "Original board"}
}
function briefCredit(item, prefix) {
  const rights = publicRights(item.rights)
  const author = trimmed(item.author).replace(/\s+/g, " ")
  const credit = [author,rights?.provider,rights?.credit,rights?.changes].filter(Boolean)
  const lines = []
  if (credit.length) lines.push(prefix + "Credit: " + JSON.stringify(Array.from(new Set(credit)).join(" · ")))
  if (rights) lines.push(prefix + rights.license + ": " + rights.license_url)
  return lines
}
function visualBrief(board, selected, selectedStep) {
  const text = value => trimmed(value).replace(/\s+/g, " ")
  const boardTitle = text(board.title) || board.slug
  const itemTitle = item => text(item.title) || item.id
  const linkLine = (label, url) => "- " + label + ": " + url
  const items = new Map(board.items.filter(item => validItemId(item.id)).map(item => [item.id, item]))
  const lines = ["# " + (selected ? itemTitle(selected) : boardTitle)]
  if (handle) lines.push("", "Curated by " + handle + (selected ? " in " + boardTitle + "." : "."))
  if (!selected && text(board.description)) lines.push("", text(board.description))
  const cover = items.get(board.cover_item_id)
  const visuals = [...items.values()].filter(item => ["save", "styleguide"].includes(itemKind(item)))
  const entries = visuals.length ? visuals : [...items.values()].filter(item => itemKind(item) === "note")
  const ordered = entries.includes(cover) ? [cover, ...entries.filter(item => item !== cover)] : entries
  const references = selected ? [selected] : ordered.slice(0, 8)
  if (!selected && references.length) lines.push("", visuals.length ? "## Visual references" : "## Notes")
  for (const item of references) {
    lines.push("")
    if (!selected) lines.push("### " + itemTitle(item))
    if (itemKind(item) === "note") {
      const author = text(item.author)
      lines.push("- Note" + (author ? " by " + author : "") + ": " + (text(item.note) || itemTitle(item)))
    }
    if (itemKind(item) !== "note") lines.push(...briefCredit(item, "- "))
    if (text(item.caption)) lines.push("- Source caption: " + text(item.caption))
    lines.push(linkLine("Save", shareURL(board, item).href))
    const source = http(item.source_url)
    const direct = creditLink(source)
    if (direct) lines.push(linkLine("Original source", direct))
    else if (source && publicSource(new URL(source).origin)) lines.push("- Original source: Open the Original source link on the save.")
    if (typeof item.hash === "string" && /^[a-f0-9]{64}$/.test(item.hash) && itemKind(item) === "save") {
      lines.push(linkLine("Media", new URL("blobs/" + item.hash, nodeHome).href))
    }
    const palette = colors(paletteFor(item)).slice(0, 5)
    if (palette.length) lines.push("- Palette: " + palette.join(", "))
    const attribution = attributionURL(item.source, true)
    if (attribution) lines.push(linkLine("Collected from", attribution))
    const original = originalAttribution(item, attribution, direct, true)
    if (original) lines.push(linkLine(original.label, original.url))
  }
  const flowReferences = (board.flows || []).map(flow => ({
    flow, steps:flow.steps.map((step, i) => ({step, item:items.get(step.item_id), number:i + 1}))
      .filter(entry => entry.item && (!selected || entry.item === selected))
  })).filter(entry => entry.steps.length)
  if (selectedStep) {
    const index = flowReferences.findIndex(entry => entry.steps.some(reference => reference.step === selectedStep))
    if (index >= 0) {
      const [opened] = flowReferences.splice(index, 1)
      const stepIndex = opened.steps.findIndex(entry => entry.step === selectedStep)
      if (stepIndex >= 8) opened.steps = [opened.steps[stepIndex], ...opened.steps.slice(0, 7)]
      flowReferences.unshift(opened)
    }
  }
  for (const {flow, steps} of flowReferences.slice(0, 4)) {
    lines.push("", "## Flow · " + (text(flow.title) || flow.slug))
    for (const {step, item, number} of steps.slice(0, 8)) {
      const detail = [...new Set([text(step.caption), text(step.interaction)])].filter(Boolean).join(" · ")
      lines.push(number + ". " + (text(step.screen_name) || itemTitle(item)) + (detail ? " — " + detail : ""),
        "   " + shareURL(board, item).href)
    }
  }
  lines.push("", "## Board", linkLine("Board", shareURL(board).href),
    linkLine("Public manifest", new URL(pathFor(board) + "/board.json", nodeHome).href))
  if (selected && text(board.description)) lines.push("- Board direction: " + text(board.description))
  lines.push("", "Use these references to identify the visual and interaction choices relevant to the task. Explain which choices you would carry over and cite the save or original source for each.")
  return lines.join("\n") + "\n"
}
function flowBrief(board, {flow, steps}) {
  const lines = ["# " + (trimmed(flow.title) || flow.slug), "", flowURL(board, flow).href]
  if (handle) lines.push("Curated by " + handle)
  for (const [index, {step, item}] of steps.entries()) {
    lines.push("", `${index + 1}. ${trimmed(step.screen_name) || trimmed(item.title) || item.id}`)
    for (const text of [step.caption, step.interaction]) {
      if (trimmed(text)) lines.push("   " + text.trim())
    }
    lines.push("   " + shareURL(board, item).href, ...briefCredit(item, "   "))
    const source = creditLink(item.source_url)
    if (source) lines.push("   Original source: " + source)
  }
  return lines.join("\n") + "\n"
}
const shareDialog = $("node-share")
const shareStatus = $("node-share-status")
let shareTarget
const shellWord = value => /^[\w.:/-]+$/.test(value) ? value : "'" + value.replaceAll("'", "'\"'\"'") + "'"
function localCommand(board, item) {
  const origin = nodeHome.origin
  const local = nodeHome.pathname === "/" &&
    /^(?:https:\/\/[a-z0-9.-]+|http:\/\/(?:127\.0\.0\.1|localhost)(?::\d+)?)$/.test(origin)
  const hosted = hostedHandle && registry?.origin === origin
  if ((!local && !hosted) || item && !/^[a-f0-9]{16}$/.test(item.id)) return ""
  const registryOption = hosted ? " --registry " + shellWord(origin) : ""
  if (!board) return "pour follow " + (hosted ? "@" + hostedHandle : shellWord(origin)) + registryOption
  const reference = shareURL(board).href.slice(0, -1) + (item ? "/" + item.id : "")
  return "pour repour " + shellWord(reference) + " --into inbox" +
    (hosted ? " --handle " + hostedHandle + registryOption : "")
}
async function copyShareText(value, confirmation, field) {
  const target = shareTarget
  try {
    await navigator.clipboard.writeText(value)
    if (shareDialog.open && shareTarget === target) shareStatus.textContent = confirmation
  } catch {
    if (!shareDialog.open || shareTarget !== target) return
    field.value = value
    field.focus()
    field.select()
    shareStatus.textContent = "Text selected. Use your device’s Copy action."
  }
}
function openShare(board, {item, step, entry}) {
  shareTarget = {board, item, entry}
  $("node-share-title").textContent = entry ? "Share flow" : item ? "Share save" : board ? "Share board" : "Share profile"
  $("node-share-url").value = (entry ? flowURL(board, entry.flow) : shareURL(board, item)).href
  $("node-brief").hidden = !board
  $("node-copy-brief").hidden = !board
  $("node-brief-text").value = entry ? flowBrief(board, entry) : board ? visualBrief(board, item, step) : ""
  $("node-brief-text").scrollTop = 0
  $("node-export").hidden = !!(item || entry)
  $("node-cli").hidden = !!entry || !localCommand(board, item) || !board && !!registry
  $("node-cli").textContent = board ? "Copy local Repour command" : "Copy local Follow command"
  shareStatus.textContent = ""
  shareDialog.showModal()
}
function shareButton(board, primary, target = {}) {
  const key = target.entry ? "share-flow-" + target.entry.flow.slug : target.item ? "share-save" : board ? "share-board" : "share-profile"
  const button = action(target.entry ? "Share flow" : "Share", () => openShare(board, target), primary ? "primary" : "", key)
  button.setAttribute("aria-haspopup", "dialog")
  button.setAttribute("aria-controls", "node-share")
  return button
}
$("node-copy-link").onclick = () => {
  const field = $("node-share-url")
  copyShareText(field.value, "Link copied.", field)
}
$("node-copy-brief").onclick = () => {
  const field = $("node-brief-text")
  copyShareText(field.value, "Brief copied.", field)
}
$("node-export").onclick = () => openExporter(shareTarget.board)
$("node-cli").onclick = () => {
  const {board, item} = shareTarget
  const command = localCommand(board, item)
  if (command) copy(command, "Pour command copied")
}
function exportTokens(board) {
  const styles = board.items.flatMap(item => item.styleguide || [])
  const values = key => [...new Set(styles.flatMap(style => style[key] || [])
    .filter(value => typeof value === "string").map(value => value.trim()).filter(Boolean))].slice(0, 32)
  const palette = colors([...selection(board.items.flatMap(item => item.palette || []), 8), ...values("colors")])
  const length = /^\d*\.?\d+(?:px|rem|em|%)$|^0$/
  const lengths = (key, multiple = false) => values(key).filter(value => {
    const parts = value.split(/\s+/)
    return parts.length <= (multiple ? 4 : 1) && parts.every(part => length.test(part))
  })
  return {
    color:palette.map(hex => hex.toLowerCase()),
    font:values("fonts").filter(value => !/[;{}()\/\\\r\n]/.test(value) && CSS.supports("font-family", value)),
    text:lengths("type_scale"),
    radius:lengths("radii", true),
    spacing:lengths("spacing"),
    shadow:values("shadows").filter(value => /^[\w\s.,#%()-]+$/.test(value) && !/url\s*\(/i.test(value) && CSS.supports("box-shadow", value))
  }
}
function cssTokens(tokens, tailwind) {
  const lines = Object.entries(tokens).flatMap(([group, values]) => values.map((value, index) => {
    const name = tailwind ? group + "-pour" : "pour-" + group
    return "  --" + name + "-" + (index + 1) + ": " + value + ";"
  }))
  return [(tailwind ? "@theme" : ":root") + " {", ...lines, "}", ""].join("\n")
}
function dtcgTokens(tokens) {
  const output = {}
  for (const [group, values] of Object.entries(tokens)) {
    values.forEach((value, index) => {
      const name = "pour-" + group + "-" + (index + 1)
      if (group === "color") {
        const components = value.slice(1).match(/../g).map(channel => parseInt(channel, 16) / 255)
        output[name] = {$type:"color", $value:{colorSpace:"srgb", components, hex:value}}
      } else if (group === "font") {
        const families = value.match(/"[^"]*"|'[^']*'|[^,"']+/g).map(family => family.trim().replace(/^["']|["']$/g, "")).filter(Boolean)
        if (families.length) output[name] = {$type:"fontFamily", $value:families}
      } else {
        const dimension = value.match(/^(\d*\.?\d+)(px|rem)$/)
        if (dimension) output[name] = {$type:"dimension", $value:{value:Number(dimension[1]), unit:dimension[2]}}
      }
    })
  }
  return JSON.stringify(output, null, 2) + "\n"
}
function designBrief(board, tokens) {
  const label = value => String(value || "").replace(/\s+/g, " ").trim().replace(/[\\`*_[\]<>]/g, "\\$&")
  const name = board.title?.trim() || board.slug
  const front = ["---", "version: alpha", "name: " + JSON.stringify(name)]
  function group(key, values, prefix) {
    if (values.length) front.push(key + ":", ...values.map((value, i) => "  " + prefix + "-" + (i + 1) + ": " + JSON.stringify(value)))
  }
  group("colors", tokens.color, "swatch")
  if (tokens.font.length || tokens.text.length) {
    front.push("typography:",
      ...tokens.font.map((value, i) => "  family-" + (i + 1) + ":\n    fontFamily: " + JSON.stringify(value)),
      ...tokens.text.map((value, i) => "  size-" + (i + 1) + ":\n    fontSize: " + JSON.stringify(value)))
  }
  group("rounded", tokens.radius, "sample")
  group("spacing", tokens.spacing, "sample")
  const brief = ["## Overview", label(board.description) || label(name)]
  if (board.items.length) {
    const references = board.items.map(item => {
      const source = http(item.source_url) || (item.hash && new URL("blobs/" + encodeURIComponent(item.hash), nodeHome).href)
      return "- " + label(item.title || item.id) + (source ? " <" + source + ">" : "")
    })
    brief.push("## References", references.join("\n"))
  }
  for (const flow of board.flows || []) {
    if (!flow.steps.length) continue
    const steps = flow.steps.map((step, index) =>
      (index + 1) + ". " + label(step.screen_name || step.item_id) + (step.caption ? " — " + label(step.caption) : ""))
    brief.push("## " + label(flow.title), steps.join("\n"))
  }
  return front.concat("---").join("\n") + "\n\n" + brief.join("\n\n") + "\n"
}
const exporter = $("exporter")
const exportFormat = $("export-format")
const embedFlow = $("embed-flow")
const exportPreview = $("export-preview")
const exportStatus = $("export-status")
let exportsForBoard
function exportCommand(label, key, command) {
  const button = copyButton(label, () => {
    const slug = exportsForBoard.board.slug
    const theme = matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"
    return command(slug) + " --theme " + theme
  }, "export-command", key)
  button.setAttribute("aria-live", "polite")
  return button
}
const singleFile = exportCommand("Copy single-file HTML command", "copy-single-file-command",
  slug => `pour export --single-file ${slug} --out ${slug}.html`)
const slideshow = exportCommand("Copy slideshow HTML command", "copy-slideshow-command",
  slug => `pour export ${slug} --slideshow ${slug}-slideshow.html`)
const pdfLookbook = exportCommand("Copy PDF lookbook command", "copy-pdf-command",
  slug => `pour export --pdf ${slug} --out ${slug}.pdf`)
const carouselDeck = exportCommand("Copy carousel deck command", "copy-deck-command",
  slug => `pour deck ${slug} --out ${slug}-deck --format portrait`)
const vectorSvg = exportCommand("Copy vector SVG command", "copy-svg-command",
  slug => `pour export --svg ${slug} --out ${slug}.svg`)
const themeCard = exportCommand("Copy UI Theme Card command", "copy-theme-command",
  slug => `pour theme ${slug} --out ${slug}-theme.png`)
const boardCommands = [singleFile, slideshow, pdfLookbook, carouselDeck, vectorSvg, themeCard]
exportStatus.before(...boardCommands, portfolioAction())

async function copyExport(field) {
  const current = exportsForBoard
  const format = exportFormat.value
  try {
    await navigator.clipboard.writeText(field.value)
    if (exporter.open && current === exportsForBoard && format === exportFormat.value) exportStatus.textContent = "Copied"
  } catch {
    if (!exporter.open || current !== exportsForBoard || format !== exportFormat.value) return
    field.focus()
    field.select()
    exportStatus.textContent = "Press " + (/Mac/.test(navigator.platform) ? "⌘C" : "Ctrl+C") + " to copy."
  }
}
function showExport() {
  const feed = exportFormat.value === "feed"
  const embed = exportFormat.value === "embed"
  $("embed-source").hidden = !embed || embedFlow.length < 2
  exportPreview.hidden = $("export-copy").hidden = feed
  $("export-feed").hidden = !feed
  exportStatus.textContent = ""
  if (!feed) {
    exportPreview.value = embed ? embedHTML(exportsForBoard.board) : exportsForBoard[exportFormat.value]
    exportPreview.scrollTop = exportPreview.scrollLeft = 0
  }
}
function embedHTML(board) {
  const url = shareURL(board)
  if (embedFlow.value) url.searchParams.set("flow", embedFlow.value)
  url.searchParams.set("embed", "1")
  return `<iframe src="${url.href.replaceAll("&", "&amp;")}" width="100%" height="640" style="border:1px solid #d9d6cf;border-radius:10px" loading="lazy"></iframe>`
}
function feedExports(board) {
  const reference = shareURL(board).href
  const fields = [["link", board ? "Board URL" : "Profile URL", reference]]
  if (board) {
    if (manifest.oembed === true && (!manifest.node_url || nodeAddress(manifest.node_url) === nodeAddress(nodeHome.href))) {
      const endpoint = new URL("oembed.json", nodeHome)
      endpoint.searchParams.set("url", reference)
      fields.push(["oembed", "oEmbed URL", endpoint.href])
    }
    fields.push(["sheet-command", "Moodboard PNG", "pour sheet " + shellWord(board.slug) + " --out poster.png"])
    if (board.items.some(item => item.kind === "styleguide")) {
      fields.push(["styleguide-sheet-command", "Style guide PNG", "pour styleguide sheet " + shellWord(board.slug) + " --out guide.png"])
    }
    for (const flow of board.flows || []) {
      if (!/^[a-z0-9_-]+$/.test(flow.slug) || !flow.steps?.length) continue
      fields.push(["flow-sheet-" + flow.slug, "Storyboard · " + (flow.title || flow.slug),
        "pour flow sheet " + shellWord(board.slug) + " " + shellWord(flow.slug) + " --out flow.png"])
    }
    const repour = localCommand(board)
    if (repour) fields.push(["repour-command", "Repour command", repour])
  }
  fields.push(["feed-url", "Atom feed URL", new URL("feed.xml", nodeHome).href])
  const follow = localCommand()
  if (follow) fields.push(["follow-command", "Follow command", follow])
  $("export-feed").replaceChildren(...fields.map(([key, name, value]) => {
    const label = el("label", "meta", name)
    const field = el("input")
    field.id = label.htmlFor = "export-" + key
    field.dataset.key = field.id
    field.readOnly = true
    field.value = value
    const button = action("Copy", () => copyExport(field), "", "copy-" + key)
    button.setAttribute("aria-label", "Copy " + name.toLowerCase())
    const row = el("div", "export-feed-row")
    row.append(label, field, button)
    return row
  }))
  if (board && hasPublicSheets(board)) {
    $("export-feed").prepend(sheetLink(boardLink(board) + "sheet.png", "Open moodboard PNG", "open-sheet"),
      tasteLink(board, "export-taste-png"))
  } else if (!board && manifest?.sheets === true && boards.length) {
    $("export-feed").prepend(sheetLink(nodePath("taste.png"), "Open Taste Card PNG", "export-taste-png"))
  }
  if (board && slug) {
    $("export-feed").prepend(action("Print contact sheet", () => {
      exporter.close()
      window.print()
    }, "sheet-link", "print-contact-sheet"))
  }
}
const exportCard = $("export-card")
exportCard.onload = () => exportCard.hidden = false
exportCard.onerror = () => exportCard.hidden = true
const exportBoard = $("export-board")
exportBoard.onchange = () => openExporter(boards.find(board => board.slug === exportBoard.value))
function exportOption(label, value) {
  const option = el("option", "", label)
  option.value = value
  return option
}
async function openExporter(board) {
  const tokens = board && exportTokens(board)
  const outputs = board ? {
    board,
    design:designBrief(board, tokens),
    css:cssTokens(tokens, false),
    tailwind:cssTokens(tokens, true),
    dtcg:dtcgTokens(tokens)
  } : {}
  exportsForBoard = outputs
  for (const button of boardCommands) button.hidden = !validSlug(board?.slug)
  exportCard.hidden = true
  if (document.querySelector('meta[property="og:image"]')) exportCard.src = (board ? boardLink(board) : nodeHome.pathname) + "og.png"
  $("export-scope").hidden = !!slug || !boards.length
  if (!slug && !exportBoard.length) {
    exportBoard.add(exportOption("Profile", ""))
    for (const entry of boards) exportBoard.add(exportOption(entry.title || entry.slug, entry.slug))
  }
  exportBoard.value = board?.slug || ""
  for (const option of exportFormat.options) option.hidden = !board && !["feed", "embed"].includes(option.value)
  exportFormat.value = board ? "design" : "feed"
  embedFlow.replaceChildren(exportOption(board ? "Board" : "Profile", ""))
  for (const flow of board?.flows || []) {
    if (flow.steps?.length) embedFlow.add(exportOption("Flow · " + (flow.title || flow.slug), flow.slug))
  }
  feedExports(board)
  showExport()
  if (!exporter.open) exporter.showModal()
  exporter.scrollTop = 0
  if (!board || !Array.isArray(manifest.design_boards) || !manifest.design_boards.includes(board.slug)) return
  try {
    const response = await fetch(pathFor(board) + "/design.md", {signal:AbortSignal.timeout(5000)})
    if (!response.ok || response.headers.get("Content-Type")?.includes("text/html")) return
    const text = await response.text()
    if (!text.trim() || /^\s*<(?:!doctype\s+html|html\b)/i.test(text)) return
    outputs.design = text
    if (exporter.open && exportsForBoard === outputs && exportFormat.value === "design") showExport()
  } catch {}
}
exportFormat.onchange = showExport
embedFlow.onchange = showExport
$("export-copy").onclick = () => copyExport(exportPreview)
exporter.onkeydown = event => event.stopPropagation()
function setupPrint(board) {
  const print = matchMedia("print")
  const sheet = el("section", "contact-sheet")
  root.dataset.board = board.slug
  let scrollTop
  function prepare() {
    if (sheet.isConnected) return
    const heading = el("div", "sheet-heading")
    const title = el("div")
    title.append(el("h1", "", board.title || board.slug), el("p", "muted", handle || location.host))
    heading.append(title, colorBand(embedded ? unifiedPalette(board.items) : hues))
    const grid = el("div", "sheet-grid")
    for (const item of board.items) {
      const card = el("figure")
      const preview = media(item)
      if (preview instanceof HTMLImageElement) {
        preview.loading = "eager"
        preview.decoding = "sync"
      }
      card.append(preview)
      if (itemKind(item) === "save" && item.title) card.append(el("figcaption", "", item.title))
      grid.append(card)
    }
    sheet.replaceChildren(heading, grid)
    scrollTop = scrollY
    document.querySelector("main").before(sheet)
  }
  function restore() {
    if (print.matches || !sheet.isConnected) return
    sheet.remove()
    sheet.replaceChildren()
    scrollTo(0, scrollTop)
  }
  addEventListener("beforeprint", prepare)
  addEventListener("afterprint", restore)
  print.addEventListener("change", () => print.matches ? prepare() : restore())
  if (print.matches) prepare()
}
function showEmbed(board) {
  const entry = addressedFlow && addressFlowEntry()
  const watermark = link(entry ? flowURL(board, entry.flow) : shareURL(slug ? board : undefined), "Pour", "watermark")
  watermark.dataset.key = "open-full-board"
  watermark.target = "_blank"
  watermark.rel = "noopener"
  watermark.setAttribute("aria-label", "Pour · Open full " + (entry ? "flow" : slug ? "board" : "library"))
  document.body.append(watermark)
  if (addressedFlow) {
    showAddressedFlow(board, entry)
    return
  }
  const items = slug ? board.items : boards.flatMap(overview)
  showWall(items)
  $("state").textContent = items.length ? "" : slug ? "This board has no saves yet." : "No public boards yet."
}
function addressFlowEntry() {
  const [requested, ...duplicates] = params.getAll("flow")
  if (!duplicates.length) return allFlows.find(({flow}) => flow.slug === requested)
}
function showAddressedFlow(board, entry) {
  if (!embedded) {
    const back = link(shareURL(board), "← Back to board", "node-board-link")
    back.dataset.key = "flow-back-to-board"
    $("intro").append(back)
  }
  if (entry) {
    document.title = (entry.flow.title || entry.flow.slug) + " · Pour"
    $("flows").hidden = false
    showFlow(board, entry, true)
  } else $("state").textContent = "This flow is unavailable."
}
function nodeWall(featured, cards = []) {
  const preview = new WeakMap()
  const wall = spatialWall($("wall"), item => preview.get(item)?.cloneNode(true) || (slug ? tile(boards[0], item) : boardCard(item)), slug ? 0 : 56,
    {canvasOnly:embedded, startInGrid:!slug && featured, toggleHost:slug && !embedded ? $("node-view") : undefined})
  if (cards.length) wall(cards.map(card => {
    const image = card.querySelector("img")
    const id = card.dataset.key.slice(slug ? 5 : 6)
    const entry = slug ? {id} : {board:{slug:id}, cover:{id:card.dataset.cover || undefined}}
    entry.width = Number(image?.getAttribute("width"))
    entry.height = Number(image?.getAttribute("height"))
    preview.set(entry, card)
    return entry
  }))
  return wall
}
function initialWall() {
  const fallback = $("fallback")
  if (!fallback || embedded) return
  if (fallback.dataset.boardSlug !== (slug || "")) {
    fallback.hidden = true
    return
  }
  const gallery = fallback.querySelector(".fallback-art")
  const cards = [...gallery.querySelectorAll(".tile")]
  if (!cards.length) return
  if (!slug) {
    const controls = el("div", "actions node-board-actions")
    controls.append(shareButton(undefined, true))
    fallback.querySelector(".intro").append(controls)
    const bar = fallback.querySelector(".fallback-bar")
    $("count").textContent = bar.textContent
    flowToggle.hidden = true
    bar.remove()
    const samples = el("div", "palette")
    for (const hex of selection(cards.flatMap(card => card.dataset.colors?.split(" ") || []))) {
      const dot = el("span", "swatch")
      dot.style.setProperty("--color", hex)
      samples.append(dot)
    }
    $("hues").append(samples)
    $("filters").hidden = false
  }
  document.body.classList.toggle("node-board", !!slug)
  gallery.remove()
  return nodeWall(!!gallery.querySelector(".featured"), cards)
}
async function loadNode() {
  const preview = addressedFlow ? undefined : initialWall()
  manifest = await request(nodePath(".well-known/pour.json")).catch(error => {
    if (error.status !== 404) throw error
    return request(nodePath("profile.json"))
  })
  const name = typeof manifest.handle === "string" ? manifest.handle.replace(/^@/, "") : ""
  handle = name ? "@" + name : ""
  nodeBoards = publicSlugs(manifest.boards)
  const slugs = slug ? [slug] : nodeBoards
  const results = await Promise.allSettled(slugs.map(async key => {
    if (!validSlug(key)) throw new Error("Invalid board address")
    const board = await request(pathFor({slug:key}) + "/board.json")
    if (!publicListing(board) || board.slug !== key || !Array.isArray(board.items)) throw new Error("This board is unavailable.")
    return board
  }))
  boards = results.filter(r => r.status === "fulfilled").map(r => r.value)
  if (results.length && !boards.length) throw results[0].reason
  if (!slug) boards = profileBoards(boards, manifest.pinned_boards)
  const board = boards[0]
  if (slug) allFlows = boardFlows(board)
  if (!addressedFlow) showWall = preview || nodeWall(boards.some(board => board.featured))
  const title = slug ? board.title : manifest.display_name || handle || location.host
  document.title = title + " · Pour"
  const focused = document.activeElement.closest("#fallback, #fallback-notes, #wall") && document.activeElement.dataset.key
  $("fallback")?.remove()
  $("fallback-notes")?.remove()
  if (embedded) {
    showEmbed(board)
    if (slug && !addressedFlow) setupPrint(board)
    return
  }
  registryReady = findRegistry(name).then(found => registry = found)
  if (addressedFlow) {
    document.body.classList.add("node-board")
    showAddressedFlow(board, addressFlowEntry())
    return
  }
  $("owner").textContent = handle || location.host
  $("owner").hidden = !!slug
  document.body.classList.toggle("node-board", !!slug)
  const text = el("div", slug ? "node-board-heading" : "identity")
  if (slug) {
    const author = link(nodeHome, handle || manifest.display_name || nodeHome.host, "node-board-link")
    author.dataset.key = "board-creator"
    text.append(author)
  }
  const heading = el("h1", "", title)
  if (!slug && handle && title !== handle) heading.append(el("span", "muted", handle))
  text.append(heading, el("p", "muted", slug ? board.description : manifest.bio))
  if (!slug) {
    const website = profileWebsite(manifest.website)
    if (website) text.append(website)
    if (manifest.sheets === true && boards.length) text.append(sheetLink(nodePath("taste.png"), "Taste Card PNG", "profile-taste-png"))
  }
  if (results.length !== boards.length) text.append(el("p", "muted", "Some boards couldn’t be loaded."))
  const controls = el("div", "actions node-board-actions")
  const share = shareButton(slug ? board : undefined, true)
  controls.append(share)
  if (slug) {
    setupFilters(board)
    const samples = unifiedPalette(board.items)
    for (const sample of samples) colorGroups.set(sample.hex, sample.members)
    hues = samples.map(sample => sample.hex)
    $("node-view").append(paletteButton(board, samples))
    showRelated(board, samples)
  } else hues = selection(boards.flatMap(boardColors))
  $("intro").append(text, controls)
  render()
  if (focused) (document.querySelector(`[data-key="${CSS.escape(focused)}"]`) || $("main")).focus({preventScroll:true})
  if (slug) {
    setupPrint(board)
    openAddressedSave()
  }
  if (!await registryReady) return
  if (shareDialog.open) $("node-cli").hidden = !!shareTarget.entry || !shareTarget.board || !localCommand(shareTarget.board, shareTarget.item)
  const collect = slug && collectionLink("Save board", "save-board", "save", board)
  const follow = collectionLink("Follow " + handle, "follow", "follow")
  if (collect) controls.prepend(collect)
  controls.insertBefore(follow, share)
  if (collect || !slug) share.classList.remove("primary")
  const activeActions = $("detail").querySelector(".node-save-actions")
  if (inspected && activeActions) {
    const save = collectionLink("Save", "save-item", "save", inspected.board, inspected.item)
    if (save) {
      activeActions.firstElementChild.classList.remove("primary")
      activeActions.prepend(save)
    }
  }
}
loadNode().catch(error => $("state").textContent = error.message)

$("jump").hidden = embedded
if (!embedded) quickJump(add => {
  const follow = document.querySelector('[data-key="follow"]')
  if (follow) add("Action", "Follow " + (handle || location.host), "follow", () => follow.click())
  const share = $("intro").querySelector('[aria-controls="node-share"]')
  if (share) add("Action", slug ? "Share board" : "Share profile", share.dataset.key, () => share.click(), "Copy direct link and visual brief")
  if (!slug) add("Action", "Export profile", "export-profile", () => openExporter(), "Share feed embed HTML")
  for (const board of boards) {
    add("Action", "Export" + (slug ? "" : " · " + board.title), "export-" + board.slug, () => openExporter(board), "Copy DESIGN.md tokens feed embed HTML share sheet poster single-file offline slideshow HTML PDF lookbook carousel deck vector SVG UI Theme Card")
  }
  for (const name of nodeBoards) {
    const board = boards.find(board => board.slug === name)
    add("Board", board?.title || name.replaceAll("-", " "), "board-" + name, () => location.assign(boardLink({slug:name})), name)
  }
  const palette = $("filters").querySelector('[data-key="palette"]')
  if (palette) {
    add("Action", "Palette", "palette", () => palette.click(), "WCAG contrast colors CSS OkLCh harmonies accessibility audit")
    add("Action", "Board taste", "palette-taste", () => {
      palette.click()
      document.querySelector('[data-key="palette-taste"]').click()
    }, "Stats moods orientation cameras sources")
    add("Action", "Color vision", "palette-color-vision", () => {
      palette.click()
      $("palette-color-vision").click()
    }, "Palette CVD collisions protanopia deuteranopia tritanopia")
    add("Action", "Contrast", "palette-contrast", () => {
      palette.click()
      $("palette-contrast").click()
    }, "Palette WCAG matrix AA AAA foreground background")
  }
  if (hasFilters()) add("Action", "Clear filters", "clear-filters", resetFilters)
  for (const button of $("filters").querySelectorAll("[data-filter]")) {
    const field = button.dataset.filter
    add({kind:"Kind", tag:"Tag", section:"Section"}[field], button.textContent, button.dataset.key, () => {
      clearSelection()
      filters[field] = button.value
      render()
    })
  }
  for (const board of boards) {
    for (const item of board.items) {
      add(slug ? "Save" : board.title, item.title || item.id, "save-" + board.slug + "-" + item.id,
        () => inspect(board, item), itemKeywords(item))
    }
  }
}, slug ? search : null)
