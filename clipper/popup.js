const $ = id => document.getElementById(id)
const store = chrome.storage.local
let connected = false
let harvestedTab, savingImages = false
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
  if (reply.error) throw new Error(reply.error)
  return reply.result
}
function primaryCapture() {
  const selected = !$("save-selected").disabled
  const recording = !$("recording").hidden
  $("save-selected").classList.toggle("primary", selected)
  $("screen").classList.toggle("primary", !selected && !recording)
  $("step").classList.toggle("primary", !selected && recording)
}
async function recording() {
  const {flow} = await store.get("flow")
  $("new-flow").hidden = Boolean(flow)
  $("recording").hidden = !flow
  $("board").disabled = Boolean(flow)
  const n = flow?.steps.length || 0
  $("count").textContent = flow ? n + (n === 1 ? " step" : " steps") : ""
  $("summary").textContent = flow ? flow.title + " · " + flow.app_name : ""
  $("finish").disabled = !n
  primaryCapture()
  await chrome.action.setBadgeText({text: flow ? "●" : ""})
}
async function load() {
  connected = false
  $("tools").disabled = true
  $("connect").disabled = true
  $("connection").textContent = "Connecting…"
  $("connection").classList.remove("online")
  try {
    const {port = 4190, token, board, flow, lastMessage} = await store.get(["port", "token", "board", "flow", "lastMessage"])
    $("port").value = port
    $("token").placeholder = token ? "Saved on this device" : "Paste your token"
    $("token").required = !token
    const boards = await send("boards")
    $("connection").textContent = "Connected"
    $("connection").classList.add("online")
    $("board").replaceChildren(...boards.map(b => new Option(b.title || b.slug, b.slug)))
    if (!boards.length) throw new Error("Create a board in Pour, then reconnect.")
    if (flow && !boards.some(b => b.slug === flow.board)) {
      if (!confirm("This flow’s board is missing. Stop recording and choose another board?")) throw new Error("Restore the board, then reconnect.")
      await send("discard")
    }
    const selected = boards.find(b => b.slug === (flow?.board || board)) || boards[0]
    $("board").value = selected.slug
    await store.set({board:selected.slug})
    connected = true
    await recording()
    configure(false)
    status(lastMessage)
    await store.remove("lastMessage")
  } catch (error) {
    if (!$("connection").classList.contains("online")) $("connection").textContent = "Offline"
    status(error.message)
    configure(true)
  } finally {
    $("connect").disabled = false
    $("tools").disabled = !connected
  }
}
$("settings").onsubmit = async event => {
  event.preventDefault()
  const token = $("token").value.trim()
  const port = $("port").valueAsNumber
  const current = await store.get(["port","flow"])
  if (port !== (current.port || 4190)) {
    if (current.flow) return status("Finish or cancel your flow before changing ports.")
    if (!token) return status("Enter the token for the new port.")
  }
  await store.set(token ? {port, token} : {port})
  $("token").value = ""
  await load()
}
$("connection").onclick = () => configure($("settings").hidden || !connected)
$("board").onchange = async () => {
  $("tools").disabled = true
  await store.set({board:$("board").value})
  $("tools").disabled = false
}
function scanImages() {
  const images = []
  const seen = new Set()
  for (const image of document.images) {
    const src = image.currentSrc || image.src
    if (!/^(https?:\/\/|data:image\/)/i.test(src) || seen.has(src) || image.naturalWidth < 200 || image.naturalHeight < 200) continue
    if (!image.checkVisibility({opacityProperty:true, visibilityProperty:true, contentVisibilityAuto:true})) continue
    const {width, height, top, right, bottom, left} = image.getBoundingClientRect()
    if (!width || !height || top >= innerHeight || right <= 0 || bottom <= 0 || left >= innerWidth) continue
    seen.add(src)
    const label = image.alt.trim().slice(0, 120) || "Image " + (images.length + 1)
    images.push({src, label, width:image.naturalWidth, height:image.naturalHeight})
    if (images.length === 30) break
  }
  return {images, tab:{url:location.href, title:document.title}}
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
  $("harvest-results").hidden = !imageChoices.length
  $("harvest").setAttribute("aria-expanded", Boolean(imageChoices.length))
  primaryCapture()
}
$("harvest-images").onchange = updateHarvest
$("harvest").onclick = async () => {
  $("tools").disabled = $("connection").disabled = true
  status("")
  harvestStatus("Looking for images…")
  imageChoices = []
  $("harvest-images").replaceChildren()
  updateHarvest()
  try {
    const [tab] = await chrome.tabs.query({active:true, lastFocusedWindow:true})
    if (tab?.id == null || !/^https?:\/\//i.test(tab.url || "")) throw new Error("Open a web page to harvest images.")
    const [scan] = await chrome.scripting.executeScript({target:{tabId:tab.id}, func:scanImages})
    if (!scan?.result || scan.result.tab.url !== tab.url) throw new Error("The tab changed. Harvest again.")
    const {images, tab:source} = scan.result
    harvestedTab = source
    imageChoices = images.map(imageChoice)
    $("harvest-images").append(...imageChoices.map(({label}) => label))
    updateHarvest()
    harvestStatus(images.length ? "" : "No visible images at least 200 × 200 pixels.")
  } catch (error) {
    harvestStatus(error.message)
  } finally {
    $("tools").disabled = !connected
    $("connection").disabled = false
    const next = imageChoices[0]?.choice || $("harvest")
    next.focus()
  }
}
chrome.runtime.onMessage.addListener(message => {
  if (savingImages && message.type === "harvest-progress") {
    harvestStatus("Saving " + message.current + " of " + message.total + "…")
  }
})
$("save-selected").onclick = async () => {
  const selected = imageChoices.filter(({choice}) => choice.checked)
  if (!selected.length) return
  savingImages = true
  $("tools").disabled = $("connection").disabled = true
  harvestStatus("Saving " + selected.length + (selected.length === 1 ? " image…" : " images…"))
  try {
    const {saved, message} = await send("harvest-save", {tab:harvestedTab, images:selected.map(({image}) => image)})
    const completed = new Set(saved.map(index => selected[index]))
    for (const {label} of completed) label.remove()
    imageChoices = imageChoices.filter(choice => !completed.has(choice))
    updateHarvest()
    harvestStatus(message)
    await store.remove("lastMessage")
  } catch (error) {
    harvestStatus(error.message)
  } finally {
    savingImages = false
    $("tools").disabled = !connected
    $("connection").disabled = false
    const next = $("save-selected").disabled ? imageChoices[0]?.choice || $("harvest") : $("save-selected")
    next.focus()
  }
}
async function capture(type, fields = {}) {
  $("tools").disabled = $("connection").disabled = true
  status("Working…")
  try {
    const message = await send(type, fields)
    if (type === "step" || type === "discard" || type === "finish") {
      $("screen-name").value = $("caption").value = ""
    }
    if (type === "start") $("new-flow").reset()
    await recording()
    status(message)
    await store.remove("lastMessage")
  } catch (error) {
    status(error.message)
  } finally {
    $("tools").disabled = !connected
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
for (const type of ["screen", "guide", "finish"]) $(type).onclick = () => capture(type)
chrome.commands.getAll().then(commands => {
  $("hotkey").textContent = commands.find(c => c.name === "capture-step")?.shortcut || ""
})
load()
