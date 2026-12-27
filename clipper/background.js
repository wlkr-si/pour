const store = chrome.storage.local
const session = chrome.storage.session
const queueLimit = 8
const queueBytes = 8 * 1024 * 1024
const pixelLimit = 39_999_999
const sliceLimit = 8
store.setAccessLevel({accessLevel:"TRUSTED_CONTEXTS"})

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.removeAll(() => {
    chrome.contextMenus.create({id:"save-image", title:"Save image to Pour", contexts:["image"]})
    chrome.contextMenus.create({id:"save-quote", title:"Save selection as Pour quote", contexts:["selection"]})
  })
  updateBadge()
})
chrome.runtime.onStartup.addListener(() => updateBadge())

async function connection() {
  const {token, port = 4190} = await store.get(["token", "port"])
  if (!token) throw new Error("Enter the token from your Pour library.")
  if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error("Choose a valid local port.")
  return {token, port}
}

async function api(route, body, destination = null) {
  const {token, port} = destination || await connection()
  const url = new URL("/api/" + route, "http://127.0.0.1:" + port)
  const json = body && JSON.stringify(body)
  if (json && new TextEncoder().encode(json).length > 32_000_000) {
    throw new Error("This clip is too large for Pour. Capture a smaller region.")
  }
  let response
  try {
    response = await fetch(url, {
      method:body ? "POST" : "GET",
      headers:{Authorization:"Bearer " + token, "Content-Type":"application/json"},
      body:json,
      credentials:"omit",
      redirect:"manual",
      signal:AbortSignal.timeout(28000)
    })
  } catch (error) {
    if (error.name === "TimeoutError") throw new Error("Pour took too long to respond. Check your board before trying again.")
    if (!(error instanceof TypeError)) throw error
    throw Object.assign(new Error("Can’t reach Pour on port " + port + "."), {code:"offline"})
  }
  if (response.type === "opaqueredirect" || (response.status >= 300 && response.status < 400)) {
    throw new Error("Pour returned a redirect. Check the local port.")
  }
  if (response.status === 401 || response.status === 403) {
    throw Object.assign(new Error("Pour rejected the token. Check clipper.token."), {code:"unauthorized"})
  }
  const data = await response.json().catch(() => null)
  if (!response.ok || !data) throw new Error(data?.message || "Pour returned " + response.status + ".")
  return data
}

async function save(route, payload, destination, step) {
  try {
    const data = await api(route, payload, destination)
    return {data}
  } catch (error) {
    if (error.code !== "offline") throw error
    const {queue = []} = await store.get("queue")
    const entry = {route, payload, port:destination.port, step}
    const next = [...queue, entry]
    if (next.length > queueLimit || new TextEncoder().encode(JSON.stringify(next)).length > queueBytes) {
      throw Object.assign(new Error("The clip doesn’t fit in the offline queue. Retry or clear queued clips, or capture a smaller region."), {code:"queue-full"})
    }
    await store.set({queue:next})
    return {queued:true}
  }
}

function recordStep(flow, step, item) {
  if (!item?.id) throw new Error("Pour didn’t return the captured screen ID.")
  return {...flow, steps:[...flow.steps, {item_id:item.id, screen_name:step.name, caption:step.caption, interaction:""}]}
}

async function retryQueue() {
  let {queue = [], flow} = await store.get(["queue", "flow"])
  if (!queue.length) return "The queue is empty."
  const destination = await connection()
  let count = 0
  for (const entry of queue) {
    if (entry.port !== destination.port) throw new Error("Reconnect to port " + entry.port + " to retry these clips.")
    let data
    try {
      data = await api(entry.route, entry.payload, destination)
    } catch (error) {
      if (!count) throw error
      throw new Error("Retried " + count + ". " + error.message)
    }
    count++
    const changes = {queue:queue.slice(count)}
    if (entry.step && entry.step.slug === flow?.slug) {
      flow = recordStep(flow, entry.step, data.item)
      changes.flow = flow
    }
    await store.set(changes)
  }
  return "Retried " + count + (count === 1 ? " clip." : " clips.")
}

async function currentTab() {
  const [tab] = await chrome.tabs.query({active:true, lastFocusedWindow:true})
  if (tab?.id == null || !/^https?:/.test(tab.url || "")) throw new Error("Open a web page and invoke Pour from that tab.")
  return tab
}

async function ensureActive(tab) {
  const [active] = await chrome.tabs.query({active:true, windowId:tab.windowId})
  if (tab.id !== active?.id || tab.url !== active.url) throw new Error("The tab changed. Try capturing again.")
}

function meta(tab, board) {
  return {board, title:tab.title || "Untitled", source_url:tab.url || "", tags:[]}
}

function base64(bytes) {
  let encoded = ""
  for (let offset = 0; offset < bytes.length; offset += 24576) {
    encoded += btoa(String.fromCharCode(...bytes.subarray(offset, offset + 24576)))
  }
  return encoded
}

async function pngData(canvas) {
  const blob = await canvas.convertToBlob({type:"image/png"})
  if (blob.size > 23_900_000) throw new Error("This PNG is too large for Pour. Capture a smaller region.")
  return "data:image/png;base64," + base64(new Uint8Array(await blob.arrayBuffer()))
}

async function pageScript(tab) {
  const [{documentId}] = await chrome.scripting.executeScript({target:{tabId:tab.id}, files:["content.js"]})
  return {id:tab.id, documentId}
}

async function pageAction(page, type, fields) {
  const reply = await chrome.tabs.sendMessage(page.id, {type, ...fields}, {documentId:page.documentId})
  if (reply.error) throw new Error(reply.error)
  return reply.result
}

async function cancelPicker() {
  const {picker} = await session.get("picker")
  if (!picker) return
  await session.remove("picker")
  await pageAction(picker.page, "picker-close").catch(() => {})
}

async function openPicker(tab, board, port) {
  await cancelPicker()
  const page = await pageScript(tab)
  const font = await fetch(chrome.runtime.getURL("fonts/geist-mono-400.woff2"))
  const picker = {page, tab, board, port, id:crypto.randomUUID()}
  await session.set({picker})
  try {
    await pageAction(page, "picker-open", {id:picker.id, font:base64(new Uint8Array(await font.arrayBuffer()))})
  } catch (error) {
    await cancelPicker()
    throw error
  }
  return "Click an element or drag a region. Escape cancels."
}

let nextScreenshot = 0
async function screenshot(tab, verify) {
  const wait = nextScreenshot - Date.now()
  if (wait > 0) await new Promise(resolve => setTimeout(resolve, wait))
  await ensureActive(tab)
  await verify?.()
  nextScreenshot = Date.now() + 550
  const url = await chrome.tabs.captureVisibleTab(tab.windowId, {format:"png"})
  await ensureActive(tab)
  await verify?.()
  return url
}

async function bitmap(url) {
  return createImageBitmap(await (await fetch(url)).blob())
}

async function crop(picker, rect, viewport) {
  const verify = async () => {
    const actual = await pageAction(picker.page, "picker-viewport")
    if (Object.keys(viewport).some(key => viewport[key] !== actual[key])) {
      throw new Error("The viewport changed. Pick the region again.")
    }
  }
  const image = await bitmap(await screenshot(picker.tab, verify))
  try {
    const scaleX = Math.abs(image.width - viewport.width * viewport.dpr) <= 1 ? viewport.dpr : image.width / viewport.width
    const scaleY = Math.abs(image.height - viewport.height * viewport.dpr) <= 1 ? viewport.dpr : image.height / viewport.height
    const x = Math.max(0, Math.round(rect.x * scaleX))
    const y = Math.max(0, Math.round(rect.y * scaleY))
    const width = Math.min(image.width, Math.round((rect.x + rect.width) * scaleX)) - x
    const height = Math.min(image.height, Math.round((rect.y + rect.height) * scaleY)) - y
    if (width < 1 || height < 1 || width * height > pixelLimit) throw new Error("Choose a smaller region.")
    const canvas = new OffscreenCanvas(width, height)
    canvas.getContext("2d").drawImage(image, x, y, width, height, 0, 0, width, height)
    return await pngData(canvas)
  } finally {
    image.close()
  }
}

async function fullPage(tab) {
  const page = await pageScript(tab)
  let canvas, context, height, width, scale, limited, covered = 0
  try {
    const first = await pageAction(page, "stitch-start")
    let slice = first
    for (let i = 0; i < sliceLimit; i++) {
      const image = await bitmap(await screenshot(tab))
      try {
        if (!canvas) {
          const scaleX = image.width / first.viewportWidth
          scale = Math.abs(image.height - first.viewportHeight * first.dpr) <= 1 ? first.dpr : image.height / first.viewportHeight
          width = Math.min(image.width, Math.round(first.width * scaleX))
          const pagePixels = Math.round(first.pageHeight * scale)
          height = Math.min(pagePixels, Math.floor(first.height * scale) * sliceLimit, Math.floor(pixelLimit / width), 32767)
          limited = height < pagePixels
          if (width < 1 || height < 1 || width > 32767) throw new Error("The viewport is too large to stitch.")
          canvas = new OffscreenCanvas(width, height)
          context = canvas.getContext("2d")
        }
        if (slice.viewportWidth !== first.viewportWidth || slice.viewportHeight !== first.viewportHeight ||
            slice.width !== first.width || slice.height !== first.height || slice.dpr !== first.dpr ||
            image.width < width) throw new Error("The viewport changed. Try capturing again.")
        const top = Math.round(slice.top * scale)
        const viewportPixels = Math.min(image.height, Math.round(slice.height * scale))
        const rows = Math.min(height - covered, top + viewportPixels - covered)
        if (top > covered || rows <= 0) throw new Error("The page moved during capture. Try capturing again.")
        context.drawImage(image, 0, covered - top, width, rows, 0, covered, width, rows)
        covered += rows
      } finally {
        image.close()
      }
      if (covered === height) break
      if (i + 1 < sliceLimit) slice = await pageAction(page, "stitch-next", {top:covered / scale})
    }
    if (covered !== height) throw new Error("The page moved during capture. Try capturing again.")
  } finally {
    await pageAction(page, "stitch-stop").catch(() => {})
  }
  return {dataURL:await pngData(canvas), limited}
}

async function clipImage(src, payload, destination) {
  if (/^https?:\/\//i.test(src)) payload.url = src
  else if (/^data:image\/[^,]+;base64,[A-Za-z0-9+/=]+$/i.test(src)) payload.data_url = src
  else throw new Error("This image is local to the page. Clip a visible screenshot instead.")
  return save("clip", payload, destination)
}

async function saveImages(message, board, destination) {
  const {images, tab} = message
  if (!Array.isArray(images) || !images.length || images.length > 30) throw new Error("Choose up to 30 images.")
  const saved = [], queued = []
  let failure = ""
  for (const [index, image] of images.entries()) {
    chrome.runtime.sendMessage({type:"harvest-progress", current:index + 1, total:images.length}).catch(() => {})
    try {
      const result = await clipImage(image.src, {...meta(tab, board), title:image.label || tab.title || "Untitled"}, destination)
      if (result.queued) queued.push(index)
      else saved.push(index)
    } catch (error) {
      failure ||= error.message
      if (["offline", "unauthorized", "queue-full"].includes(error.code)) break
    }
  }
  const summary = "Saved " + saved.length + " of " + images.length + " to " + board + "." +
    (queued.length ? " Queued " + queued.length + " offline." : "")
  return {saved, queued, message:failure ? summary + " " + failure : summary}
}

async function run(message, picker) {
  const {board, flow, queue = []} = await store.get(["board", "flow", "queue"])
  const {type} = message
  if (type === "clear-queue") {
    await store.remove("queue")
    return "Offline queue cleared."
  }
  if (type === "retry-queue") return retryQueue()
  if (type === "discard") {
    await store.remove("flow")
    return "Recording ended. Screens already captured stay on their board."
  }
  if (!board && !picker?.board) throw new Error("Choose a board in Pour Clipper first.")
  if (type === "start") {
    if (flow) throw new Error("A flow is already open.")
    const title = message.title.trim()
    const app_name = message.app.trim()
    if (!title || !app_name) throw new Error("Name the flow and the app.")
    const slug = (title.toLowerCase().replace(/[^a-z0-9]+/g, "-").slice(0, 60).replace(/^-|-$/g, "") || "flow") + "-" + Date.now().toString(36)
    await store.set({flow:{board, slug, title, app_name, steps:[]}})
    return "Flow started."
  }

  const destination = await connection()
  if (picker && picker.port !== destination.port) throw new Error("The local port changed. Pick the region again.")
  if (type === "quote") {
    const {queued} = await save("note", {board, text:message.text, author:message.tab?.title || "", source_url:message.tab?.url || "", tags:[]}, destination)
    return queued ? "Quote queued offline." : "Quote saved to " + board + "."
  }
  if (type === "harvest-save") return saveImages(message, board, destination)
  if (type === "image") {
    const {queued} = await clipImage(message.src, meta(message.tab, board), destination)
    return queued ? "Image queued offline." : "Image saved to " + board + "."
  }

  const step = type === "step"
  if (step && !flow) throw new Error("Start a flow in Pour Clipper first.")
  if ((step || type === "finish") && queue.some(entry => entry.step && entry.step.slug === flow?.slug)) {
    throw new Error("Retry or clear the queued step before continuing this flow.")
  }
  if (type === "finish") {
    if (!flow?.steps.length) throw new Error("Capture at least one step.")
    await api("flow", flow, destination)
    await store.remove("flow")
    return "Saved “" + flow.title + "” to " + flow.board + "."
  }

  const tab = picker?.tab || message.invokedTab || await currentTab()
  if (type === "pick") return openPicker(tab, board, destination.port)
  await cancelPicker()
  if (type === "guide") {
    const [{result:styleguide}] = await chrome.scripting.executeScript({target:{tabId:tab.id}, files:["styleguide.js"]})
    if (!styleguide) throw new Error("This page cannot be inspected.")
    await api("styleguide", {...meta(tab, board), styleguide}, destination)
    return "Style guide saved to " + board + "."
  }
  if (!["screen", "step", "full-page", "picker-result"].includes(type)) throw new Error("Unknown capture action.")
  const target = picker?.board || (step ? flow.board : board)
  const payload = meta(tab, target)
  let extent = ""
  if (picker) payload.data_url = await crop(picker, message.rect, message.viewport)
  else if (type === "full-page") {
    const {dataURL, limited} = await fullPage(tab)
    payload.data_url = dataURL
    if (limited) extent = " The page exceeded the capture limit. The screenshot covers the top of the page."
  } else payload.data_url = await screenshot(tab)
  if (step && message.screen) payload.title = message.screen
  const info = step ? {slug:flow.slug, name:message.screen || tab.title || "", caption:message.caption || ""} : undefined
  const {data, queued} = await save("clip", payload, destination, info)
  if (queued) return step ? "Flow step queued offline." : "Screenshot queued offline." + extent
  if (!step) return "Screenshot saved to " + target + "." + extent
  const updated = recordStep(flow, info, data.item)
  await store.set({flow:updated})
  return "Step " + updated.steps.length + " captured."
}

async function updateBadge(failed = false) {
  const {queue = [], flow} = await store.get(["queue", "flow"])
  await chrome.action.setBadgeBackgroundColor({color:"#3D3D40"})
  await chrome.action.setBadgeText({text:queue.length ? String(queue.length) : failed ? "!" : flow ? "●" : ""})
}

let busy = false
async function capture(message, sender) {
  if (busy) return {error:"Wait for the current capture to finish."}
  busy = true
  try {
    let picker
    if (message.type === "picker-result") {
      picker = (await session.get("picker")).picker
      if (!picker || picker.id !== message.id || picker.page.documentId !== sender?.documentId ||
          picker.page.id !== sender?.tab?.id || picker.tab.url !== sender?.url) {
        return {error:"This picker is no longer active."}
      }
      await session.remove("picker")
    }
    const result = picker && !message.rect ? "Selection cancelled." : await run(message, picker)
    await store.set({lastMessage:result.message || result})
    await updateBadge()
    return {result}
  } catch (error) {
    await store.set({lastMessage:error.message})
    await updateBadge(true)
    return {error:error.message, code:error.code}
  } finally {
    busy = false
  }
}

async function boards() {
  try {
    const result = await api("boards")
    if (!Array.isArray(result.boards)) throw new Error("Invalid board list.")
    return {result:result.boards.map(({slug, title}) => ({slug, title}))}
  } catch (error) {
    return {error:error.message, code:error.code}
  }
}

chrome.runtime.onMessage.addListener((message, sender, respond) => {
  if (sender.id !== chrome.runtime.id) return false
  const fromPopup = sender.url === chrome.runtime.getURL("popup.html")
  if (message.type === "picker-result" ? !sender.tab : !fromPopup) return false
  const action = message.type === "boards" ? boards() : capture(message, sender)
  action.then(respond)
  return true
})
chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "save-image") capture({type:"image", src:info.srcUrl, tab})
  if (info.menuItemId === "save-quote") capture({type:"quote", text:info.selectionText, tab})
})
chrome.commands.onCommand.addListener((command, invokedTab) => {
  const type = {"quick-capture":"screen", "pick-region":"pick", "record-flow-step":"step"}[command]
  if (type) capture({type, invokedTab})
})
