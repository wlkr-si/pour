const prints = [
  {
    key: "summit",
    title: "Shower Below the Summit",
    artist: "Hokusai",
    date: "c. 1830–33",
    image: "/portfolio/below-the-summit.webp",
  },
  {
    key: "snow",
    title: "Evening Snow",
    artist: "Hiroshige",
    date: "c. 1833–34",
    image: "/portfolio/kanbara.webp",
  },
  {
    key: "cranes",
    title: "Cranes on Snow-Covered Pine",
    artist: "Hokusai",
    date: "c. 1834",
    image: "/portfolio/cranes.webp",
  },
]
const get = (id) => document.getElementById(id)
const prototype = get("prototype")
const heading = get("step-title")
const content = get("content")
const actions = get("actions")
const historySteps = []
const fresh = () => ({
  step: "welcome",
  name: "",
  theme: "paper",
  selected: prints.map((p) => p.key),
  saved: [],
})
let state = fresh()
get("jump").onclick = () => {
  historySteps.push("welcome", "handle", "theme")
  render("import")
}
get("restart").onclick = () => {
  state = fresh()
  historySteps.length = 0
  render("welcome")
}
const pages = {
  welcome: ["A place for<br>what you notice.", "Collect the things you want to come back to."],
  handle: ["Make it<br>yours.", "Preview a nickname for this demo."],
  theme: ["Set the<br>mood.", "See the same prints on Paper and Night."],
  import: ["Bring your <br>saves.", "Choose sample prints for First finds."],
  ready: ["You’re ready<br>to collect.", "Open your library for the full prints."],
  library: ["First finds", ""],
}
const picture = (p) => '<img src="' + p.image + '" alt="' + p.title + '">'
const saved = () => prints.filter((p) => state.saved.includes(p.key))
const count = (n) => n + " save" + (n === 1 ? "" : "s")
function grid(items) {
  const layout =
    items.length === 1 ? "one" : items.length === 2 ? (items[1].key === "cranes" ? "two" : "stacked") : ""
  return `<span class="grid ${layout}">${items.map(picture).join("")}</span>`
}
function go(step) {
  historySteps.push(state.step)
  render(step)
}
get("back").onclick = () => {
  if (historySteps.length) render(historySteps.pop())
}
function primary(id, label, run, secondary) {
  actions.innerHTML = `<button id="${id}" data-key="${id}" class="next">${label}</button>
    <div class="under">${secondary || ""}</div>`
  get(id).onclick = run
}
function handle() {
  content.innerHTML = `<div class="name">
    <label for="handle">Sample handle</label>
    <div class="pair"><span>@</span><input type="text" id="handle" data-key="handle" placeholder="handle" maxlength="24" autocomplete="off" autocapitalize="none" spellcheck="false" aria-describedby="hint" enterkeyhint="next"></div>
    <span class="hint" id="hint" aria-live="polite"></span>
    <div class="preview"><span class="hint">Profile preview</span><div id="address"></div></div>
  </div>`
  const field = get("handle")
  field.value = state.name
  primary("continue", "Continue", () => go("theme"))
  field.oninput = () => {
    state.name = field.value
    const invalid = state.name !== "" && !/^[a-zA-Z0-9_-]{1,24}$/.test(state.name)
    field.setAttribute("aria-invalid", invalid)
    get("hint").classList.toggle("invalid", invalid)
    get("hint").textContent = invalid
      ? "Use letters, numbers, hyphens or underscores."
      : "Optional. Nothing is claimed or saved."
    get("address").textContent = "fieldnote.example/" + (invalid || !state.name ? "…" : state.name)
    get("continue").disabled = invalid
  }
  field.oninput()
  field.onkeydown = (e) => {
    if (e.key === "Enter" && !e.isComposing) get("continue").click()
  }
}
function theme() {
  const themes = ["Paper", "Night"].map(label => {
    const key = label.toLowerCase()
    return `<button id="${key}" data-key="${key}" class="choice">
      <span class="sample ${key}" aria-hidden="true">${grid(prints)}</span>
      <span class="theme-name">${label}</span>
    </button>`
  })
  content.innerHTML = `<div class="themes" role="group" aria-label="Theme">${themes.join("")}</div>`
  const choose = (t) => {
    prototype.dataset.theme = state.theme = t
    for (const key of ["paper", "night"]) get(key).setAttribute("aria-pressed", key === t)
  }
  for (const key of ["paper", "night"]) get(key).onclick = () => choose(key)
  choose(state.theme)
  primary("continue", "Continue", () => go("import"))
}
function pick() {
  const options = prints.map(p => `<button class="pick" id="pick-${p.key}" data-key="pick-${p.key}">
    <img src="${p.image}" alt="">
    <span>${p.title}<small>${p.artist} · ${p.date}</small></span>
    <span class="tick"><svg width="15" height="15" viewBox="0 0 16 16" aria-hidden="true"><path d="m3 8 3.5 3.5L13 4.7" stroke="currentColor" stroke-width="2" fill="none"/></svg></span>
  </button>`)
  content.innerHTML = `<div class="picks">${options.join("")}</div>`
  function finish(keys) {
    state.saved = [...keys]
    const source = historySteps.at(-1)
    if (source === "library" || source === "ready") render(historySteps.pop())
    else go("ready")
  }
  const returning = ["ready", "library"].includes(historySteps.at(-1))
  primary(
    "import",
    "Import saves",
    () => finish(state.selected),
    '<button id="skip" data-key="skip">' + (returning ? "Cancel" : "Skip for now") + "</button>",
  )
  get("skip").onclick = () => finish([])
  function refresh() {
    for (const p of prints) get("pick-" + p.key).setAttribute("aria-pressed", state.selected.includes(p.key))
    const n = state.selected.length
    get("import").disabled = !n
    get("import").textContent = n ? "Import " + count(n) : "Import saves"
  }
  for (const p of prints)
    get("pick-" + p.key).onclick = () => {
      state.selected = state.selected.includes(p.key)
        ? state.selected.filter((k) => k !== p.key)
        : [...state.selected, p.key]
      refresh()
    }
  refresh()
}
function board() {
  const items = saved()
  if (!items.length) get("intro").textContent = "A blank page for your first find."
  content.innerHTML = `<section class="board">
    <div class="board-top"><h3>First finds</h3><span class="count">${count(items.length)}</span></div>
    ${items.length ? grid(items) : get("blank").innerHTML}
  </section>`
  if (!items.length) get("add").onclick = () => go("import")
  primary("open", "Open my library", () => go("library"))
}
function library() {
  const items = saved()
  get("intro").textContent = (state.name ? "@" + state.name + " · " : "") + count(items.length)
  const figures = items.map(p => `<figure>${picture(p)}
    <figcaption>${p.title}<br><span>${p.artist} · ${p.date}</span></figcaption>
  </figure>`)
  content.innerHTML = `<div class="library">${figures.join("") || get("blank").innerHTML}</div>`
  if (!items.length) get("add").onclick = () => go("import")
}
function render(step, first = false) {
  state.step = step
  prototype.dataset.step = step
  prototype.dataset.theme = state.theme
  get("jump").hidden = step !== "welcome"
  get("restart").hidden = step === "welcome"
  const index = Object.keys(pages).indexOf(step) + 1
  const progress = get("progress")
  progress.innerHTML =
    index > 5
      ? ""
      : Array.from({ length: 5 }, (_, i) => '<i class="' + (i < index ? "past" : "") + '"></i>').join("")
  progress.style.visibility = index > 5 ? "hidden" : "visible"
  progress.setAttribute("aria-label", index > 5 ? "Library" : "Step " + index + " of 5")
  get("back").hidden = historySteps.length === 0
  heading.innerHTML = pages[step][0]
  get("intro").textContent = pages[step][1]
  actions.replaceChildren()
  if (step === "welcome") {
    content.innerHTML = get("cover").innerHTML
    primary("start", "Get started", () => go("handle"))
  } else ({ handle, theme, import: pick, ready: board, library })[step]()
  if (!first) {
    const bounds = prototype.getBoundingClientRect()
    const top = document.querySelector("header").offsetHeight
    if (bounds.top < top || bounds.bottom > innerHeight) {
      const target = bounds.height + top + 52 <= innerHeight ? prototype.parentElement : prototype
      target.scrollIntoView({ block: "start" })
    }
    heading.focus({ preventScroll: true })
    content.classList.remove("enter")
    void content.offsetWidth
    content.classList.add("enter")
  }
}
prototype.hidden = false
render("welcome", true)
