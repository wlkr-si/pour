const patterns = ["onboarding", "pricing", "dark-mode", "typography", "nav", "dashboard"]
let boards = [], hues = [], active = "", tag = ""
function card(board) {
  const handle = board.handle.replace(/^@/, "")
  const article = el("article", "tile")
  const anchor = link(http(board.node_url).replace(/\/$/, "") + "/b/" + encodeURIComponent(board.slug) + "/", "")
  const preview = el("div", "board-cover")
  const urls = (board.thumbnails || []).map(http).filter(Boolean).slice(0, 3)
  if (urls.length) {
    for (const url of urls) preview.append(pic(url, board.title))
  } else {
    const palette = colors(board.palette)
    if (palette.length) {
      for (const color of palette) {
        const band = el("div")
        band.style.backgroundColor = color
        preview.append(band)
      }
    } else preview.append(el("span", "unavailable", "Open board ↗"))
  }
  anchor.append(preview, el("h2", "", board.title))
  const info = el("div", "credit")
  info.append(link("/u/" + handle, "Self-hosted by @" + handle, "muted"), action("Follow", () => copy("pour follow @" + handle, "Pour command copied"), "", "follow-" + handle + "-" + board.slug))
  article.append(anchor, info)
  return article
}
function render() {
  const kind = $("kind").value
  const query = $("search").value.trim().toLowerCase()
  for (const button of $("tags").children) button.setAttribute("aria-pressed", tag === button.textContent)
  $("hues").replaceChildren(paletteBar(hues, active, color => {
    active = color
    render()
    $("hues").querySelector('[aria-pressed="true"], button')?.focus({preventScroll:true})
  }))
  const result = boards.filter(board =>
    (!kind || board.kinds?.includes(kind)) &&
    (!tag || board.tags?.includes(tag)) &&
    matches(board.palette, active) &&
    (!query || [board.title, board.description, "@" + board.handle, ...board.tags || []].join(" ").toLowerCase().includes(query)))
  result.sort((a,b) => ($("sort").value === "recent" ? 0 : (b.repours || 0) - (a.repours || 0)) || (b.updated_at || 0) - (a.updated_at || 0))
  $("wall").replaceChildren(...result.map(card))
  $("state").textContent = result.length ? "" : boards.length ? "No boards match these filters." : "No public boards yet."
  $("reset").hidden = result.length || !(kind || tag || active || query)
}
for (const pattern of patterns) {
  $("tags").append(action(pattern, () => {
    tag = tag === pattern ? "" : pattern
    render()
  }, "", "tag-" + pattern))
}
$("search").oninput = $("kind").onchange = $("sort").onchange = render
$("reset").onclick = () => {
  active = tag = $("search").value = $("kind").value = ""
  render()
}
request("/api/discover").then(data => {
  boards = (data.boards || []).filter(board => http(board.node_url) && /^@?[a-z0-9_-]{3,24}$/.test(board.handle) && /^[a-z0-9_-]+$/.test(board.slug))
  hues = selection(boards.flatMap(board => board.palette || []))
  render()
}).catch(error => $("state").textContent = error.message)
