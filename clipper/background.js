const store = chrome.storage.local
store.setAccessLevel({accessLevel: "TRUSTED_CONTEXTS"})
chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.removeAll(() => {
    chrome.contextMenus.create({id:"save-image", title:"Save image to Pour", contexts:["image"]})
    chrome.contextMenus.create({id:"save-quote", title:"Save selection as Pour quote", contexts:["selection"]})
  })
})
async function connection() {
  const {token, port = 4190} = await store.get(["token", "port"])
  if (!token) throw new Error("Enter the token from your Pour library.")
  if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error("Choose a valid local port.")
  return {token, port}
}
async function api(route, body, destination) {
  const {token, port} = destination || await connection()
  let response
  try {
    response = await fetch("http://127.0.0.1:" + port + "/api/" + route, {
      method: body ? "POST" : "GET",
      headers: {Authorization: "Bearer " + token, "Content-Type": "application/json"},
      body: body && JSON.stringify(body),
      credentials: "omit",
      redirect: "error",
      signal: AbortSignal.timeout(28000)
    })
  } catch {
    throw Object.assign(new Error("Can’t reach Pour on port " + port + ". Check the daemon and port."), {code:"offline"})
  }
  if (response.status === 401 || response.status === 403) {
    throw Object.assign(new Error("Pour rejected the token. Check clipper.token."), {code:"unauthorized"})
  }
  const data = await response.json().catch(() => null)
  if (!response.ok || !data) throw new Error(data?.message || "Pour returned " + response.status + ".")
  return data
}
async function currentTab() {
  const [tab] = await chrome.tabs.query({active:true, lastFocusedWindow:true})
  if (!tab?.id || !/^https?:/.test(tab.url || "")) throw new Error("Open a web page and invoke Pour from that tab.")
  return tab
}
function meta(tab, board) {
  return {board, title:tab.title || "Untitled", source_url:tab.url || "", tags:[]}
}
async function imageData(src) {
  if (/^data:image\/[^,]+;base64,[A-Za-z0-9+/=]+$/.test(src)) return src
  const blob = await (await fetch(src)).blob()
  const bytes = new Uint8Array(await blob.arrayBuffer())
  let encoded = ""
  for (let offset = 0; offset < bytes.length; offset += 24576) {
    encoded += btoa(String.fromCharCode(...bytes.subarray(offset, offset + 24576)))
  }
  return "data:" + blob.type.split(";")[0] + ";base64," + encoded
}
async function clipImage(src, payload, destination) {
  if (/^https?:\/\//i.test(src)) payload.url = src
  else if (/^data:image\//i.test(src)) payload.data_url = await imageData(src)
  else throw new Error("This image is local to the page. Clip a visible screenshot instead.")
  await api("clip", payload, destination)
}
async function saveImages(message, board) {
  const {images, tab} = message
  if (!Array.isArray(images) || !images.length || images.length > 30) throw new Error("Choose up to 30 images.")
  const destination = await connection()
  const saved = []
  let failure = ""
  for (const [index, image] of images.entries()) {
    chrome.runtime.sendMessage({type:"harvest-progress", current:index + 1, total:images.length}).catch(() => {})
    try {
      await clipImage(image.src, {...meta(tab, board), title:image.label || tab.title || "Untitled"}, destination)
      saved.push(index)
    } catch (error) {
      failure ||= error.message
      if (error.code === "offline" || error.code === "unauthorized") {
        failure = error.message
        break
      }
    }
  }
  const summary = "Saved " + saved.length + " of " + images.length + " to " + board + "."
  return {saved, message:failure ? summary + " " + failure : summary}
}
async function run(message) {
  const {board, flow} = await store.get(["board", "flow"])
  if (message.type === "boards") {
    const result = await api("boards")
    if (!Array.isArray(result.boards)) throw new Error("Invalid board list.")
    return result.boards.map(({slug, title}) => ({slug,title}))
  }
  if (message.type === "discard") {
    await store.remove("flow")
    return "Recording ended. Saved screens remain in Pour."
  }
  if (!board) throw new Error("Choose a board in Pour Clipper first.")
  if (message.type === "quote") {
    await api("note", {board, text:message.text, author:message.tab?.title || "", source_url:message.tab?.url || "", tags:[]})
    return "Quote saved to " + board + "."
  }
  if (message.type === "harvest-save") return saveImages(message, board)
  if (message.type === "start") {
    if (flow) throw new Error("A flow is already open.")
    const title = message.title.trim()
    const app_name = message.app.trim()
    if (!title || !app_name) throw new Error("Name the flow and the app.")
    const slug = (title.toLowerCase().replace(/[^a-z0-9]+/g, "-").slice(0, 60).replace(/^-|-$/g, "") || "flow") + "-" + Date.now().toString(36)
    await store.set({flow: {board, slug, title, app_name, steps:[]}})
    return "Flow started."
  }
  if (message.type === "finish") {
    if (!flow?.steps.length) throw new Error("Capture at least one step.")
    await api("flow", flow)
    await store.remove("flow")
    return "Saved “" + flow.title + "” to " + flow.board + "."
  }
  if (message.type === "image") {
    await clipImage(message.src, meta(message.tab, board))
    return "Image saved to " + board + "."
  }
  if (message.type === "step" && !flow) throw new Error("Start a flow in Pour Clipper first.")
  const tab = await currentTab()
  if (message.type === "guide") {
    const [{result:styleguide}] = await chrome.scripting.executeScript({target:{tabId:tab.id}, files:["content.js"]})
    if (!styleguide) throw new Error("This page cannot be inspected.")
    await api("styleguide", {...meta(tab, board), styleguide})
    return "Style guide saved to " + board + "."
  }
  if (!["screen", "step"].includes(message.type)) throw new Error("Unknown capture action.")
  const step = message.type === "step"
  const target = step ? flow.board : board
  const data_url = await chrome.tabs.captureVisibleTab(tab.windowId, {format:"png"})
  const after = await currentTab()
  if (tab.id !== after.id || tab.url !== after.url) throw new Error("The tab changed. Try capturing again.")
  const payload = {...meta(tab, target), data_url}
  if (step && message.screen) payload.title = message.screen
  const {item} = await api("clip", payload)
  if (!step) return "Screenshot saved to " + target + "."
  if (!item?.id) throw new Error("Pour didn’t return the captured screen ID.")
  flow.steps.push({item_id:item.id, screen_name:message.screen || tab.title || "", caption:message.caption || "", interaction:""})
  await store.set({flow})
  return "Step " + flow.steps.length + " captured."
}
let busy = false
async function capture(message) {
  if (busy) return {error:"Wait for the current capture to finish."}
  busy = true
  try {
    const result = await run(message)
    if (message.type !== "boards") {
      const partial = message.type === "harvest-save" && result.saved.length !== message.images.length
      await store.set({lastMessage:result.message || result})
      await chrome.action.setBadgeText({text:partial ? "!" : message.type === "start" || message.type === "step" ? "●" : "✓"})
    }
    return {result}
  } catch (error) {
    if (message.type !== "boards") {
      await store.set({lastMessage:error.message})
      await chrome.action.setBadgeText({text:"!"})
    }
    return {error:error.message}
  } finally {
    busy = false
  }
}
chrome.runtime.onMessage.addListener((message, sender, respond) => {
  if (sender.url !== chrome.runtime.getURL("popup.html")) return false
  capture(message).then(respond)
  return true
})
chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "save-image") capture({type:"image", src:info.srcUrl, tab})
  if (info.menuItemId === "save-quote") capture({type:"quote", text:info.selectionText, tab})
})
chrome.commands.onCommand.addListener(command => {
  if (command === "capture-step") capture({type:"step"})
})
