const slug = location.pathname.match(/^\/b\/([a-z0-9_-]+)(?:\/index\.html|\/)?$/)?.[1] || new URLSearchParams(location.search).get("board")
const pathFor = board => "/boards/" + encodeURIComponent(board.slug)
const boardLink = board => "/b/" + encodeURIComponent(board.slug) + "/"
const paletteFor = item => [...(item.palette || []), ...(item.styleguide?.colors || [])]
const boardColors = board => board.items.flatMap(paletteFor)
const boardRef = (board, item) => (handle || location.origin + "/b") + "/" + board.slug + (item ? "/" + item.id : "")
let handle, boards = [], nodeBoards = [], activeColor = "", activeSection = ""
function command(reference, into = "") {
  const local = !handle && reference.startsWith(location.origin + "/b/") && /^[a-zA-Z0-9_-]+(?:\/[a-zA-Z0-9_-]+)?$/.test(reference.slice(location.origin.length + 3))
  if (!local && !/^@[a-zA-Z0-9_-]+(?:\/[a-zA-Z0-9_-]+){0,2}$/.test(reference)) return notice("Invalid Pour reference")
  copy(into ? "pour repour " + reference + " --into " + into : "pour follow " + reference, "Pour command copied")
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
  const src = "/blobs/" + hash
  if (item.styleguide) {
    const tile = el("span", "specimen")
    tile.append(el("span", "sample", "Aa"), el("span", "meta", item.styleguide.fonts?.[0] || "Style guide"))
    const band = el("span", "band")
    for (const hex of colors(paletteFor(item)).slice(0, 8)) {
      const swatch = el("span")
      swatch.style.background = hex
      band.append(swatch)
    }
    tile.append(band)
    return tile
  }
  if (large && item.mime?.startsWith("video/")) {
    const movie = el("video")
    movie.controls = true
    movie.src = src
    return movie
  }
  const image = large ? pic(src, item.title) : pic("/thumbs/" + hash, item.title, src)
  if (item.width && item.height) image.style.aspectRatio = item.width + " / " + item.height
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
    const size = item.width && item.height ? item.width + " × " + item.height : ""
    const palette = paletteBar(colors(paletteFor(item)).slice(0, 5))
    for (const swatch of palette.children) swatch.textContent = swatch.title.slice(-6).toLowerCase()
    figure.append(media(item, true), title, el("p", "meta", size), palette)
    return figure
  })
  $("detail").classList.add("compare")
  $("detail").replaceChildren(bar, ...pair)
  $("inspector").scrollTop = 0
  back.focus()
}
function inspect(board, item, step) {
  const aside = el("aside")
  const note = item.kind === "note"
  const title = note && item.note?.startsWith(item.title) ? "Note" : item.title
  aside.append(el("p", "meta", board.title), el("h2", "", step?.screen_name || title || item.id))
  if (step) aside.append(el("p", "", [step.caption, step.interaction].filter(Boolean).join(" · ")))
  if (item.tags?.length) aside.append(el("p", "muted", item.tags.join(" · ")))
  aside.append(paletteBar(paletteFor(item)))
  if (item.styleguide) {
    for (const [name, tokens] of Object.entries(item.styleguide)) {
      if (!Array.isArray(tokens) || !tokens.length) continue
      aside.append(el("p", "meta", name.replaceAll("_", " ")), el("p", "", tokens.join(", ")))
    }
  }
  if (http(item.source_url)) aside.append(link(http(item.source_url), "Original source ↗"))
  const origin = item.source
  if (origin?.handle && origin.board_slug && http(origin.node_url)) aside.append(link(new URL(boardLink({slug:origin.board_slug}), origin.node_url), "From @" + origin.handle))
  aside.append(action("Repour", () => command(boardRef(board, item), "inbox"), "primary", "repour-item"))
  if (item.kind === "save" && !item.styleguide && board.items.some(other => other !== item && other.kind === "save" && !other.styleguide)) {
    aside.append(action("Compare", () => compare(board, item, step), "", "compare"))
  }
  if (note) aside.append(action("Copy quote", () => copy(item.note || item.title, "Quote copied"), "", "copy-quote"))
  $("detail").classList.remove("compare")
  $("detail").replaceChildren(media(item, true), aside)
  if (!$("inspector").open) $("inspector").showModal()
  $("inspector").scrollTop = 0
}
$("close").onclick = () => $("inspector").close()
$("inspector").onclose = () => {
  if (!$("inspector").open) $("detail").replaceChildren()
}
$("inspector").onclick = event => {
  if (event.target === $("inspector")) $("inspector").close()
}
function tile(board, item, step, index) {
  const button = action("", () => inspect(board, item, step), "tile", step ? "step-" + index + "-" + item.id : "save-" + item.id)
  const label = item.kind === "note" ? [item.note || item.title, item.author].filter(Boolean).join(" · ") : item.title
  button.setAttribute("aria-label", step?.screen_name || label || item.id)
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
function showFlow(board, flow) {
  const row = el("section", "flow")
  const strip = el("div", "strip")
  const steps = flow.steps.map(step => board.items.find(item => item.id === step.item_id))
  row.append(el("h2", "", flow.title), el("p", "meta", [flow.app_name, steps.length + " steps"].filter(Boolean).join(" · ")), strip)
  steps.forEach((item, i) => {
    if (item) strip.append(tile(board, item, flow.steps[i], i))
  })
  $("flows").append(row)
}
function boardCard({board, cover}) {
  const card = link(boardLink(board), "", "tile board")
  card.dataset.key = "board-" + board.slug
  const count = board.items.length
  const flows = board.flows?.length || 0
  card.append(cover ? media(cover) : el("span", "unavailable", "Empty board"),
    el("h2", "", board.title),
    el("span", "muted", count + (count === 1 ? " save" : " saves") + " · " + flows + (flows === 1 ? " flow" : " flows")))
  return card
}
const showWall = spatialWall($("wall"), slug ? item => tile(boards[0], item) : boardCard, slug ? 0 : 56)
let flows = []
function renderFlows() {
  $("flows").replaceChildren()
  if (!$("flows").hidden) for (const flow of flows) showFlow(boards[0], flow)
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
function setupSections(board) {
  const sections = new Set(board.items.map(item => item.section).filter(name => name?.trim()))
  if (!sections.size) return
  for (const name of ["", ...sections]) {
    const button = action(name || "All", () => {
      activeSection = activeSection === name ? "" : name
      render()
    }, "", name ? "section-" + name : "all-sections")
    button.value = name
    $("sections").append(button)
  }
  $("sections").hidden = false
}
function included(item) {
  return (!activeSection || item.section === activeSection) &&
    matchesMood(item.palette, mood.value) && matches(paletteFor(item), activeColor)
}
function overview(board) {
  if ((activeColor || mood.value) && !board.items.some(included)) return []
  const cover = board.items.find(item => item.id === board.cover_item_id) ||
    board.items.find(item => item.kind === "save" && included(item)) || board.items.find(included)
  return [{board, cover, width:cover?.width, height:cover?.height}]
}
function render() {
  const allColors = selection(boards.flatMap(boardColors))
  const selected = boards[0]
  const label = slug ? "save" : "board"
  const displayed = slug ? selected.items.filter(included) : boards.flatMap(overview)
  if (slug) {
    const ids = new Set(displayed.map(item => item.id))
    flows = (selected.flows || []).filter(flow => flow.steps.some(step => ids.has(step.item_id)))
    renderFlows()
  }
  $("count").textContent = displayed.length + " " + label + (displayed.length === 1 ? "" : "s")
  flowToggle.hidden = !flows.length
  for (const button of $("sections").children) button.setAttribute("aria-pressed", activeSection === button.value)
  $("hues").replaceChildren(paletteBar(allColors, activeColor, hex => {
    activeColor = hex
    render()
    $("filters").querySelector('.swatch[aria-pressed="true"], .swatch')?.focus({preventScroll:true})
  }))
  $("filters").hidden = false
  showWall(displayed)
  $("state").textContent = displayed.length ? "" : activeColor || mood.value || activeSection ? "No matches for these filters." : slug ? "This board has no saves yet." : "No public boards yet."
}
async function design(board) {
  const response = await fetch(pathFor(board) + "/design.md").catch(() => null)
  if (response?.ok && !response.headers.get("Content-Type")?.includes("text/html")) return copy(await response.text(), "DESIGN.md copied")
  const lines = ["# " + board.title, board.description, "## Palette", selection(boardColors(board)).join(" "), "## References"]
  for (const item of board.items) {
    lines.push("- " + item.title + " " + (http(item.source_url) || new URL("/blobs/" + encodeURIComponent(item.hash), location.origin)))
    if (item.styleguide) lines.push(JSON.stringify(item.styleguide))
  }
  for (const flow of board.flows || []) lines.push("## " + flow.title, ...flow.steps.map(s => "- " + s.screen_name + " " + s.caption))
  copy(lines.filter(Boolean).join("\n\n"), "Board brief copied")
}
async function loadNode() {
  const node = await request("/.well-known/pour.json")
  const name = (node.handle || "").replace(/^@/, "")
  handle = name ? "@" + name : ""
  nodeBoards = (node.boards || []).map(board => board.slug || board).filter(name => /^[a-z0-9_-]+$/.test(name))
  const slugs = slug ? [slug] : nodeBoards
  const results = await Promise.allSettled(slugs.map(async key => {
    if (!/^[a-z0-9_-]+$/.test(key)) throw new Error("Invalid board address")
    return request(pathFor({slug:key}) + "/board.json")
  }))
  boards = results.filter(r => r.status === "fulfilled").map(r => r.value)
  if (results.length && !boards.length) throw results[0].reason
  const board = boards[0]
  const title = slug ? board.title : node.display_name || handle || location.host
  document.title = title + " · Pour"
  $("owner").textContent = handle || location.host
  const text = el("div")
  text.append(el("h1", "", title), el("p", "muted", slug ? board.description : node.bio))
  if (results.length !== boards.length) text.append(el("p", "muted", "Some boards couldn’t be loaded."))
  const controls = el("div", "actions")
  controls.append(action("Follow in Pour", () => handle ? command(handle) : copy("pour follow " + location.origin, "Pour command copied"), "primary", "follow"))
  if (slug) {
    setupSections(board)
    const brief = action("Copy for AI", () => design(board), "", "copy-design")
    brief.append(el("span", "format", " / DESIGN.md"))
    brief.title = "Copy DESIGN.md"
    controls.append(action("Repour", () => command(boardRef(board), "inbox"), "", "repour-board"), brief, action("Copy link", () => copy(location.href), "", "copy-board"))
  }
  $("intro").append(text, controls)
  $("fallback")?.remove()
  render()
}
loadNode().catch(error => $("state").textContent = error.message)

quickJump(add => {
  const follow = document.querySelector('[data-key="follow"]')
  if (follow) add("Action", "Follow " + (handle || location.host), "follow", () => follow.click())
  for (const board of boards) {
    add("Action", "Copy DESIGN.md" + (slug ? "" : " · " + board.title), "design-" + board.slug, () => design(board))
  }
  for (const name of nodeBoards) {
    const board = boards.find(board => board.slug === name)
    add("Board", board?.title || name.replaceAll("-", " "), "board-" + name, () => location.assign(boardLink({slug:name})), name)
  }
  for (const button of $("sections").children) {
    add("Section", button.textContent, button.dataset.key, () => {
      activeSection = button.value
      activeColor = mood.value = ""
      render()
    })
  }
  for (const board of boards) {
    for (const item of board.items) {
      add(slug ? "Save" : board.title, item.title || item.id, "save-" + board.slug + "-" + item.id,
        () => inspect(board, item), [item.section, item.note, ...item.tags || []].join(" "))
    }
  }
})
