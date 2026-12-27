const patterns = ["onboarding", "pricing", "dark-mode", "typography", "nav", "dashboard"]
let boards = [], hues = [], active = "", tag = ""
function card(board) {
  const handle = board.handle.replace(/^@/, "")
  const article = el("article", "tile community")
  const anchor = listingLink(board, board.node_url, handle + "-" + board.slug)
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

quickJump(add => {
  const handles = new Set()
  for (const board of boards) {
    const handle = board.handle.replace(/^@/, "")
    const url = http(board.node_url).replace(/\/$/, "") + "/b/" + board.slug + "/"
    add("Board", board.title + " · @" + handle, "board-" + handle + "-" + board.slug, () => location.assign(url), board.tags?.join(" "))
    handles.add(handle)
  }
  for (const handle of handles) {
    add("Action", "Follow @" + handle, "follow-" + handle, () => copy("pour follow @" + handle, "Pour command copied"))
  }
  for (const button of $("tags").children) add("Tag", button.textContent, button.dataset.key, () => button.click())
  add("Action", "Clear filters", "reset", () => $("reset").click())
})
