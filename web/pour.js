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
