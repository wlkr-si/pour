const patterns = ["onboarding", "pricing", "dark-mode", "typography", "nav", "dashboard"]
let boards = [], hues = [], active = "", tag = ""
function card(board) {
  const handle = board.handle.replace(/^@/, "")
  const article = el("article", "tile community")
  const anchor = link(http(board.node_url).replace(/\/$/, "") + "/b/" + encodeURIComponent(board.slug) + "/", "")
  anchor.dataset.key = "board-" + handle + "-" + board.slug
  const preview = el("div", "board-cover")
  const palette = colors(board.palette).slice(0, 5)
  const urls = (board.thumbnails || []).map(http).filter(Boolean).slice(0, 3)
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
  anchor.append(preview, strip, el("h2", "", board.title))
  const info = el("div", "credit")
  const profile = link("/u/" + handle, "Self-hosted by @" + handle, "muted")
  profile.dataset.key = "profile-" + handle
  const follow = action("Follow", () => copy("pour follow @" + handle, "Pour command copied"), "", "follow-" + handle + "-" + board.slug)
  follow.setAttribute("aria-label", "Follow @" + handle)
  info.append(profile, follow)
  article.append(anchor, info)
  return article
}
const showWall = spatialWall($("wall"), card, 84)
const mood = moodSelector(render)
$("kind").after(mood)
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
    matchesMood(board.palette, mood.value) &&
    matches(board.palette, active) &&
    (!query || (/^#[a-f0-9]{6}$/.test(query) ? matches(board.palette, query)
      : [board.title, board.description, "@" + board.handle, ...board.tags || []].join(" ").toLowerCase().includes(query))))
  result.sort((a,b) => ($("sort").value === "recent" ? 0 : (b.repours || 0) - (a.repours || 0)) || (b.updated_at || 0) - (a.updated_at || 0))
  showWall(result)
  $("state").textContent = result.length ? "" : boards.length ? "No boards match these filters." : "No public boards yet."
  $("reset").hidden = result.length || !(kind || mood.value || tag || active || query)
}
for (const pattern of patterns) {
  $("tags").append(action(pattern, () => {
    tag = tag === pattern ? "" : pattern
    render()
  }, "", "tag-" + pattern))
}
$("search").oninput = $("kind").onchange = $("sort").onchange = render
$("reset").onclick = () => {
  active = tag = $("search").value = $("kind").value = mood.value = ""
  render()
}
request("/api/discover").then(data => {
  boards = (data.boards || []).filter(board => http(board.node_url) && /^@?[a-z0-9_-]{3,24}$/.test(board.handle) && /^[a-z0-9_-]+$/.test(board.slug))
  hues = selection(boards.flatMap(board => board.palette || []))
  render()
}).catch(error => $("state").textContent = error.message)
