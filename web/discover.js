const patterns = ["onboarding", "pricing", "dark-mode", "typography", "nav", "dashboard"]
let boards = [], hues = [], active = ""
function card(board) {
  const handle = board.handle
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
mood.hidden = true
$("moods").before(mood)
for (const pattern of patterns) $("tag").add(new Option(pattern, pattern))
for (const filter of [mood, $("tag")]) {
  for (const option of filter.options) {
    if (!option.value) continue
    const button = action(option.text, () => {
      filter.value = filter.value === option.value ? "" : option.value
      render()
    }, "", filter.id + "-" + option.value)
    button.value = option.value
    $(filter.id + "s").append(button)
  }
}
function render() {
  const kind = $("kind").value
  const tag = $("tag").value
  const query = $("search").value.trim().toLowerCase()
  const color = /^#[a-f0-9]{6}$/.test(query)
  const words = query.split(/\s+/)
  for (const button of $("moods").children) button.setAttribute("aria-pressed", mood.value === button.value)
  for (const button of $("tags").children) button.setAttribute("aria-pressed", tag === button.value)
  $("hues").replaceChildren(paletteBar(hues, active, color => {
    const selected = color || active
    active = color
    render()
    $("hues").querySelector(`[value="${selected}"]`)?.focus()
  }))
  const result = boards.filter(board =>
    (!kind || board.kinds?.includes(kind)) &&
    (!tag || board.tags?.includes(tag)) &&
    matchesMood(board.palette, mood.value) &&
    matches(board.palette, active) &&
    (!query || (color ? matches(board.palette, query) : words.every(word => board.keywords.includes(word)))))
  result.sort((a,b) => ($("sort").value === "recent" ? 0 : (b.repours || 0) - (a.repours || 0)) || (b.updated_at || 0) - (a.updated_at || 0))
  showWall(result)
  $("state").textContent = result.length ? "" : boards.length ? "No boards match these filters." : "No public boards yet."
  $("reset").hidden = result.length || !(kind || mood.value || tag || active || query)
}
$("search").oninput = $("kind").onchange = $("tag").onchange = $("sort").onchange = render
function clearFilters() {
  active = $("tag").value = $("search").value = $("kind").value = mood.value = ""
  render()
}
$("reset").onclick = () => {
  clearFilters()
  $("search").focus()
}
document.addEventListener("keydown", event => {
  if (event.key !== "Escape" || event.defaultPrevented || event.isComposing || document.querySelector("dialog[open]")) return
  event.preventDefault()
  const focus = document.activeElement
  clearFilters()
  if (focus === $("reset") || !focus.isConnected) $("search").focus()
})
request("/api/discover").then(data => {
  boards = (data.boards || []).filter(board => http(board.node_url) && typeof board.handle === "string" &&
    /^@?[a-z0-9_-]{3,24}$/.test(board.handle) && /^[a-z0-9_-]+$/.test(board.slug)).map(board => {
    const handle = board.handle.replace(/^@/, "")
    const tags = Array.isArray(board.tags) ? board.tags : []
    const keywords = ["@" + handle, board.bio, board.title, board.description, ...tags].join(" ").toLowerCase()
    return {...board, handle, tags, keywords}
  })
  hues = selection(boards.flatMap(board => board.palette || []))
  render()
}).catch(error => $("state").textContent = error.message)

quickJump(add => {
  const handles = new Set()
  for (const board of boards) {
    const handle = board.handle
    const url = http(board.node_url).replace(/\/$/, "") + "/b/" + board.slug + "/"
    add("Board", board.title + " · @" + handle, "board-" + handle + "-" + board.slug, () => location.assign(url), board.keywords)
    handles.add(handle)
  }
  for (const handle of handles) {
    add("Action", "Follow @" + handle, "follow-" + handle, () => copy("pour follow @" + handle, "Pour command copied"))
  }
  for (const button of $("tags").children) add("Tag", button.textContent, button.dataset.key, () => button.click())
  add("Action", "Clear filters", "reset", () => $("reset").click())
}, $("search"))
