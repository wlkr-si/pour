const $ = id => document.getElementById(id)
const store = chrome.storage.local
let usable = false
let working = false
let sourceTab, harvestedTab, savingImages = false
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
async function loadPreview() {
  const preview = await send("page-preview")
  if (!preview) return
  const {colors, fonts} = preview
  const family = fonts[0]?.match(/^"([^"]*)"|^'([^']*)'|^([^,]+)/)
  const font = (family?.[1] ?? family?.[2] ?? family?.[3] ?? "").trim()
  $("page-font").textContent = font
  $("page-font").title = font
  const feedback = $("palette-feedback")
  let copiedTimer
  const swatches = colors.filter(hex => /^#[0-9a-f]{6}$/.test(hex)).map(hex => {
    const swatch = document.createElement("button")
    swatch.type = "button"
    swatch.id = "swatch-" + hex.slice(1)
    swatch.title = hex
    swatch.setAttribute("aria-label", "Copy " + hex)
    swatch.style.setProperty("--swatch", hex)
    swatch.onclick = async () => {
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
    return swatch
  })
  $("page-swatches").replaceChildren(...swatches)
  $("page-preview").hidden = !font && !swatches.length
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
  const {tags, section} = await send("site-metadata", {url:tab.url})
  $("tags").value = tags.join(", ")
  $("section").value = section
  sourceTab = tab
  $("clip-metadata").hidden = false
}
for (const id of ["tags", "section"]) {
  $(id).oninput = () => {
    if (validMetadata()) send("site-metadata", {url:sourceTab.url, metadata:metadata()}).catch(error => status(error.message))
  }
}
$("rationale").oninput = validRationale
function primaryCapture() {
  const selected = !$("save-selected").disabled
  const recording = !$("recording").hidden
  $("save-selected").classList.toggle("primary", selected)
  $("screen").classList.toggle("primary", !selected && !recording)
  $("step").classList.toggle("primary", !selected && recording)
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
  if (flow && recorder.nextElementSibling !== $("screen")) $("tools").insertBefore(recorder, $("screen"))
  if (!flow && recorder.nextElementSibling) $("tools").append(recorder)
  $("new-flow").hidden = Boolean(flow)
  $("recording").hidden = !flow
  $("board").disabled = Boolean(flow)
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

async function load() {
  usable = false
  $("tools").disabled = true
  $("connect").disabled = true
  $("connection").textContent = "Connecting…"
  $("connection").classList.remove("online")
  const {port = 4190, token, board, flow, lastMessage} = await store.get(["port", "token", "board", "flow", "lastMessage"])
  $("port").value = port
  $("token").placeholder = token ? "Saved on this device" : "Paste your token"
  $("token").required = !token
  await queueState()
  try {
    const boards = await send("boards")
    $("connection").textContent = "Connected"
    $("connection").classList.add("online")
    $("board").replaceChildren(...boards.map(b => new Option(b.title || b.slug, b.slug)))
    if (!boards.length) throw new Error("Create a board in Pour, then reconnect.")
    let recordingFlow = flow
    if (recordingFlow && !boards.some(b => b.slug === recordingFlow.board)) {
      if (!confirm("This flow’s board is missing. Stop recording and choose another board?")) throw new Error("Restore the board, then reconnect.")
      await send("discard")
      recordingFlow = null
    }
    const selected = boards.find(b => b.slug === (recordingFlow?.board || board)) || boards[0]
    $("board").value = selected.slug
    await store.set({board:selected.slug})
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
      $("board").replaceChildren(new Option(flow?.board || board))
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
  $("tools").disabled = true
  await store.set({board:$("board").value})
  $("tools").disabled = false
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
    const {saved, queued, message} = await send("harvest-save", {
      tab:harvestedTab, images:selected.map(({image}) => image), metadata:metadata(), rationale:rationale()
    })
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
  const clips = ["screen", "step", "pick", "full-page"].includes(type)
  if (clips || type === "guide") {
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
    const message = await send(type, fields)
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
for (const type of ["screen", "guide", "finish", "pick", "full-page", "retry-queue"]) $(type).onclick = () => capture(type)
$("clear-queue").onclick = () => {
  if (confirm("Clear all pending offline clips?")) capture("clear-queue")
}
chrome.storage.onChanged.addListener((changes, area) => {
  if (area !== "local") return
  if (changes.queue) queueState()
  if (changes.flow && !working && usable) recording()
})
chrome.commands.getAll().then(commands => {
  $("hotkey").textContent = commands.find(c => c.name === "record-flow-step")?.shortcut || ""
})
load()
loadMetadata().catch(error => status(error.message))
loadPreview().catch(() => {})
