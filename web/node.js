const slug = location.pathname.match(/^\/b\/([a-z0-9_-]+)(?:\/index\.html|\/)?$/)?.[1] || new URLSearchParams(location.search).get("board")
const pathFor = board => "/boards/" + encodeURIComponent(board.slug)
const boardLink = board => "/b/" + encodeURIComponent(board.slug) + "/"
const paletteFor = item => [...(item.palette || []), ...(item.styleguide?.colors || [])]
const boardColors = board => board.items.flatMap(paletteFor)
const boardRef = (board, item) => (handle || location.origin + "/b") + "/" + board.slug + (item ? "/" + item.id : "")
let handle, boards, activeColor = "", displayed = []
function command(reference, into = "") {
  const local = !handle && reference.startsWith(location.origin + "/b/") && /^[a-zA-Z0-9_-]+(?:\/[a-zA-Z0-9_-]+)?$/.test(reference.slice(location.origin.length + 3))
  if (!local && !/^@[a-zA-Z0-9_-]+(?:\/[a-zA-Z0-9_-]+){0,2}$/.test(reference)) return notice("Invalid Pour reference")
  copy(into ? "pour repour " + reference + " --into " + into : "pour follow " + reference, "Pour command copied")
}
function media(item, large = false) {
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
function inspect(board, item, step) {
  const aside = el("aside")
  aside.append(el("p", "meta", board.title), el("h2", "", step?.screen_name || item.title || item.id))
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
  $("detail").replaceChildren(media(item, true), aside)
  $("inspector").showModal()
}
$("close").onclick = () => $("inspector").close()
$("inspector").onclick = event => {
  if (event.target === $("inspector")) $("inspector").close()
}
function tile(board, item, step, index) {
  const button = action("", () => inspect(board, item, step), "tile", step ? "step-" + index + "-" + item.id : "save-" + item.id)
  button.append(media(item))
  const caption = el("span", "caption", step ? (index + 1) + "  " + (step.screen_name || item.title) : item.title)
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
  if (!steps.some(item => item && matches(paletteFor(item), activeColor))) return
  row.append(el("h2", "", flow.title), el("p", "meta", [flow.app_name, steps.length + " steps"].filter(Boolean).join(" · ")), strip)
  steps.forEach((item, i) => {
    if (item) strip.append(tile(board, item, flow.steps[i], i))
  })
  $("flows").append(row)
}
function render() {
  const allColors = selection(boards.flatMap(boardColors))
  const selected = boards[0]
  const count = slug ? selected.items.length : boards.length
  const label = slug ? "save" : "board"
  $("filters").replaceChildren(el("span", "meta", count + " " + label + (count === 1 ? "" : "s")), paletteBar(allColors, activeColor, hex => {
    activeColor = hex
    render()
    $("filters").querySelector('[aria-pressed="true"],button')?.focus({preventScroll:true})
  }))
  $("wall").replaceChildren()
  $("flows").replaceChildren()
  if (slug) {
    for (const flow of selected.flows || []) showFlow(selected, flow)
    displayed = selected.items.filter(item => matches(paletteFor(item), activeColor))
    for (const item of displayed) $("wall").append(tile(selected, item))
  } else {
    displayed = boards.filter(board => matches(boardColors(board), activeColor))
    for (const board of displayed) {
      const card = link(boardLink(board), "", "tile")
      const cover = board.items.find(item => matches(paletteFor(item), activeColor))
      card.append(cover ? media(cover) : el("span", "unavailable", "Empty board"), el("h2", "", board.title), el("span", "muted", board.items.length + (board.items.length === 1 ? " save" : " saves") + " · " + (board.flows?.length || 0) + (board.flows?.length === 1 ? " flow" : " flows")))
      $("wall").append(card)
    }
  }
  $("state").textContent = displayed.length ? "" : activeColor ? "No matches for this color." : slug ? "This board has no saves yet." : "No public boards yet."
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
  const slugs = slug ? [slug] : (node.boards || []).map(board => board.slug || board)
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
  if (slug) controls.append(action("Repour", () => command(boardRef(board), "inbox"), "", "repour-board"), action("Copy for AI / DESIGN.md", () => design(board), "", "copy-design"), action("Copy link", () => copy(location.href), "", "copy-board"))
  $("intro").append(text, controls)
  render()
  $("fallback")?.remove()
}
loadNode().catch(error => $("state").textContent = error.message)
