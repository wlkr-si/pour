const $ = id => document.getElementById(id)
const store = chrome.storage.local
let usable = false
let working = false
let sourceTab, harvestedTab, savingImages = false
let boards = [], selectedBoard, siteKey
let recentClips = [], pageUrl, libraryPort
let guidePreview, inspecting = false
let harvestKind = "images"
const stepFields = [
  ["screen_name", "Screen name", 120],
  ["interaction", "Interaction", 120],
  ["caption", "Caption", 300]
]
const pendingEdits = new WeakMap()
const harvestStatus = text => { $("harvest-status").textContent = text }
function configure(open) {
  $("settings").hidden = !open
  $("connection").setAttribute("aria-expanded", open)
  if (!open) $("token").value = ""
}
function status(text) {
  $("message").textContent = text || ""
}
async function send(type, fields) {
  const reply = await chrome.runtime.sendMessage({type, ...fields})
  if (reply.error) throw Object.assign(new Error(reply.error), {code:reply.code})
  return reply.result
}
function firstFamily(stack) {
  const family = stack?.match(/^"([^"]*)"|^'([^']*)'|^([^,]+)/)
  return (family?.[1] ?? family?.[2] ?? family?.[3] ?? "").trim()
}
function luminance(hex) {
  const [r, g, b] = hex.slice(1).match(/../g).map(pair => {
    const value = parseInt(pair, 16) / 255
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  })
  return r * 0.2126 + g * 0.7152 + b * 0.0722
}
const paper = luminance("#f5f4f1")
const obsidian = luminance("#181817")
function showContrast(hex) {
  if ($("palette-contrast").firstElementChild?.textContent === hex) return
  const light = luminance(hex)
  function score(background) {
    const ratio = (Math.max(light, background) + 0.05) / (Math.min(light, background) + 0.05)
    return ratio.toFixed(1) + ":1 " + (ratio >= 7 ? "AAA" : ratio >= 4.5 ? "AA" : "Low")
  }
  const code = document.createElement("code")
  code.textContent = hex
  $("palette-contrast").replaceChildren(code, " · Paper " + score(paper) + " · Obsidian " + score(obsidian))
}
let copiedTimer
function copyButton(hex, prefix) {
  const button = document.createElement("button")
  button.type = "button"
  button.id = prefix + hex.slice(1)
  button.setAttribute("aria-label", "Copy " + hex)
  button.onmouseenter = button.onfocus = () => showContrast(hex)
  button.onclick = async () => {
    showContrast(hex)
    const feedback = $("palette-feedback")
    clearTimeout(copiedTimer)
    try {
      await navigator.clipboard.writeText(hex)
      const code = document.createElement("code")
      code.textContent = hex
      feedback.replaceChildren("Copied ", code)
    } catch {
      feedback.textContent = "Couldn’t copy " + hex
    }
    copiedTimer = setTimeout(() => feedback.replaceChildren(), 1800)
  }
  return button
}
async function loadPreview() {
  const preview = await send("page-preview")
  if (!preview) return
  const {colors, fonts} = preview
  const font = firstFamily(fonts[0])
  $("page-font").textContent = font
  $("page-font").title = font
  const palette = colors.filter(hex => /^#[0-9a-f]{6}$/.test(hex))
  const swatches = palette.map(hex => {
    const swatch = copyButton(hex, "swatch-")
    swatch.style.setProperty("--swatch", hex)
    return swatch
  })
  $("page-swatches").replaceChildren(...swatches)
  if (palette.length) showContrast(palette[0])
  $("page-preview").hidden = !font && !swatches.length
}
function selectedColors() {
  return Array.from($("guide-colors").querySelectorAll(":checked"), input => input.value)
}
function sortedSizes(values) {
  return [...values].sort((a, b) => parseFloat(a) - parseFloat(b))
}
function guideCSS({styleguide, roles}) {
  const lines = [":root {"]
  function numbered(name, values) {
    values.forEach((value, index) => lines.push("  --" + name + "-" + (index + 1) + ": " + value + ";"))
  }
  numbered("color", selectedColors())
  for (const role of ["display", "body", "mono"]) {
    if (roles[role]) lines.push("  --font-" + role + ": " + roles[role].replaceAll("<", "\\3c ") + ";")
  }
  numbered("text", sortedSizes(styleguide.type_scale))
  numbered("space", sortedSizes(styleguide.spacing))
  numbered("radius", sortedSizes(styleguide.radii))
  return lines.join("\n") + "\n}\n"
}
function guideDTCG({styleguide, typography}) {
  const tokens = {}
  function add(group, key, $type, $value) {
    tokens[group] ||= {}
    tokens[group][key] = {$type, $value}
  }
  function dimension(group, key, value) {
    if (/^\d+(?:\.\d+)?px$/.test(value)) add(group, key, "dimension", {value:parseFloat(value), unit:"px"})
    else add(group, key, "string", value)
  }
  selectedColors().forEach((hex, index) => add("color", index + 1, "color", hex))
  for (const [role, {family, size, weight}] of typography) {
    const key = role.toLowerCase()
    add("font", key, "fontFamily", firstFamily(family))
    dimension("fontSize", key, size)
    add("fontWeight", key, "fontWeight", weight)
  }
  const otherSizes = styleguide.type_scale.filter(size => !typography.some(([, sample]) => sample.size === size))
  for (const [group, values] of [["text", otherSizes], ["spacing", styleguide.spacing], ["radius", styleguide.radii]]) {
    sortedSizes(values).forEach((value, index) => dimension(group, group + "-pour-" + (index + 1), value))
  }
  return JSON.stringify(tokens, null, 2)
}
function bindCopy(button, format, success) {
  const label = button.textContent
  let timer
  button.onclick = async () => {
    clearTimeout(timer)
    try {
      await navigator.clipboard.writeText(format(guidePreview))
      button.textContent = success
    } catch {
      button.textContent = "Copy failed"
    }
    timer = setTimeout(() => { button.textContent = label }, 1800)
  }
}
bindCopy($("copy-css"), guideCSS, "Copied CSS")
bindCopy($("copy-dtcg"), guideDTCG, "Copied")
function updateGuide() {
  const count = selectedColors().length
  if (guidePreview) $("guide-status").textContent = count + " of " + guidePreview.styleguide.colors.length + " colors"
  $("guide").disabled = !$("board").value || inspecting || Boolean(guidePreview && !count)
  $("copy-dtcg").disabled = $("copy-css").disabled = inspecting || !count
}
function renderGuide({styleguide, typography}) {
  for (const hex of styleguide.colors) {
    const choice = document.createElement("div")
    const input = document.createElement("input")
    input.id = "include-" + hex.slice(1)
    input.type = "checkbox"
    input.checked = true
    input.value = hex
    input.setAttribute("aria-label", "Include " + hex)
    choice.onmouseenter = input.onfocus = input.onclick = () => showContrast(hex)
    input.style.setProperty("--swatch", hex)
    const [r, g, b] = hex.slice(1).match(/../g).map(value => parseInt(value, 16))
    input.style.setProperty("--check", (r * 299 + g * 587 + b * 114) > 150000 ? "#0b0b0c" : "#f7f6f3")
    const copy = copyButton(hex, "guide-copy-")
    copy.textContent = hex.slice(1)
    choice.append(input, copy)
    $("guide-colors").append(choice)
  }
  function token(name, value) {
    const term = document.createElement("dt")
    const detail = document.createElement("dd")
    term.textContent = name
    detail.textContent = value || "—"
    detail.title = value
    $("guide-tokens").append(term, detail)
  }
  for (const [role, {family, size, weight}] of typography) {
    const row = $("guide-scale").insertRow()
    const heading = document.createElement("th")
    heading.scope = "row"
    heading.textContent = role
    row.append(heading)
    const font = row.insertCell()
    font.textContent = firstFamily(family)
    font.title = family
    row.insertCell().textContent = size
    row.insertCell().textContent = weight
  }
  for (const [label, key] of [["Type scale", "type_scale"], ["Spacing", "spacing"], ["Radius", "radii"]]) {
    token(label, sortedSizes(styleguide[key]).join("  ·  "))
  }
}
async function toggleGuide() {
  const panel = $("guide-preview")
  const open = panel.hidden
  panel.hidden = !open
  $("toggle-guide").setAttribute("aria-expanded", open)
  if (open) $("guide-actions").prepend($("guide"))
  else $("harvest").before($("guide"))
  primaryCapture()
  if (!open || guidePreview || inspecting) return
  inspecting = true
  updateGuide()
  $("guide-status").textContent = "Inspecting page…"
  try {
    guidePreview = await send("inspect-guide")
    renderGuide(guidePreview)
  } catch (error) {
    $("guide-status").textContent = error.message
  } finally {
    inspecting = false
    updateGuide()
  }
}
$("toggle-guide").onclick = toggleGuide
$("guide-colors").onchange = updateGuide
$("guide").onclick = async () => {
  const fields = guidePreview ? {
    tab:guidePreview.tab, styleguide:{...guidePreview.styleguide, colors:selectedColors()}
  } : {}
  if (await capture("guide", fields) && !$("guide-preview").hidden) {
    toggleGuide()
    $("toggle-guide").focus()
  }
}
function readQuote() {
  const selection = window.getSelection()?.toString().trim()
  if (!selection) return
  const author = document.querySelector('meta[name="author" i]')?.content.trim() || document.title.trim()
  function limit(value, bytes) {
    const {read} = new TextEncoder().encodeInto(value.slice(0, bytes + 1), new Uint8Array(bytes))
    return value.slice(0, read)
  }
  const text = limit(selection, 16384)
  return {text, author:limit(author, 512), shortened:text.length < selection.length}
}
function updateQuote() {
  const text = $("quote-text").value.trim()
  const author = $("quote-author").value.trim()
  const encoder = new TextEncoder()
  let error = ""
  if (encoder.encode(text).length > 16384) error = "Keep the quote within 16,384 bytes."
  else if (encoder.encode(author).length > 512) error = "Keep attribution within 512 bytes."
  $("quote-error").textContent = error
  $("save-quote").disabled = !$("board").value || !text || Boolean(error)
}
async function loadQuote(tab) {
  const [{result}] = await chrome.scripting.executeScript({target:{tabId:tab.id}, func:readQuote})
  if (!result) return
  $("quote-text").value = result.text
  $("quote-author").value = result.author
  $("selected-quote").hidden = false
  $("quote-limit").hidden = !result.shortened
  updateQuote()
  primaryCapture()
}
function dismissQuote() {
  $("selected-quote").hidden = true
  $("quote-text").value = $("quote-author").value = ""
  primaryCapture()
  $("screen").focus()
}
$("dismiss-quote").onclick = dismissQuote
$("quote-text").oninput = () => {
  $("quote-limit").hidden = true
  updateQuote()
}
$("quote-author").oninput = updateQuote
$("save-quote").onclick = async () => {
  const {id, windowId, url} = sourceTab
  if (await capture("quote", {tab:{id, windowId, url}, text:$("quote-text").value.trim(), author:$("quote-author").value.trim()})) {
    dismissQuote()
  }
}
function metadata() {
  if (!sourceTab) return undefined
  return {tags:$("tags").value, section:$("section").value}
}
function validMetadata() {
  const invalidTags = $("tags").value.split(",").some(tag => tag.trim().startsWith("--"))
  const invalidSection = $("section").value.trim().startsWith("--")
  $("tags").setAttribute("aria-invalid", invalidTags)
  $("section").setAttribute("aria-invalid", invalidSection)
  $("metadata-error").textContent = invalidTags || invalidSection ? "Tags and section can’t start with --." : ""
  return !invalidTags && !invalidSection
}
function validRationale() {
  const text = $("rationale").value.trim()
  let error = ""
  if (text.startsWith("--")) error = "Rationale can’t start with --."
  else if (new TextEncoder().encode(text).length > 2048) error = "Keep the rationale within 2,048 bytes."
  $("rationale").setAttribute("aria-invalid", Boolean(error))
  $("rationale-error").textContent = error
  return !error
}
function rationale() {
  const text = $("rationale").value.trim()
  if (text) return {text, tabId:sourceTab.id, url:sourceTab.url}
}
async function loadMetadata() {
  const [tab] = await chrome.tabs.query({active:true, lastFocusedWindow:true})
  if (!/^https?:\/\//i.test(tab?.url || "")) return
  sourceTab = tab
  loadQuote(tab).catch(() => {})
  const {tags, section} = await send("site-metadata", {url:tab.url})
  $("tags").value = tags.join(", ")
  $("section").value = section
  $("clip-metadata").hidden = false
}
for (const id of ["tags", "section"]) {
  $(id).oninput = () => {
    if (validMetadata()) send("site-metadata", {url:sourceTab.url, metadata:metadata()}).catch(error => status(error.message))
  }
}
$("rationale").oninput = validRationale
function primaryCapture() {
  const primary = !$("guide-preview").hidden ? "guide"
    : !$("selected-quote").hidden ? "save-quote"
    : !$("save-selected").disabled ? "save-selected"
    : !$("recording").hidden ? "step" : "screen"
  for (const id of ["guide", "save-quote", "save-selected", "step", "screen"]) {
    $(id).classList.toggle("primary", id === primary)
  }
}
function stepRow(slug, key, index) {
  const row = document.createElement("li")
  row.className = "flow-step"
  row.dataset.key = key
  const header = document.createElement("div")
  header.className = "row"
  const heading = document.createElement("h3")
  heading.textContent = "Step " + (index + 1)
  const remove = document.createElement("button")
  remove.type = "button"
  remove.textContent = "Remove"
  remove.setAttribute("aria-label", "Remove step " + (index + 1))
  remove.onclick = async () => {
    if (await capture("remove-step", {slug, key})) {
      ($("flow-steps").children[index]?.querySelector("input") || $("step")).focus()
    }
  }
  header.append(heading, remove)
  const fields = document.createElement("div")
  fields.className = "field-grid"
  for (const [field, name, limit] of stepFields) {
    const label = document.createElement("label")
    label.textContent = name
    if (field === "caption") label.className = "wide-field"
    const input = document.createElement("input")
    input.id = "flow-step-" + (index + 1) + "-" + field
    input.name = field
    input.maxLength = limit
    input.setAttribute("aria-label", "Step " + (index + 1) + " " + name.toLowerCase())
    input.oninput = async () => {
      pendingEdits.set(input, (pendingEdits.get(input) || 0) + 1)
      try {
        await send("edit-step", {slug, key, field, value:input.value})
      } catch (error) {
        status(error.message)
      } finally {
        pendingEdits.set(input, pendingEdits.get(input) - 1)
      }
    }
    label.append(input)
    fields.append(label)
  }
  row.append(header, fields)
  return row
}
async function recording() {
  const {flow} = await store.get("flow")
  const recorder = $("flow-recorder")
  if (flow && recorder.nextElementSibling !== $("screen")) $("screen").before(recorder)
  if (!flow && recorder.nextElementSibling) $("actions").append(recorder)
  $("new-flow").hidden = Boolean(flow)
  $("recording").hidden = !flow
  $("board-search").hidden = Boolean(flow) || boards.length < 6
  if (flow) {
    selectedBoard = flow.board
    clearFilter()
  }
  $("board").disabled = Boolean(flow) || !$("board").value
  const n = flow?.steps.length || 0
  $("count").textContent = flow ? n + (n === 1 ? " step" : " steps") : ""
  $("summary").textContent = flow ? flow.title + " · " + flow.app_name : ""
  $("finish").disabled = !n
  const list = $("flow-steps")
  const keys = flow?.steps.map((step, index) => step.key ?? index + ":" + step.item_id) || []
  const slug = flow?.slug || ""
  if (list.dataset.slug !== slug || list.children.length !== n || keys.some((key, index) => list.children[index].dataset.key !== key)) {
    list.dataset.slug = slug
    list.replaceChildren(...keys.map((key, index) => stepRow(slug, key, index)))
  }
  list.hidden = !n
  for (const [index, row] of Array.from(list.children).entries()) {
    for (const input of row.querySelectorAll("input")) {
      const value = flow.steps[index][input.name] || ""
      if (!pendingEdits.get(input) && input.value !== value) input.value = value
    }
  }
  primaryCapture()
}
async function queueState() {
  const {queue = []} = await store.get("queue")
  $("offline-queue").hidden = !queue.length
  $("queue-count").textContent = queue.length + (queue.length === 1 ? " pending clip" : " pending clips")
  $("retry-queue").disabled = $("clear-queue").disabled = working
}

function recentRow({kind, title, board, port, status}) {
  const row = document.createElement("li")
  const badge = document.createElement("span")
  badge.className = "recent-kind"
  badge.textContent = {clip:"Clip", svg:"SVG", quote:"Quote", styleguide:"Style guide", flow:"Flow"}[kind]
  const name = document.createElement("span")
  name.className = "recent-title"
  name.title = name.textContent = title || "Untitled"
  const state = document.createElement("span")
  state.className = "recent-status"
  state.textContent = status === "saved" ? "Saved" : "Queued"
  const valid = Number.isInteger(port) && port >= 1 && port <= 65535 &&
    typeof board === "string" && /^[a-z0-9_](?:[a-z0-9_-]{0,78}[a-z0-9_])?$/.test(board)
  const target = document.createElement(valid ? "a" : "span")
  target.className = "recent-board"
  target.textContent = board
  if (valid) {
    target.href = "http://127.0.0.1:" + port + "/b/" + board
    target.target = "_blank"
    target.rel = "noopener"
    target.title = "Open " + board + " on port " + port
  }
  row.append(badge, name, state, target)
  return row
}
function updateClippedEarlier() {
  const board = $("board").value
  $("clipped-earlier").hidden = !pageUrl || !recentClips.some(clip =>
    clip.status === "saved" && clip.port === libraryPort && clip.board === board && clip.url === pageUrl)
}
function renderRecent(clips) {
  recentClips = clips
  updateClippedEarlier()
  $("recent-list").replaceChildren(...clips.map(recentRow))
  $("recent-empty").hidden = Boolean(clips.length)
  $("clear-recent").hidden = $("recent-clips").hidden || !clips.length
}
$("toggle-recent").onclick = () => {
  const open = $("recent-clips").hidden
  $("recent-clips").hidden = !open
  $("toggle-recent").setAttribute("aria-expanded", open)
  $("clear-recent").hidden = !open || !$("recent-list").childElementCount
  if (open) $("recent").scrollIntoView({block:"nearest"})
}
$("clear-recent").onclick = async () => {
  try {
    await send("clear-recent")
    $("toggle-recent").focus()
  } catch (error) {
    status(error.message)
  }
}

function filterBoards() {
  const query = $("board-filter").value.trim().toLowerCase()
  const matches = boards.filter(b => b.slug.toLowerCase().includes(query) || b.title?.toLowerCase().includes(query))
  const picker = $("board")
  const current = query ? picker.value : selectedBoard
  picker.replaceChildren(...matches.map(b => new Option(b.title || b.slug, b.slug)))
  if (matches.some(b => b.slug === current)) picker.value = current
  if (!matches.length) picker.add(new Option("No matching boards", ""))
  picker.disabled = $("actions").disabled = !matches.length
  $("clear-filter").hidden = !$("board-filter").value
  updateClippedEarlier()
  updateQuote()
  updateGuide()
}
function clearFilter() {
  $("board-filter").value = ""
  filterBoards()
}
async function rememberBoard() {
  const board = $("board").value
  if (!board) throw new Error("Choose a matching board.")
  selectedBoard = board
  const changes = {board}
  if (siteKey && !$("board").disabled) {
    const {siteBoards = []} = await store.get("siteBoards")
    changes.siteBoards = [{siteKey, board}, ...siteBoards.filter(site => site.siteKey !== siteKey)].slice(0, 50)
  }
  await store.set(changes)
}
$("board-filter").oninput = filterBoards
$("clear-filter").onclick = () => {
  clearFilter()
  $("board-filter").focus()
}
$("board-filter").onkeydown = event => {
  if (event.key !== "Enter" || !$("board").value) return
  event.preventDefault()
  $("board").onchange()
  $("board").focus()
}
document.addEventListener("keydown", event => {
  if (event.isComposing || working || savingImages || !$("settings").hidden) return
  if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
    const action = $("selected-quote").contains(event.target) ? $("save-quote")
      : $("clip-metadata").contains(event.target) ? $("tools").querySelector("button.primary") : null
    if (!action) return
    event.preventDefault()
    if (!event.repeat && action.matches(":enabled")) action.click()
    return
  }
  if (event.key !== "Escape") return
  if ($("board-filter").value) $("clear-filter").click()
  else if (!$("guide-preview").hidden) {
    toggleGuide()
    $("toggle-guide").focus()
  } else if (!$("selected-quote").hidden) dismissQuote()
  else if (!$("recent-clips").hidden) {
    $("toggle-recent").click()
    $("toggle-recent").focus()
  } else return
  event.preventDefault()
})
async function load() {
  usable = false
  $("tools").disabled = true
  $("connect").disabled = true
  $("connection").textContent = "Connecting…"
  $("connection").classList.remove("online")
  const {port = 4190, token, board, flow, lastMessage, siteBoards = []} = await store.get(["port", "token", "board", "flow", "lastMessage", "siteBoards"])
  const page = sourceTab && new URL(sourceTab.url)
  pageUrl = page && page.origin + page.pathname
  libraryPort = port
  siteKey = page && port + "/" + page.hostname
  const remembered = siteBoards.find(site => site.siteKey === siteKey)?.board
  $("port").value = port
  $("token").placeholder = token ? "Saved on this device" : "Paste your token"
  $("token").required = !token
  await queueState()
  try {
    boards = await send("boards")
    $("connection").textContent = "Connected"
    $("connection").classList.add("online")
    if (!boards.length) throw new Error("Create a board in Pour, then reconnect.")
    let recordingFlow = flow
    if (recordingFlow && !boards.some(b => b.slug === recordingFlow.board)) {
      if (!confirm("This flow’s board is missing. Stop recording and choose another board?")) throw new Error("Restore the board, then reconnect.")
      await send("discard")
      recordingFlow = null
    }
    selectedBoard = [recordingFlow?.board, remembered, board].find(slug => boards.some(b => b.slug === slug)) || boards[0].slug
    clearFilter()
    await store.set({board:selectedBoard})
    usable = true
    await recording()
    configure(false)
    status(lastMessage)
  } catch (error) {
    if (!$("connection").classList.contains("online")) {
      $("connection").textContent = error.code === "offline" ? "Offline" : token ? "Check connection" : "Connect"
    }
    usable = error.code === "offline" && Boolean(token && board)
    if (usable) {
      selectedBoard = flow?.board || remembered || board
      boards = [{slug:selectedBoard}]
      clearFilter()
      await store.set({board:selectedBoard})
      await recording()
    }
    status(usable && lastMessage ? lastMessage : error.message)
    configure(!usable)
  } finally {
    $("connect").disabled = false
    $("tools").disabled = !usable
  }
}
$("settings").onsubmit = async event => {
  event.preventDefault()
  const token = $("token").value.trim()
  const port = $("port").valueAsNumber
  const current = await store.get(["port", "flow", "queue"])
  if (port !== (current.port || 4190)) {
    if (current.flow) return status("Finish or cancel your flow before changing ports.")
    if (current.queue?.length) return status("Retry or clear the queue before changing ports.")
    if (!token) return status("Enter the token for the new port.")
  }
  await store.set(token ? {port, token} : {port})
  $("token").value = ""
  await load()
}
$("connection").onclick = () => configure($("settings").hidden)
$("board").onchange = async () => {
  try {
    await rememberBoard()
    clearFilter()
  } catch (error) {
    status(error.message)
  }
}
function imageChoice(image, index) {
  const label = document.createElement("label")
  label.title = image.label + " · " + image.width + " × " + image.height
  const preview = document.createElement("img")
  preview.alt = ""
  preview.referrerPolicy = "no-referrer"
  preview.decoding = "async"
  preview.src = image.src
  const choice = document.createElement("input")
  choice.type = "checkbox"
  choice.id = "harvest-image-" + (index + 1)
  choice.setAttribute("aria-label", image.label)
  const name = document.createElement("span")
  name.textContent = image.label
  const caption = document.createElement("span")
  caption.className = "image-choice"
  caption.append(choice, name)
  label.append(preview, caption)
  return {image, choice, label}
}
let imageChoices = []
function updateHarvest() {
  $("save-selected").disabled = !imageChoices.some(({choice}) => choice.checked)
  $("save-selected").hidden = !imageChoices.length
  primaryCapture()
}
$("harvest-images").onchange = updateHarvest
async function scanHarvest(kind) {
  harvestKind = kind
  const svg = kind === "svg"
  $("harvest-mode-images").setAttribute("aria-pressed", !svg)
  $("harvest-mode-svg").setAttribute("aria-pressed", svg)
  $("harvest-images").setAttribute("aria-label", svg ? "Inline SVGs" : "Page images")
  $("tools").disabled = $("connection").disabled = true
  status("")
  harvestStatus(svg ? "Looking for inline SVGs…" : "Looking for images…")
  imageChoices = []
  $("harvest-images").replaceChildren()
  updateHarvest()
  try {
    const {images, tab:source} = await send("harvest-scan", {kind})
    harvestedTab = source
    imageChoices = images.map(imageChoice)
    $("harvest-images").append(...imageChoices.map(({label}) => label))
    updateHarvest()
    harvestStatus(images.length ? "" : svg ? "No visible inline SVGs at least 16 × 16 pixels." : "No visible images at least 200 × 200 pixels.")
  } catch (error) {
    harvestStatus(error.message)
  } finally {
    $("tools").disabled = !usable
    $("connection").disabled = false
    $(kind === "svg" ? "harvest-mode-svg" : "harvest-mode-images").focus()
  }
}
$("harvest").onclick = () => {
  const open = $("harvest-results").hidden
  $("harvest-results").hidden = !open
  $("harvest").setAttribute("aria-expanded", open)
  if (open) scanHarvest(harvestKind)
  else {
    imageChoices = []
    updateHarvest()
  }
}
for (const kind of ["images", "svg"]) {
  $("harvest-mode-" + kind).onclick = () => { if (kind !== harvestKind) scanHarvest(kind) }
}
chrome.runtime.onMessage.addListener(message => {
  if (savingImages && message.type === "harvest-progress") {
    harvestStatus("Saving " + message.current + " of " + message.total + "…")
  }
})
$("save-selected").onclick = async () => {
  const selected = imageChoices.filter(({choice}) => choice.checked)
  if (!selected.length || !validMetadata() || !validRationale()) return
  savingImages = true
  $("tools").disabled = $("connection").disabled = true
  harvestStatus("Saving " + selected.length + "…")
  try {
    await rememberBoard()
    const {saved, queued, message} = await send("harvest-save", {
      tab:harvestedTab, images:selected.map(({image}) => image), metadata:metadata(), rationale:rationale()
    })
    if (saved.length || queued.length) clearFilter()
    const completed = new Set([...saved, ...queued].map(index => selected[index]))
    for (const {label} of completed) label.remove()
    imageChoices = imageChoices.filter(choice => !completed.has(choice))
    updateHarvest()
    harvestStatus(message)
    if (completed.size) $("rationale").value = ""
    await store.remove("lastMessage")
  } catch (error) {
    harvestStatus(error.message)
  } finally {
    savingImages = false
    $("tools").disabled = !usable
    $("connection").disabled = false
    const next = $("save-selected").disabled ? imageChoices[0]?.choice || $("harvest") : $("save-selected")
    next.focus()
  }
}
async function capture(type, fields = {}) {
  if (working) return
  const field = $("clip-metadata").querySelector("input:focus")
  const clips = ["screen", "step", "pick", "full-page"].includes(type)
  if (clips || type === "guide" || type === "quote") {
    if (!validMetadata()) return
    fields.metadata = metadata()
  }
  if (clips) {
    if (!validRationale()) return
    fields.rationale = rationale()
  }
  working = true
  await queueState()
  $("tools").disabled = $("connection").disabled = true
  status("Working…")
  try {
    if (clips || ["guide", "quote", "start"].includes(type)) await rememberBoard()
    const message = await send(type, fields)
    if ($("board-filter").value && $("board").value === selectedBoard) clearFilter()
    if (clips) $("rationale").value = ""
    if (type === "pick") window.close()
    if (type === "step" || type === "discard" || type === "finish") {
      $("screen-name").value = $("caption").value = ""
    }
    if (type === "start") $("new-flow").reset()
    if (type === "retry-queue") await load()
    else await recording()
    status(message)
    return true
  } catch (error) {
    status(error.message)
  } finally {
    working = false
    await queueState()
    $("tools").disabled = !usable
    $("connection").disabled = false
    if (document.activeElement === document.body) field?.focus()
  }
}
$("new-flow").onsubmit = event => {
  event.preventDefault()
  capture("start", {title:$("title").value, app:$("app").value})
}
$("step").onclick = () => capture("step", {screen:$("screen-name").value.trim(), caption:$("caption").value.trim()})
$("discard").onclick = () => {
  if (confirm("Stop recording? The saved screens will stay on your board.")) capture("discard")
}
for (const type of ["screen", "finish", "pick", "full-page", "retry-queue"]) $(type).onclick = () => capture(type)
$("clear-queue").onclick = () => {
  if (confirm("Clear all pending offline clips?")) capture("clear-queue")
}
chrome.storage.onChanged.addListener((changes, area) => {
  if (area !== "local") return
  if (changes.recentClips) renderRecent(changes.recentClips.newValue || [])
  if (changes.queue) queueState()
  if (changes.flow && !working && usable) recording()
})
chrome.commands.getAll().then(commands => {
  $("hotkey").textContent = commands.find(c => c.name === "record-flow-step")?.shortcut || ""
})
loadMetadata().catch(error => status(error.message)).then(load)
store.get("recentClips").then(({recentClips = []}) => renderRecent(recentClips))
loadPreview().catch(() => {})
