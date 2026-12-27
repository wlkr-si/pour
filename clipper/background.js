importScripts("styleguide.js")

const store = chrome.storage.local
const session = chrome.storage.session
const recentLimit = 8
const queueLimit = 8
const queueBytes = 8 * 1024 * 1024
const pixelLimit = 39_999_999
const sliceLimit = 8
const hostLimit = 50
const stepFields = {screen_name:120, caption:300, interaction:120}
store.setAccessLevel({accessLevel:"TRUSTED_CONTEXTS"})

function serial() {
  let pending = Promise.resolve()
  return task => {
    const next = pending.then(task)
    pending = next.catch(() => {})
    return next
  }
}

const serializeCapture = serial()
const serializeMetadata = serial()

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

async function recordClip({id = crypto.randomUUID(), route, payload, port}, status, changes = {}) {
  const {recentClips = []} = await store.get("recentClips")
  const {board} = payload
  const svg = route === "clip" && (/^data:image\/svg\+xml/i.test(payload.data_url) || /\.svg(?:[?#]|$)/i.test(payload.url))
  const kind = route === "note" ? "quote" : svg ? "svg" : route
  const source = route === "flow" ? (await currentTab().catch(() => null))?.url : payload.source_url
  const page = /^https?:\/\//i.test(source || "") && new URL(source)
  const privateText = /bearer(?:\s|%20)+|authorization\s*:|data:image\/|<svg\b|[a-f0-9]{64}/i
  const url = page && !privateText.test(page.pathname) ? page.origin + page.pathname : ""
  const text = (route === "note" ? payload.text : payload.title) || ""
  const title = privateText.test(text) || /https?:\/\/\S*[?#]/i.test(text)
    ? "Untitled" : text.trim().replace(/\s+/g, " ").slice(0, 120)
  const clip = {id, kind, title, board, port, url, status, at:Date.now()}
  const next = [clip, ...recentClips.filter(item => item.id !== id)].slice(0, recentLimit)
  await store.set({...changes, recentClips:next})
}

async function save(route, payload, destination, step) {
  const entry = {id:crypto.randomUUID(), route, payload, port:destination.port, step}
  let data
  try {
    data = await api(route, payload, destination)
  } catch (error) {
    if (error.code !== "offline" || !["clip", "note"].includes(route)) throw error
    const {queue = []} = await store.get("queue")
    const next = [...queue, entry]
    if (next.length > queueLimit || new TextEncoder().encode(JSON.stringify(next)).length > queueBytes) {
      throw Object.assign(new Error("The clip doesn’t fit in the offline queue. Retry or clear queued clips, or capture a smaller region."), {code:"queue-full"})
    }
    await recordClip(entry, "queued", {queue:next})
    return {queued:true}
  }
  await recordClip(entry, "saved")
  return {data}
}

function recordStep(flow, step, item) {
  if (!item?.id) throw new Error("Pour didn’t return the captured screen ID.")
  return {...flow, steps:[...flow.steps, {
    key:crypto.randomUUID(), item_id:item.id, screen_name:step.name, caption:step.caption, interaction:""
  }]}
}

async function editStep(message) {
  const {flow} = await store.get("flow")
  const index = flow?.slug === message.slug ?
    flow.steps.findIndex((step, position) => (step.key ?? position + ":" + step.item_id) === message.key) : -1
  if (index < 0) throw new Error("This step is no longer in the recording.")
  if (message.type === "remove-step") flow.steps.splice(index, 1)
  else {
    if (!Object.hasOwn(stepFields, message.field) || typeof message.value !== "string") throw new Error("Invalid step field.")
    flow.steps[index][message.field] = message.value.slice(0, stepFields[message.field])
  }
  await store.set({flow})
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
    await recordClip(entry, "saved", changes)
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

function hostname(url) {
  return /^https?:\/\//i.test(url || "") ? new URL(url).hostname : ""
}

function parseMetadata({tags = "", section = ""} = {}) {
  const values = tags.trim().split(",").map(tag => tag.trim()).filter(Boolean)
  section = section.trim()
  if (values.some(tag => tag.startsWith("--")) || section.startsWith("--")) {
    throw new Error("Tags and section can’t start with --.")
  }
  return {tags:[...new Set(values)], section}
}

function siteMetadata(url, fields, remember = false) {
  return serializeMetadata(async () => {
    const host = hostname(url)
    const supplied = fields === undefined ? null : parseMetadata(fields)
    if (!host) return supplied || parseMetadata()
    const {siteMetadata:sites = []} = await store.get("siteMetadata")
    const index = sites.findIndex(site => site.hostname === host)
    const saved = sites[index]
    const metadata = supplied || (saved && {tags:saved.tags, section:saved.section}) || parseMetadata()
    if (remember || index > 0) {
      if (index === 0 && JSON.stringify({hostname:host, ...metadata}) === JSON.stringify(saved)) return metadata
      const next = sites.filter(site => site.hostname !== host)
      if (metadata.tags.length || metadata.section) next.unshift({hostname:host, ...metadata})
      if (saved || next.length) await store.set({siteMetadata:next.slice(0, hostLimit)})
    }
    return metadata
  })
}

function meta(tab, board, metadata) {
  return {board, title:tab.title || "Untitled", source_url:tab.url || "", ...metadata}
}

function clipCaption(rationale, tab) {
  if (rationale === undefined) return ""
  const caption = rationale.text.trim()
  if (caption.startsWith("--")) throw new Error("Rationale can’t start with --.")
  if (new TextEncoder().encode(caption).length > 2048) throw new Error("Keep the rationale within 2,048 bytes.")
  if (rationale.tabId !== tab.id || rationale.url !== tab.url) throw new Error("The page changed. Reopen Pour to add a rationale.")
  return caption
}

async function pageStyles(tab, preview = false) {
  const [{result}] = await chrome.scripting.executeScript({target:{tabId:tab.id}, func:extractStyles, args:[preview]})
  return result
}

async function pagePreview() {
  try {
    const tab = await currentTab()
    const styles = await pageStyles(tab, true)
    await ensureActive(tab)
    return styles
  } catch {
    return null
  }
}

async function inspectGuide(tab) {
  const styles = await pageStyles(tab)
  if (!styles) throw new Error("This page cannot be inspected.")
  await ensureActive(tab)
  return {...styles, tab:{id:tab.id, windowId:tab.windowId, url:tab.url}}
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

async function openPicker(tab, board, port, metadata, caption) {
  await cancelPicker()
  const page = await pageScript(tab)
  const font = await fetch(chrome.runtime.getURL("fonts/geist-mono-400.woff2"))
  const picker = {page, tab, board, port, metadata, caption, id:crypto.randomUUID()}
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
  const caption = clipCaption(message.rationale, tab)
  if (caption) await ensureActive(tab)
  const metadata = await siteMetadata(tab.url, message.metadata, message.metadata !== undefined)
  const saved = [], queued = []
  let failure = ""
  for (const [index, image] of images.entries()) {
    chrome.runtime.sendMessage({type:"harvest-progress", current:index + 1, total:images.length}).catch(() => {})
    try {
      const result = await clipImage(image.src, {...meta(tab, board, metadata), caption, title:image.label || tab.title || "Untitled"}, destination)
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
    const {recentClips = []} = await store.get("recentClips")
    await store.set({queue:[], recentClips:recentClips.filter(clip => clip.status !== "queued")})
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
    if (message.tab.id != null) await ensureActive(message.tab)
    const metadata = await siteMetadata(message.tab.url, message.metadata, message.metadata !== undefined)
    const author = message.author ?? message.tab.title ?? ""
    const {queued} = await save("note", {...meta(message.tab, board, metadata), text:message.text, author}, destination)
    return queued ? "Quote queued offline." : "Quote saved to " + board + "."
  }
  if (type === "harvest-save") return saveImages(message, board, destination)
  if (type === "image") {
    const {queued} = await clipImage(message.src, meta(message.tab, board, await siteMetadata(message.tab.url)), destination)
    return queued ? "Image queued offline." : "Image saved to " + board + "."
  }

  const step = type === "step"
  if (step && !flow) throw new Error("Start a flow in Pour Clipper first.")
  if ((step || type === "finish") && queue.some(entry => entry.step && entry.step.slug === flow?.slug)) {
    throw new Error("Retry or clear the queued step before continuing this flow.")
  }
  if (type === "finish") {
    if (!flow?.steps.length) throw new Error("Capture at least one step.")
    const steps = flow.steps.map(({item_id, screen_name, caption, interaction}) => ({
      item_id, screen_name:screen_name?.trim() || "", caption:caption?.trim() || "", interaction:interaction?.trim() || ""
    }))
    await save("flow", {...flow, steps}, destination)
    await store.remove("flow")
    return "Saved “" + flow.title + "” to " + flow.board + "."
  }

  const tab = picker?.tab || message.invokedTab || await currentTab()
  if (type === "guide" && message.tab && (tab.id !== message.tab.id || tab.url !== message.tab.url)) {
    throw new Error("The page changed. Reopen Pour to inspect its styles.")
  }
  const caption = picker?.caption ?? clipCaption(message.rationale, tab)
  const metadata = picker?.metadata ?? await siteMetadata(tab.url, message.metadata, message.metadata !== undefined)
  if (type === "pick") return openPicker(tab, board, destination.port, metadata, caption)
  await cancelPicker()
  if (type === "guide") {
    const styleguide = message.styleguide || (await inspectGuide(tab)).styleguide
    if (!styleguide.colors.length) throw new Error("Select at least one color to save the style guide.")
    await save("styleguide", {...meta(tab, board, metadata), styleguide}, destination)
    return "Style guide saved to " + board + "."
  }
  if (!["screen", "step", "full-page", "picker-result"].includes(type)) throw new Error("Unknown capture action.")
  const target = picker?.board || (step ? flow.board : board)
  const payload = {...meta(tab, target, metadata), caption}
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
    return await serializeCapture(async () => {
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
    })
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

async function harvestPage(kind) {
  const tab = await currentTab()
  const result = await pageAction(await pageScript(tab), "harvest-scan", {kind})
  if (result.tab.url !== tab.url) throw new Error("The tab changed. Harvest again.")
  await ensureActive(tab)
  return {...result, tab:{...result.tab, id:tab.id, windowId:tab.windowId}}
}

async function popupAction(message) {
  try {
    switch (message.type) {
      case "boards": return boards()
      case "page-preview": return {result:await pagePreview()}
      case "inspect-guide": return {result:await inspectGuide(await currentTab())}
      case "harvest-scan": return {result:await harvestPage(message.kind)}
      case "clear-recent": return {result:await serializeCapture(() => store.set({recentClips:[]}))}
      case "site-metadata": return {result:await siteMetadata(message.url, message.metadata, message.metadata !== undefined)}
      case "edit-step":
      case "remove-step": return {result:await serializeCapture(() => editStep(message))}
      default: return capture(message)
    }
  } catch (error) {
    return {error:error.message, code:error.code}
  }
}

chrome.runtime.onMessage.addListener((message, sender, respond) => {
  if (sender.id !== chrome.runtime.id) return false
  const fromPopup = sender.url === chrome.runtime.getURL("popup.html")
  if (message.type === "picker-result" ? !sender.tab : !fromPopup) return false
  const action = fromPopup ? popupAction(message) : capture(message, sender)
  action.then(respond)
  return true
})
chrome.contextMenus.onClicked.addListener((info, tab) => {
  const page = {url:info.pageUrl || tab?.url, title:tab?.title}
  if (info.menuItemId === "save-image") capture({type:"image", src:info.srcUrl, tab:page})
  if (info.menuItemId === "save-quote") capture({type:"quote", text:info.selectionText, tab:page})
})
chrome.commands.onCommand.addListener((command, invokedTab) => {
  const type = {"quick-capture":"screen", "pick-region":"pick", "record-flow-step":"step"}[command]
  if (type) capture({type, invokedTab})
})
