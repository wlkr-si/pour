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
  $("starter-pack").disabled = !result.length
  $("starter-pack").onclick = () => openPack(result)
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
const pack = $("pack")
const displayNames = new Map()
function packChoice({node, count}) {
  const row = el("label")
  const check = el("input")
  check.type = "checkbox"
  check.checked = true
  check.dataset.key = "pack-creator-" + node.handle
  const info = el("span")
  const name = el("span", "pack-name", node.display_name)
  info.append(name, " ", el("span", "", "@" + node.handle))
  if (node.bio) info.append(el("span", "pack-bio muted", node.bio))
  row.append(check, info, el("span", "muted", count + (count === 1 ? " board" : " boards")))
  $("pack-list").append(row)
  return {node, check, name}
}
async function loadName({node, name}) {
  if (node.display_name || displayNames.has(node.handle)) return
  try {
    const profile = await request("/api/handles/" + node.handle)
    if (profile.verified && profile.handle === node.handle && profile.node_url === node.node_url && typeof profile.display_name === "string") {
      node.display_name = name.textContent = profile.display_name
      displayNames.set(node.handle, node.display_name)
    }
  } catch {}
}
function previewPack(show) {
  $("pack-preview").setAttribute("aria-expanded", show)
  $("pack-preview").textContent = show ? "Hide JSON" : "Preview JSON"
  $("pack-json").hidden = !show
}
async function openPack(result) {
  const creators = new Map()
  for (const {handle, node_url, display_name, bio} of result) {
    if (!creators.has(handle)) {
      const node = {
        handle, node_url,
        display_name: typeof display_name === "string" ? display_name : displayNames.get(handle) || "",
        bio: typeof bio === "string" ? bio : ""
      }
      creators.set(handle, {node, count:0})
    }
    creators.get(handle).count++
  }
  $("pack-list").replaceChildren()
  const choices = [...creators.values()].slice(0, 50).map(packChoice)
  const created_at = Date.now()
  const topic = $("tag").value || mood.value || "Pour"
  $("pack-title").value = topic[0].toUpperCase() + topic.slice(1) + " Starter Pack"
  $("pack-description").value = ""
  previewPack(false)
  let loading = true
  function update() {
    const title = $("pack-title").value.trim()
    const description = $("pack-description").value.trim()
    const nodes = choices.filter(choice => choice.check.checked).map(choice => choice.node)
    const count = nodes.length + " of " + choices.length + " selected"
    $("pack-count").textContent = loading ? "Loading profiles…" : count + (creators.size > 50 ? " · First 50 shown" : "")
    const json = JSON.stringify({format:"pour-starter-pack", version:1, title, description, curator:"pour.sh", created_at, nodes}, null, 2)
    let error = ""
    if (!title) error = "Enter a title."
    else if (!nodes.length) error = "Choose at least one creator."
    else if (new Blob([json]).size > 1_000_000) error = "Keep the pack under 1 MB."
    $("pack-title").setAttribute("aria-invalid", !title)
    $("pack-error").textContent = error
    $("pack-json").textContent = error || loading ? "" : json
    $("pack-preview").disabled = $("pack-copy").disabled = $("pack-download").disabled = loading || !!error
  }
  pack.oninput = update
  update()
  pack.showModal()
  pack.scrollTop = $("pack-list").scrollTop = $("pack-json").scrollTop = 0
  await Promise.all(choices.map(loadName))
  loading = false
  if (pack.open && pack.oninput === update) update()
}
$("pack-close").onclick = () => pack.close()
pack.onclose = () => $("starter-pack").focus()
pack.onkeydown = event => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") event.preventDefault()
}
$("pack-preview").onclick = () => previewPack($("pack-json").hidden)
$("pack-copy").onclick = () => copy($("pack-json").textContent, "Starter pack copied")
$("pack-follow").onclick = () => copy($("pack-command").textContent, "Follow command copied")
$("pack-download").onclick = () => {
  const file = new Blob([$("pack-json").textContent], {type:"application/json"})
  const url = URL.createObjectURL(file)
  const download = link(url, "")
  download.download = "starter-pack.json"
  download.click()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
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
    /^@?[a-z0-9_][a-z0-9_-]{1,22}[a-z0-9_]$/.test(board.handle) && /^[a-z0-9_-]+$/.test(board.slug)).map(board => {
    const handle = board.handle.replace(/^@/, "")
    const tags = Array.isArray(board.tags) ? board.tags : []
    const keywords = ["@" + handle, board.bio, board.title, board.description, ...tags].join(" ").toLowerCase()
    return {...board, handle, tags, keywords}
  })
  hues = selection(boards.flatMap(board => board.palette || []))
  render()
}).catch(error => $("state").textContent = error.message)

quickJump(add => {
  if (!$("starter-pack").disabled) add("Action", "Starter pack", "starter-pack", () => $("starter-pack").click())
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
