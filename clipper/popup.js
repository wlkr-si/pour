const $ = id => document.getElementById(id)
const store = chrome.storage.local
let connected = false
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
async function recording() {
  const {flow} = await store.get("flow")
  $("new-flow").hidden = Boolean(flow)
  $("recording").hidden = !flow
  $("board").disabled = Boolean(flow)
  const n = flow?.steps.length || 0
  $("count").textContent = flow ? n + (n === 1 ? " step" : " steps") : ""
  $("summary").textContent = flow ? flow.title + " · " + flow.app_name : ""
  $("finish").disabled = !n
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
