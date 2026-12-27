const byId = id => document.getElementById(id)
const dark = matchMedia("(prefers-color-scheme: dark)")
const valid = name => /^[a-z0-9_][a-z0-9_-]{1,22}[a-z0-9_]$/.test(name)
document.documentElement.dataset.theme = dark.matches ? "dark" : "light"

document.addEventListener("DOMContentLoaded", start)

function start() {
  const header = document.querySelector("header")
  const onScroll = () => header.classList.toggle("scrolled", scrollY > 0)
  onScroll()
  addEventListener("scroll", onScroll, {passive:true})
  const theme = byId("theme")
  let choice

  function setTheme(mode) {
    document.documentElement.dataset.theme = mode
    theme?.setAttribute("aria-pressed", mode === "dark")
  }

  dark.onchange = () => { if (!choice) setTheme(dark.matches ? "dark" : "light") }
  if (theme) {
    try { choice = localStorage.getItem("pour-theme") } catch {}
    setTheme(choice || document.documentElement.dataset.theme)
    theme.onclick = () => {
      setTheme(document.documentElement.dataset.theme === "dark" ? "light" : "dark")
      choice = document.documentElement.dataset.theme
      try { localStorage.setItem("pour-theme", choice) } catch {}
    }
  }

  let timer
  function notify(message) {
    const notice = byId("notice")
    notice.textContent = message
    clearTimeout(timer)
    timer = setTimeout(() => notice.textContent = "", 2600)
  }

  async function copy(node) {
    try {
      await navigator.clipboard.writeText(node.textContent.trim())
      notify("Copied to clipboard")
    } catch {
      const selection = getSelection()
      selection.selectAllChildren(node)
      if (document.execCommand("copy")) {
        selection.removeAllRanges()
        notify("Copied to clipboard")
      } else notify("Text selected. Use your keyboard to copy.")
    }
  }
  for (const button of document.querySelectorAll("[data-copy]")) {
    button.onclick = () => copy(button.querySelector("code"))
  }
  for (const block of document.querySelectorAll("pre, #migration dd")) {
    const button = document.createElement("button")
    button.className = "copy"
    button.textContent = "Copy"
    const label = block.previousElementSibling
    const name = label?.matches("dt") ? label.textContent + " command" : block.id.replaceAll("-", " ")
    button.setAttribute("aria-label", "Copy " + name)
    button.id = "copy-" + block.id
    button.onclick = () => copy(block.querySelector("code"))
    block.append(button)
  }

  const query = new URLSearchParams(location.search)
  const requested = query.get("handle") || query.get("name")
  if (byId("chosen") && requested && valid(requested)) {
    for (const element of document.querySelectorAll("[data-name]")) element.textContent = requested
  }

  if (byId("gallery")) {
    claim()
    demo(copy)
  }
}

function claim() {
  const input = byId("handle")
  const status = byId("availability")
  const address = input.parentElement
  const context = document.createElement("canvas").getContext("2d")
  const preview = byId("handle-preview")
  const previewAddress = preview.querySelector(".preview-address")
  const swatches = byId("preview-palette").children
  let timeout, checking, current, taken, generation = 0
  function previewHandle(name) {
    preview.hidden = !name
    byId("preview-name").textContent = name
    let hue = 0
    for (const letter of name) hue = (hue * 31 + letter.charCodeAt(0)) % 360
    for (let i = 0; i < swatches.length; i++) {
      const angle = radians(hue + i * 32)
      const chroma = [.06, .09, .12, .1, .06][i]
      swatches[i].style.backgroundColor = "oklab(" + [.36, .51, .66, .76, .88][i] + " " +
        Math.cos(angle) * chroma + " " + Math.sin(angle) * chroma + ")"
    }
  }
  function fit() {
    const width = address.parentElement.clientWidth
    for (const size of [64,48,44,32,24,20,16]) {
      if (size > parseFloat(getComputedStyle(address.parentElement).fontSize)) continue
      context.font = "500 " + size + "px Geist"
      context.letterSpacing = -size * .04 + "px"
      address.style.fontSize = size + "px"
      if (context.measureText("pour.sh/@" + (input.value || input.placeholder)).width + 6 < width) break
    }
    if (preview.hidden) return
    context.font = "500 20px Geist"
    context.letterSpacing = "-0.8px"
    const scale = previewAddress.clientWidth / (context.measureText(previewAddress.textContent).width + 2)
    previewAddress.style.fontSize = Math.min(20, Math.max(14, 20 * scale)) + "px"
  }
  function message(text, style = "") {
    status.textContent = text
    status.className = style
    input.setAttribute("aria-invalid", style === "error")
  }
  async function check(name, revision) {
    const looking = setTimeout(() => { if (revision === generation) message("Looking") },150)
    try {
      const response = await fetch("/api/handles/check?name=" + encodeURIComponent(name), {signal: AbortSignal.timeout(4000)})
      if (!response.ok) throw Error()
      const result = await response.json()
      if (revision !== generation) return
      if (typeof result.available !== "boolean") return message("Check availability at the registry.")
      if (result.available) message("Nobody has it. It suits you.", "success")
      else {
        taken = name
        message(result.reason || "That name is taken. Try another.", "error")
      }
    } catch {
      if (revision === generation) message("Cannot check right now.")
    } finally { clearTimeout(looking) }
  }
  function request(name) {
    if (current !== name) {
      current = name
      checking = check(name, generation)
    }
    return checking
  }
  input.oninput = () => {
    clearTimeout(timeout)
    generation++
    current = taken = ""
    input.value = input.value.toLowerCase().replace(/^@/, "")
    const name = input.value
    previewHandle(name)
    fit()
    if (!name) return message("Free, and your pictures stay with you.")
    if (name.length < 3) return message("At least 3 characters.", "error")
    if (!valid(name)) return message("Use letters, digits, underscores or internal hyphens.", "error")
    message("Checking availability…")
    timeout = setTimeout(() => request(name), 220)
  }
  byId("claim").onsubmit = async event => {
    event.preventDefault()
    const name = input.value
    if (!valid(name)) return input.focus()
    const revision = generation
    clearTimeout(timeout)
    await request(name)
    if (revision !== generation || input.value !== name || taken === name) return input.focus()
    try { sessionStorage.setItem("pour-pending", name) } catch {}
    location.assign("/claim/?handle=" + encodeURIComponent(name))
  }
  new ResizeObserver(fit).observe(address.parentElement)
  document.fonts.ready.then(fit)
  input.oninput()
}

function linearRGB(hex) {
  return hex.slice(1).match(/../g).map(pair => {
    const c = parseInt(pair, 16) / 255
    return c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4
  })
}

function oklab(hex) {
  const [r, g, b] = linearRGB(hex)
  const l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b)
  const m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b)
  const s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b)
  return [
    .2104542553 * l + .793617785 * m - .0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + .4505937099 * s,
    .0259040371 * l + .7827717662 * m - .808675766 * s
  ]
}

function distance(a, b) {
  return Math.hypot(...a.map((value, i) => value - b[i]))
}

function nearestColors(items, hex) {
  const target = oklab(hex)
  return items.map(item => {
    const scores = item.labs.map(lab => distance(target, lab))
    const score = Math.min(...scores)
    return {item, score, hex:item.colors[scores.indexOf(score)]}
  }).sort((a,b) => a.score - b.score)
}

const repeat = (count, draw) => Array.from({ length: count }, (_, i) => draw(i)).join("")
const radians = i => i * Math.PI / 180
function print(height, paper, artwork, grain = .24) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="540" height="${height}" viewBox="0 0 540 ${height}">
    <filter id="noise"><feTurbulence type="fractalNoise" baseFrequency=".64" numOctaves="3" stitchTiles="stitch"/></filter>
    <rect width="100%" height="100%" fill="${paper}"/>
    ${artwork}
    <rect width="100%" height="100%" filter="url(#noise)" opacity="${grain}" style="mix-blend-mode:overlay"/>
  </svg>`
  return "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg)
}

function mountain() {
  return repeat(8, i => {
    const y = 157 + 36 * i
    const points = repeat(271, j => {
      const x = j * 2
      const h = 29 * Math.sin(x / 104 + i * 2) + 18 * Math.cos(x / 66 + i * 1.5) + 5 * Math.cos(x / 11 + i) + 2 * Math.cos(j * .61) + 2 * Math.sin(j * i * 2.1)
      return x + "," + (y + h).toFixed(1) + " "
    })
    return `<polygon points="0,430 ${points} 540,430" fill="#0e2421" opacity="${.1 + i * .07}"/>`
  })
}

function collection() {
  return [
    ["Poppy study", ["#e93716","#921712","#ece8d9","#1b2216"], print(655, "#ece8d9", `
      <radialGradient id="ink" cy="1" r="1"><stop stop-color="#1c100b"/><stop offset=".25" stop-color="#8a1510"/><stop offset=".65" stop-color="#ea2b0f"/><stop offset="1" stop-color="#ff5120"/></radialGradient>
      <path d="M288 280Q420 388 276 683" stroke="#223122" fill="none" stroke-width="10"/>
      <path d="M337 523Q387 461 395 451L395 472L444 421L433 470L478 446Q454 497 337 535" fill="#263622"/>
      <g transform="translate(274 266) rotate(-23) scale(1 .94)">
      ${repeat(9,i => `<g transform="rotate(${i*41}) scale(${1 - i*.018} ${1 + .14 * Math.sin(i*2.3) - i*.023})">
        <path d="M-6 8C-43-1-129-89-140-148S-107-215-90-217Q-69-246-47-238Q-14-263 12-243Q34-254 67-224C147-228 164-167 118-114Q74-40-6 8" fill="url(#ink)"/>
        ${repeat(38,j=>`<path d="M0 0Q${j*5-95} -118 ${j*6-113} ${-174-43*Math.sin(j*.084)}" fill="none" stroke="#8d1006" opacity=".25" stroke-width="1.1"/>`)}
      </g>`)}
      ${repeat(86,i=>`<g transform="rotate(${i*137.5})"><path d="M0 0L3 -${44+i%21}" stroke="#20170a" stroke-width="2"/><ellipse cy="-${44+i%21}" rx="4" ry="7" fill="#21170e"/></g>`)}
      <circle r="32" fill="#889047"/>${repeat(15,i=>`<path transform="rotate(${24*i})" d="M0 0L-4 -29L5-24Z" fill="#2e2f18"/>`)}</g>`,.6)],
    ["The far side", ["#d2d3c2","#778977","#233f38","#f36a38"], print(410, "#d2d3c2", `
      <linearGradient id="sky" x2="0" y2="1"><stop stop-color="#799ba2"/><stop offset=".51" stop-color="#efe3bf"/></linearGradient>
      <rect width="540" height="410" fill="url(#sky)"/>
      <circle cx="349" cy="116" r="45" fill="#f36a38"/>
      ${mountain()}
      <path d="M96 110q6-2 10 4q5-7 12-6M129 88q4-1 7 3q5-6 9-5M150 107q4-1 6 2q6-4 8-4" stroke="#273932" fill="none" stroke-width="2"/>`,.55)],
    ["Forma, issue 08", ["#183bd0","#f2efd8","#0d2471"], print(720, "#183bd0", `
      <g fill="#f2efd8"><text x="22" y="142" font-family="Times,serif" letter-spacing="-14" font-size="182">Forma</text>
      <g font-size="14" font-family="Arial,sans-serif"><text x="32" y="178">Objects in motion</text><text x="400" y="178">Vol. 08 — 26</text></g></g>
      <g fill="none" stroke="#f2efd8" stroke-width="3.8" transform="translate(270 444) rotate(-33)">
      ${repeat(68,i=>`<ellipse cx="${125*Math.cos(i/67*Math.PI)}" cy="${60*Math.sin(i/67*Math.PI*2)}" rx="${124-i*.59}" ry="${168-i*.46}" transform="rotate(${i*1.9} ${125*Math.cos(i/67*Math.PI)} 0)"/>`)}
      </g>`,.38)],
    ["Atrium", ["#211d19","#898078","#d3cdc3","#f2efe6"], print(510, "#d3cdc3", `
      <linearGradient id="wall"><stop stop-color="#8a827b"/><stop offset="1" stop-color="#e7dfce"/></linearGradient>
      <linearGradient id="shade" x2="0" y2="1"><stop stop-color="#1a1917"/><stop offset="1" stop-color="#666056"/></linearGradient>
      <path d="M0 0H540V510H0Z" fill="url(#wall)"/><path d="M0 0H359L0 410Z" fill="#f4f0e8"/>
      <path d="M274 510V201A105 105 0 0 1 484 201V510" fill="url(#shade)"/>
      <path d="M324 510V204Q324 115 405 99A105 105 0 0 0 274 201V510" fill="#736c65"/>
      <path d="M324 350L484 158V510H324Z" fill="#ada899"/>
      ${repeat(10,i=>`<g transform="translate(${245-i*31} ${312+i*22})"><path d="M0 0H341L312 9H-30Z" fill="#eee9de"/><path d="M-30 9H312V25H-30Z" fill="url(#wall)"/></g>`)}
      <path d="M-5 205L232 510H0Z" fill="#282622" opacity=".61"/>`,.56)],
    ["Orbit in bloom", ["#171815","#bdcf67","#839139"], print(664, "#171815", `
      <linearGradient id="leaf" x2="1" y2=".18"><stop stop-color="#1f2c11"/><stop offset=".52" stop-color="#839139"/><stop offset="1" stop-color="#e2ee84"/></linearGradient>
      <g transform="translate(263 328) scale(1.13)">${repeat(90, i=>`<path transform="rotate(${i*137.508}) scale(${1.14-i*.012})" fill="url(#leaf)" d="M0 4Q-112-88 10-257Q59-131 0 4"/>`)}</g>`,.55)],
    ["Counterform", ["#f6a3b9","#321e20"], print(404, "#f6a3b9", `<text x="-37" y="377" font-family="Times,serif" font-size="603" letter-spacing="-50" fill="#321e20">g&amp;</text>`)],
    ["After hours", ["#ff561e","#1c1815","#ffc14a"], print(645, "#ff561e", `
      <g fill="#1c1815" font-family="Helvetica,Arial,sans-serif" font-weight="bold">
      <text x="21" y="94" font-size="99" letter-spacing="-7">After hours</text><text x="26" y="139" font-size="32" letter-spacing="-1">Jazz in the garden</text>
      ${repeat(18,i=>`<ellipse cx="270" cy="390" rx="${248-12*i}" ry="${29-i}" transform="rotate(${i*10+4} 270 390)"/>`)}</g><circle cx="270" cy="390" r="42" fill="#ffc14a"/>`)],
    ["Still water", ["#a4badc","#46568c","#faf2df"], print(412, "#a4badc", `
      <circle cx="270" cy="166" r="103" fill="#faf2df"/>
      <path d="M0 204H540V412H0Z" fill="#46568c"/>${repeat(49,i=>`<ellipse cx="${270+Math.sin(i*16)*i}" cy="${204+i*4.45}" rx="${95-i*1.7+Math.sin(i*4)*20}" ry="1.5" fill="#faf2df"/>`)}`,.55)],
    ["Peeling citrus", ["#fbba29","#224a34","#f0ead4"], print(550, "#f0ead4", `
      <radialGradient id="peel" cx=".28" cy=".26" r=".8"><stop stop-color="#ffe883"/><stop offset=".85" stop-color="#fbab13"/><stop offset="1" stop-color="#ce530d"/></radialGradient>
      <path d="M254 200Q391 21 524 91Q410 203 254 200M254 200Q82 21 18 99Q139 237 254 200" fill="#224a34"/>
      <path d="M264 212L239 104" stroke="#254632" stroke-width="10"/>
      <ellipse cx="260" cy="329" rx="172" ry="151" fill="url(#peel)"/><path d="M262 203l-27-4 17-6-6-13 18 7 19-3-9 12 12 9z" fill="#274126"/>`,.72)],
    ["Offset", ["#422755","#ae96d8","#f1bad2"], print(440, "#ae96d8", `
      ${repeat(40,i=>`<path d="M-4 ${-140+15*i}Q180 ${400+i*6} 319 ${148+i*6}T600 ${120+i*12}" fill="none" stroke="${i%2?"#f1bad2":"#422755"}" stroke-width="8"/>`)}`)]
  ].map(([title, colors, src], index) => ({ title, colors, src, index, height: [655,410,720,510,664,404,645,412,550,440][index], labs: colors.map(oklab) }))
}

function button(id, label, action) {
  const node = document.createElement("button")
  node.id = id
  node.type = "button"
  node.setAttribute("aria-label", label)
  node.onclick = action
  return node
}

function swatch(id, hex, action) {
  const node = button(id, hex ? "Find colors near " + hex : "All colors", action)
  node.className = "swatch"
  node.style.setProperty("--color", hex || "transparent")
  node.title = node.getAttribute("aria-label")
  if (!hex) node.textContent = "All"
  return node
}

function flow(items) {
  const strip = byId("flow-strip")
  const steps = byId("steps")
  const art = i => `<img alt="" src="${items[i].src}">`
  const screens = [
    ["Welcome", "Tap", "Start with a print from the permanent collection.", `
      ${art(0)}<span class="headline">Art for<br>every day.</span>
      <span class="next">Get started</span>`],
    ["Interests", "Select", "Choose a subject to shape the first selection.", `
      <span class="headline">What catches<br>your eye?</span>
      <span class="subject">${art(1)}Landscapes</span>
      <span class="subject chosen">${art(4)}Botanicals</span>
      <span class="subject">${art(2)}Typography</span>
      <span class="next">Continue</span>`],
    ["Discovery", "Swipe", "Browse the botanical prints one work at a time.", `
      <span class="headline">For you</span>
      ${art(4)}<span>Orbit in bloom<br><small>Botanical prints · 01 / 12</small></span>
      <span class="next">View print</span>`],
    ["First save", "Tap", "Save a favorite without leaving the print.", `
      ${art(8)}<span class="headline">Peeling<br>citrus</span>
      <span>From the botanical collection</span>
      <span class="next">Save to my gallery</span>`],
    ["Your gallery", "Open", "Return to the saved work beside related prints.", `
      <span class="headline">My gallery</span>
      ${art(8)}<span>More like this</span>
      <span class="related">${art(0)}${art(4)}${art(1)}</span>
      <span class="next">Explore collection</span>`]
  ]
  let current = 0
  function select(index) {
    current = Math.max(0, Math.min(screens.length - 1, index))
    const [title, interaction, caption] = screens[current]
    byId("step-title").textContent = title
    byId("step-interaction").textContent = interaction
    byId("step-caption").textContent = caption
    for (const group of [steps, strip]) {
      Array.from(group.children).forEach((node, i) => {
        node.setAttribute("aria-pressed", i === current)
        node.tabIndex = i === current ? 0 : -1
      })
      if (group.contains(document.activeElement)) group.children[current].focus({preventScroll:true})
    }
    const frame = strip.children[current]
    if (frame.offsetLeft < strip.scrollLeft || frame.offsetLeft + frame.offsetWidth > strip.scrollLeft + strip.clientWidth) {
      strip.scrollLeft = frame.offsetLeft
    }
  }
  screens.forEach(([title, , , content], i) => {
    const label = (i + 1) + ". " + title
    const jump = button("step-" + i, label, () => select(i))
    jump.textContent = "0" + (i + 1)
    jump.setAttribute("aria-controls", "screen-" + i)
    steps.append(jump)
    const frame = button("screen-" + i, label, () => select(i))
    frame.className = "step"
    frame.innerHTML = `<span class="screen"><span class="museum">Museo</span>${content}</span>
      <span class="step-label">0${i + 1}　${title}</span>`
    strip.append(frame)
  })
  byId("flow-demo").addEventListener("keydown", event => {
    if (event.altKey || event.ctrlKey || event.metaKey) return
    const offset = {ArrowLeft:-1, ArrowRight:1}[event.key]
    if (!offset) return
    event.preventDefault()
    select(current + offset)
  })
  new ResizeObserver(() => { if (strip.clientWidth) select(current) }).observe(strip)
  select(0)
}

function luminance(hex) {
  const [r,g,b] = linearRGB(hex)
  return .2126 * r + .7152 * g + .0722 * b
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

function simulatedHex([r,g,b], matrix) {
  return "#" + [0,3,6].map(i => {
    const v = Math.max(0, Math.min(1, matrix[i]*r + matrix[i+1]*g + matrix[i+2]*b))
    const value = v <= .0031308 ? 12.92*v : 1.055*v ** (1/2.4) - .055
    return Math.round(value*255).toString(16).padStart(2, "0")
  }).join("")
}

function inspectColor(hex) {
  const [l,a,b] = oklab(hex)
  const c = Math.hypot(a,b)
  const h = c < .000001 ? 0 : (Math.atan2(b,a) * 180 / Math.PI + 360) % 360
  const light = luminance(hex)
  function contrast(background) {
    const base = luminance(background)
    const ratio = (Math.max(light,base) + .05) / (Math.min(light,base) + .05)
    const grade = ratio >= 7 ? "AAA" : ratio >= 4.5 ? "AA" : ratio >= 3 ? "AA Large" : "Low"
    return `<td title="${background}">${ratio.toFixed(2)}:1 <span>${grade}</span></td>`
  }
  const rgb = linearRGB(hex)
  const simulations = Object.entries(machado).map(([name, matrix]) => {
    const color = simulatedHex(rgb, matrix)
    return `<div><dt>${name}</dt><dd style="--color:${color}"><code>${color}</code></dd></div>`
  })
  byId("color-report").innerHTML = `
    <div class="color-value" style="--color:${hex}">
      <code>${hex}</code>
      <dl aria-label="OkLCh">
        <div><dt>L</dt><dd>${(l * 100).toFixed(1)}%</dd></div>
        <div><dt>C</dt><dd>${c.toFixed(3)}</dd></div>
        <div><dt>H</dt><dd>${h.toFixed(1)}°</dd></div>
      </dl>
    </div>
    <table>
      <thead><tr><th>WCAG 2.1</th><th>Paper</th><th>Obsidian</th></tr></thead>
      <tbody>
        <tr><th scope="row">Matrix</th>${contrast("#F5F4F1")}${contrast("#181817")}</tr>
        <tr><th scope="row"><code>pour color</code></th>${contrast("#F7F6F3")}${contrast("#0B0B0C")}</tr>
      </tbody>
    </table>
    <dl class="simulations" aria-label="Color vision simulations">${simulations.join("")}</dl>`
  byId("copy-color-command").querySelector("code").textContent = `pour color "${hex}"`
}

function specimen(item, selected, copy, filter) {
  const column = document.createElement("figure")
  const sample = button("specimen-" + item.index, "", activate)
  sample.className = "sample"
  sample.setAttribute("aria-controls", "color-inspector")
  sample.setAttribute("aria-pressed", "false")
  sample.setAttribute("aria-keyshortcuts", "ArrowLeft ArrowRight")
  sample.append(picture(item))
  const pick = document.createElement("figcaption")
  const title = document.createElement("span")
  title.textContent = item.title
  pick.append(title)
  const chip = button("copy-" + item.index, "", () => copy(chip.querySelector("code")))
  chip.className = "copy-hex"
  const apply = button("filter-" + item.index, "", () => filter(selected))
  apply.textContent = "Filter canvas"
  apply.className = "filter-canvas"
  function activate() {
    for (const node of byId("specimens").querySelectorAll(".sample")) {
      node.setAttribute("aria-pressed", node === sample)
    }
    inspectColor(selected)
  }
  function choose(hex) {
    selected = hex
    sample.style.setProperty("--color", hex)
    sample.setAttribute("aria-label", "Inspect " + item.title + " " + hex)
    chip.setAttribute("aria-label", "Copy " + hex)
    chip.innerHTML = `<code><span class="sr-only">#</span>${hex.slice(1)}</code><span>Copy</span>`
    apply.setAttribute("aria-label", "Filter canvas by " + hex)
    for (const dot of pick.querySelectorAll("button")) dot.setAttribute("aria-pressed", dot.value === hex)
  }
  for (const hex of item.colors) {
    const dot = button("pick-" + item.index + "-" + hex.slice(1), "Inspect " + hex, () => {
      choose(hex)
      activate()
    })
    dot.setAttribute("aria-controls", "color-inspector")
    dot.style.setProperty("--color", hex)
    dot.value = hex
    pick.append(dot)
  }
  choose(selected)
  column.append(sample, chip, pick, apply)
  return column
}

function showcaseSurfaces() {
  const surfaces = document.querySelectorAll("#discover .surface button")
  let selected
  function setSurface(theme) {
    for (const card of [byId("taste-card"), byId("portfolio-card")]) card.dataset.theme = theme
    for (const surface of surfaces) surface.setAttribute("aria-pressed", surface.value === theme)
  }
  for (const surface of surfaces) surface.onclick = () => {
    selected = surface.value
    setSurface(selected)
  }
  dark.addEventListener("change", () => { if (!selected) setSurface(dark.matches ? "dark" : "light") })
  setSurface(document.documentElement.dataset.theme)
}

function portfolio(copy) {
  const boards = [
    ["Material studies", 3, ["kiln-signal.webp", "reed-panel.svg", "silver-gel.svg"], ["862519", "5a6864", "e14c2f", "899883", "bac3c6"]],
    ["Objects in color", 4, ["blue-hour.webp", "clay-study.webp", "paper-weight.webp"], ["284ad3", "974331", "cc593f", "809cf8", "e1c5a0"]],
    ["Design systems", 4, ["masonry-card.webp", "command-bar.webp", "typography-scale.webp"], ["202224", "777f79", "d1d3cc", "d6ee6d", "f2f1ef"]],
    ["First impressions", 5, ["welcome.webp", "handle-claim.webp", "theme-pick.webp", "import-saves.webp", "ready.webp"], ["253b32", "57665c", "908b77", "c8c7b7", "f3f1e7"]]
  ]
  const total = boards.reduce((sum, [, saves]) => sum + saves, 0)
  document.querySelector(".portfolio-count").textContent = total + " saves · " + boards.length + " boards"
  for (const [title, saves, files, palette] of boards) {
    const board = document.createElement("figure")
    board.innerHTML = `
      <div class="portfolio-mosaic">${files.map(file => `<img alt="" src="/portfolio/${file}">`).join("")}</div>
      <figcaption>
        <div class="portfolio-caption"><h3>${title}</h3><span>${saves} saves</span></div>
        <div class="portfolio-bar" role="img" aria-label="OkLab palette of ${palette.join(", ")}">
          ${palette.map(hex => `<i style="background-color:#${hex}"></i>`).join("")}
        </div>
      </figcaption>`
    byId("portfolio-boards").append(board)
  }
  for (const hex of ["1d2325", "284cd7", "6d6159", "d25439", "8e927d", "e8e5db"]) {
    const code = document.createElement("code")
    code.innerHTML = `<span class="sr-only">#</span>${hex}`
    const chip = button("portfolio-copy-" + hex, "Copy #" + hex, () => copy(code))
    chip.style.setProperty("--color", "#" + hex)
    chip.append(code)
    byId("portfolio-palette").append(chip)
  }
}

function tasteCard(copy) {
  const palette = ["#1F2527", "#284CD7", "#CC5F45", "#898C7D", "#D2CAB2", "#F2F0E9"]
  for (const [index, hex] of palette.entries()) {
    const code = document.createElement("code")
    code.textContent = hex
    const chip = button("taste-copy-" + hex.slice(1), "Copy " + hex, () => copy(code))
    chip.style.backgroundColor = hex
    chip.style.color = luminance(hex) > .179 ? "#161513" : "#F7F6F3"
    chip.textContent = String(index + 1).padStart(2, "0")
    chip.append(code)
    byId("taste-palette").append(chip)
  }

  function column(name, entries, bars = false) {
    const section = document.createElement("section")
    const title = document.createElement("h3")
    title.textContent = name
    const list = document.createElement("dl")
    for (const [label, count] of Object.entries(entries)) {
      const term = document.createElement("dt")
      const value = document.createElement("dd")
      term.textContent = label
      value.textContent = count + (bars ? "%" : "")
      if (bars) {
        const track = document.createElement("span")
        track.style.setProperty("--share", count + "%")
        value.prepend(track)
      }
      list.append(term, value)
    }
    section.append(title, list)
    byId("taste-stats").append(section)
  }
  column("Mood", {Warm:26, Cool:12, Dark:10, Light:34, Vivid:14, Muted:4}, true)
  column("Library", {Saves:250, Boards:12, Flows:8, Notes:42, "Style guides":6, Snapshots:3})
  column("Top tags", {materials:62, print:51, ceramics:38, lettering:27, editorial:24, interiors:16})
  column("Sources", {"artic.edu":54, "metmuseum.org":38, "vam.ac.uk":28, "moma.org":24, "cooperhewitt.org":17})
}

function movePin(node, item) {
  let start
  const move = (x, y) => {
    const parent = node.parentElement
    node.style.left = Math.max(0, Math.min(parent.clientWidth - node.offsetWidth, x)) / parent.clientWidth * 100 + "%"
    node.style.top = Math.max(0, Math.min(parent.clientHeight - node.offsetHeight, y)) / parent.clientHeight * 100 + "%"
    item.position = [node.style.left, node.style.top]
    parent.querySelector(".front")?.classList.remove("front")
    node.classList.add("front")
  }
  node.onpointerdown = event => {
    if (event.button !== 0) return
    start = [event.clientX, event.clientY, node.offsetLeft, node.offsetTop]
    node.setPointerCapture(event.pointerId)
  }
  node.onpointermove = event => {
    if (!start || !node.hasPointerCapture(event.pointerId)) return
    const dx = event.clientX - start[0], dy = event.clientY - start[1]
    if (Math.hypot(dx, dy) < 4) return
    node.dataset.moved = "true"
    move(start[2] + dx, start[3] + dy)
  }
  node.onlostpointercapture = () => start = null
  node.onkeydown = event => {
    const step = event.shiftKey ? 40 : 10
    const offset = { ArrowUp: [0,-step], ArrowDown: [0,step], ArrowLeft: [-step,0], ArrowRight: [step,0] }[event.key]
    if (!offset) return
    event.preventDefault()
    move(node.offsetLeft + offset[0], node.offsetTop + offset[1])
  }
}

function picture(item) {
  const img = new Image(540, item.height)
  img.alt = item.title
  img.src = item.src
  img.draggable = false
  img.decoding = "async"
  return img
}

function spatialWall(gallery, items, tileFor) {
  const positions = [
    [24, 120, 432, "hero"], [480, 16, 370, "wide"], [874, 61, 240, "portrait"],
    [-255, 188, 255, "compact"], [874, 406, 240, "portrait"], [480, 321, 236, "compact"],
    [1140, 98, 212, "portrait"], [480, 521, 370, "wide"], [182, 668, 256, "compact"],
    [1140, 377, 298, "wide"]
  ]
  const cards = items.map((item, i) => {
    const [x, y, w, shape] = positions[i]
    return { item, shape, x, y, w, h: w * item.height / 540 }
  })
  const stage = document.createElement("div")
  stage.className = "wall-stage"
  const mounted = new Map()
  const reduceMotion = matchMedia("(prefers-reduced-motion: reduce)")
  const zoom = byId("zoom-reset")
  const minus = byId("zoom-out")
  const plus = byId("zoom-in")
  const min = .5, max = 1.6
  const clamp = (value, low, high) => Math.max(low, Math.min(high, value))
  let visible = cards, bounds, width, height, base, filtered
  let current, target, frame, lastTick, gesture

  function constrain(camera) {
    if (!bounds) return
    const scale = base * camera.zoom
    for (const [axis, span, low, high] of [
      ["x", width, bounds.left, bounds.right], ["y", height, bounds.top, bounds.bottom]
    ]) {
      const inset = Math.min(span * .32 / scale, (high - low) / 2)
      camera[axis] = clamp(camera[axis], low + inset, high - inset)
    }
  }

  function draw(time) {
    frame = 0
    if (stage.parentNode !== gallery) return
    const elapsed = lastTick ? time - lastTick : 16
    lastTick = time
    const ease = reduceMotion.matches || gesture ? 1 : 1 - Math.exp(-elapsed / 47)
    let moving = false
    for (const axis of ["x", "y", "zoom"]) {
      const delta = target[axis] - current[axis]
      if (Math.abs(delta) < (axis === "zoom" ? .001 : .16)) current[axis] = target[axis]
      else {
        current[axis] += delta * ease
        moving = true
      }
    }
    const scale = current.zoom * base
    const x = width / 2 - current.x * scale
    const y = height / 2 - current.y * scale
    stage.style.transform = `translate3d(${x}px, ${y}px, 0) scale(${scale})`
    const intersects = (card, margin) => {
      const left = x + card.x * scale
      const top = y + card.y * scale
      return left < width + margin && top < height + margin &&
        left + card.w * scale > -margin && top + card.h * scale > -margin
    }
    for (const [card, tile] of mounted) {
      if (visible.includes(card) && intersects(card, 64)) continue
      if (document.activeElement === tile) gallery.focus({preventScroll: true})
      tile.remove()
      mounted.delete(card)
    }
    let next = null
    for (let i = visible.length - 1; i >= 0; i--) {
      const card = visible[i]
      if (!intersects(card, 64)) continue
      let tile = mounted.get(card)
      if (!tile) {
        tile = tileFor(card.item)
        tile.classList.add("wall-card")
        tile.dataset.shape = card.shape
        tile.style.left = card.x + "px"
        tile.style.top = card.y + "px"
        tile.style.width = card.w + "px"
        stage.insertBefore(tile, next)
        mounted.set(card, tile)
      }
      const onScreen = intersects(card, -6)
      if (!onScreen && document.activeElement === tile) gallery.focus({preventScroll: true})
      tile.tabIndex = onScreen ? 0 : -1
      next = tile
    }
    if (moving && ease !== 1) schedule()
    else lastTick = 0
  }

  function schedule() {
    if (!frame) frame = requestAnimationFrame(draw)
  }

  function controls() {
    const percent = Math.round(target.zoom * 100) + "%"
    zoom.textContent = percent
    zoom.setAttribute("aria-label", "Reset view, " + percent)
    minus.setAttribute("aria-disabled", target.zoom === min)
    plus.setAttribute("aria-disabled", target.zoom === max)
  }

  function home() {
    if (filtered && bounds) {
      const w = bounds.right - bounds.left
      const h = bounds.bottom - bounds.top
      const fit = Math.min((width - 40) / w, (height - 40) / h) / base
      if (fit < min) {
        const nearest = visible[0]
        return { x: nearest.x + nearest.w / 2, y: nearest.y + nearest.h / 2, zoom: min }
      }
      return {
        x: (bounds.left + bounds.right) / 2,
        y: (bounds.top + bounds.bottom) / 2,
        zoom: Math.min(fit, 1)
      }
    }
    return { x: clamp(225 + (width - 328) * .39, 216, 598), y: 296, zoom: 1 }
  }

  function measure() {
    width = gallery.clientWidth
    height = gallery.clientHeight
    base = clamp(width / 1060, .64, 1.1)
  }

  function show(matches, color) {
    filtered = Boolean(color)
    visible = matches.map(item => cards[item.index])
    bounds = visible.length ? {
      left: Math.min(...visible.map(card => card.x)),
      top: Math.min(...visible.map(card => card.y)),
      right: Math.max(...visible.map(card => card.x + card.w)),
      bottom: Math.max(...visible.map(card => card.y + card.h))
    } : null
    if (stage.parentNode !== gallery) gallery.replaceChildren(stage)
    measure()
    target = home()
    current = {...target}
    controls()
    cancelAnimationFrame(frame)
    draw(performance.now())
  }

  function zoomTo(level, offsetX = 0, offsetY = 0) {
    const next = clamp(level, min, max)
    if (next === target.zoom) return false
    const shift = (1 / target.zoom - 1 / next) / base
    target.x += offsetX * shift
    target.y += offsetY * shift
    target.zoom = next
    constrain(target)
    controls()
    schedule()
    return true
  }

  function reset() {
    target = home()
    controls()
    schedule()
  }

  minus.onclick = () => zoomTo(target.zoom / 1.2)
  plus.onclick = () => zoomTo(target.zoom * 1.2)
  zoom.onclick = reset
  new ResizeObserver(() => {
    if (stage.parentNode !== gallery || !gallery.clientWidth || gallery.clientWidth === width && gallery.clientHeight === height) return
    const atHome = Math.abs(target.x - home().x) < .01 && Math.abs(target.y - home().y) < .01 && target.zoom === home().zoom
    measure()
    if (atHome) {
      target = home()
      current = {...target}
      controls()
    } else constrain(target)
    schedule()
  }).observe(gallery)

  gallery.addEventListener("wheel", event => {
    if (stage.parentNode !== gallery || gesture) return
    const rect = gallery.getBoundingClientRect()
    const delta = event.deltaY * [1, 16, height][event.deltaMode]
    if (zoomTo(target.zoom * Math.exp(-Math.sign(delta) * Math.min(Math.abs(delta), 180) * .0025),
      event.clientX - rect.left - width / 2, event.clientY - rect.top - height / 2)) {
      event.preventDefault()
    }
  }, {passive: false})

  gallery.addEventListener("pointerdown", event => {
    if (stage.parentNode !== gallery || event.button !== 0 || !event.isPrimary) return
    target = {...current}
    controls()
    gesture = { id: event.pointerId, x: event.clientX, y: event.clientY, origin: {...current}, moved: false }
  })
  gallery.addEventListener("pointermove", event => {
    if (gesture?.id !== event.pointerId) return
    if (event.pointerType === "mouse" && event.buttons === 0) {
      endDrag(event)
      return
    }
    const dx = event.clientX - gesture.x
    const dy = event.clientY - gesture.y
    if (!gesture.moved) {
      if (Math.hypot(dx, dy) < 5) return
      gesture.moved = true
      gallery.setPointerCapture(event.pointerId)
      gallery.classList.add("panning")
    }
    const scale = base * gesture.origin.zoom
    target.x = gesture.origin.x - dx / scale
    target.y = gesture.origin.y - dy / scale
    constrain(target)
    current = {...target}
    schedule()
  })
  function endDrag(event) {
    if (gesture?.id !== event.pointerId) return
    gesture = null
    gallery.classList.remove("panning")
  }
  for (const type of ["pointerup", "pointercancel"]) gallery.addEventListener(type, endDrag)
  gallery.addEventListener("lostpointercapture", event => { if (event.target === gallery) endDrag(event) })
  gallery.addEventListener("pointerleave", event => { if (gesture && !gesture.moved) endDrag(event) })
  gallery.addEventListener("keydown", event => {
    if (stage.parentNode !== gallery || event.ctrlKey || event.metaKey || event.altKey) return
    const offset = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[event.key]
    if (offset) {
      const step = (event.shiftKey ? 192 : 96) / (base * target.zoom)
      target.x += offset[0] * step
      target.y += offset[1] * step
      constrain(target)
      schedule()
    } else if (event.key === "+" || event.key === "=") plus.click()
    else if (event.key === "-" || event.key === "−") minus.click()
    else if (event.key === "0") reset()
    else return
    event.preventDefault()
  })
  return show
}

function linearGrid(gallery, items, tileFor) {
  const count = Number(getComputedStyle(gallery).getPropertyValue("--grid-cols"))
  const columns = Array.from({length: count}, () => ({height: 0, rows: 0}))
  for (const item of items) {
    const column = columns.reduce((a, b) => b.height + .1 * b.rows < a.height + .1 * a.rows - .02 ? b : a)
    const tile = tileFor(item)
    tile.style.setProperty("--column", columns.indexOf(column))
    tile.style.setProperty("--row", column.rows++)
    tile.style.setProperty("--y", column.height)
    column.height += item.height / 540
    gallery.append(tile)
  }
  const filled = columns.filter(c => c.rows)
  if (filled.length) {
    gallery.style.height = "max(" + filled.map(c => `calc(${c.height} * var(--width) + ${c.rows - 1} * var(--gutter))`).join(", ") + ")"
  }
}

function demo(copy) {
  const items = collection()
  const gallery = byId("gallery")
  const colors = byId("colors")
  const dialog = byId("inspector")
  const showWall = spatialWall(gallery, items, item => tileFor(item, false))
  let view = "wall", filter = ""
  const modes = byId("modes")
  const sheet = byId("specimens")
  showcaseSurfaces()
  sheet.onkeydown = event => {
    if (event.altKey || event.ctrlKey || event.metaKey || !event.target.matches(".sample")) return
    const step = {ArrowLeft:-1, ArrowRight:1}[event.key]
    if (!step) return
    event.preventDefault()
    const samples = Array.from(sheet.querySelectorAll(".sample"))
    const next = samples[(samples.indexOf(event.target) + step + samples.length) % samples.length]
    next.click()
    next.focus({preventScroll:true})
  }
  function switchMode(active) {
    for (const mode of modes.children) {
      byId(mode.getAttribute("aria-controls")).hidden = mode !== active
      mode.setAttribute("aria-selected", mode === active)
      mode.tabIndex = mode === active ? 0 : -1
    }
    if (active === byId("tab-flows") && !byId("steps").children.length) flow(items)
    if (active === byId("tab-taste") && !byId("taste-palette").children.length) tasteCard(copy)
    if (active === byId("tab-portfolio") && !byId("portfolio-boards").children.length) portfolio(copy)
    if (active === byId("tab-specimen") && sheet.dataset.filter !== filter) {
      const samples = filter ? nearestColors(items, filter).slice(0,6) :
        [[0,0], [8,0], [4,1], [7,0], [2,0], [9,1]].map(([i,j]) => ({item:items[i], hex:items[i].colors[j]}))
      sheet.replaceChildren(...samples.map(({item, hex}) => specimen(item, hex, copy, filterCanvas)))
      sheet.querySelector(".sample").click()
      sheet.dataset.filter = filter
    }
    if (active === byId("tab-canvas") && view === "grid") render()
  }
  for (const mode of modes.children) mode.onclick = () => switchMode(mode)
  modes.onkeydown = event => {
    if (event.altKey || event.ctrlKey || event.metaKey) return
    const tabs = Array.from(modes.children)
    const index = tabs.indexOf(event.target)
    const next = {Home:0, End:tabs.length - 1, ArrowRight:index + 1, ArrowLeft:index - 1}[event.key]
    if (next == null) return
    event.preventDefault()
    const active = tabs[(next + tabs.length) % tabs.length]
    switchMode(active)
    active.focus()
  }
  function filterCanvas(hex) {
    filter = hex
    view = "wall"
    switchMode(byId("tab-canvas"))
    render()
    byId("discover").scrollIntoView()
    gallery.focus({preventScroll:true})
  }
  const filters = ["", "#ec4219", "#f8b32e", "#94a347", "#1841ce", "#af91cf", "#f4a8bc", "#231f1d", "#eae4d7"]
  function colorFilter(hex) {
    const node = swatch("color-" + (hex.slice(1) || "all"), hex, () => {
      filter = filter === hex ? "" : hex
      render()
    })
    node.dataset.color = hex
    return node
  }
  colors.append(...filters.map(colorFilter))
  let customColor
  byId("close").onclick = () => dialog.close()
  dialog.onclick = event => { if (event.target === dialog) dialog.close() }
  function inspect(item) {
    byId("title").textContent = item.title
    byId("art").replaceChildren(picture(item))
    byId("palette").replaceChildren(...item.colors.map(hex => swatch("detail-" + hex.slice(1), hex, () => {
      dialog.close()
      filter = hex
      render()
      gallery.focus({preventScroll:true})
    })))
    dialog.showModal()
  }
  function tileFor(item, pin) {
    const tile = button("save-" + item.index, item.title + (pin ? ". Drag or use arrow keys to move." : ""), event => {
      if (tile.dataset.moved && event.detail) return
      inspect(item)
    })
    tile.className = "tile"
    tile.append(picture(item))
    if (pin) {
      tile.addEventListener("pointerdown", () => delete tile.dataset.moved)
      movePin(tile, item)
    } else {
      const note = document.createElement("span")
      note.className = "note"
      note.textContent = item.title
      for (const color of item.colors) {
        const dot = document.createElement("i")
        dot.style.setProperty("--color", color)
        note.append(dot)
      }
      tile.append(note)
    }
    return tile
  }
  function render() {
    gallery.style.removeProperty("height")
    gallery.className = view
    gallery.tabIndex = view === "wall" ? 0 : -1
    gallery.setAttribute("aria-label", {wall:"Example wall", grid:"Example grid", pinboard:"Example pinboard"}[view])
    if (view === "wall") gallery.setAttribute("aria-describedby", "gallery-help")
    else gallery.removeAttribute("aria-describedby")
    customColor?.remove()
    if (!filters.includes(filter)) {
      customColor = colorFilter(filter)
      byId("color-all").after(customColor)
      colors.scrollLeft = 0
    }
    byId("zoom").hidden = byId("gallery-help").hidden = view !== "wall"
    for (const node of byId("views").children) node.setAttribute("aria-pressed", node.dataset.view === view)
    for (const node of colors.children) node.setAttribute("aria-pressed", node.dataset.color === filter)
    if (view !== "wall") gallery.replaceChildren()
    const visible = filter ? nearestColors(items, filter).filter(match => match.score <= .14).map(match => match.item) : items
    byId("gallery-feedback").textContent = filter ? `${visible.length} of ${items.length} pictures near ${filter}` : ""
    if (view === "wall") return showWall(visible, filter)
    if (view === "grid") return linearGrid(gallery, visible, item => tileFor(item, false))
    const positions = [[4,8,-7],[34,12,6],[74,5,5],[52,30,-7],[21,40,4],[5,64,-5],[74,60,-8],[42,72,6],[52,2,4],[29,68,-8]]
    visible.forEach((item, i) => {
      const tile = tileFor(item, true)
      const [x,y,tilt] = positions[i]
      tile.style.cssText = "left:" + x + "%;top:" + y + "%;rotate:" + tilt + "deg"
      if (item.position) [tile.style.left, tile.style.top] = item.position
      gallery.append(tile)
    })
  }
  for (const tab of byId("views").children) tab.onclick = () => {
    if (view === tab.dataset.view) return
    view = tab.dataset.view
    render()
  }
  for (const width of [600, 1200, 1680]) {
    matchMedia(`(min-width: ${width}px)`).addEventListener("change", () => { if (view === "grid" && !byId("canvas-demo").hidden) render() })
  }
  render()
}
