const byId = id => document.getElementById(id)
const valid = name => /^[a-z0-9_][a-z0-9_-]{1,22}[a-z0-9_]$/.test(name)

async function staticSite() {
  if (location.origin === "https://pour.sh") return false
  try {
    const response = await fetch("/api/config", {signal: AbortSignal.timeout(2000), cache:"no-store"})
    return response.ok && (await response.json()).static === true
  } catch {
    return false
  }
}

function routeLinks(isStatic) {
  if (isStatic) {
    for (const link of document.querySelectorAll('a[href^="/discover"], a[href="/claim"]')) {
      link.href = "https://pour.sh" + link.getAttribute("href")
    }
    for (const link of document.querySelectorAll('a[href="/download/mac"]')) {
      link.href = "https://github.com/wlkr-si/pour/releases"
      link.firstChild.textContent = "Mac releases ↗"
    }
    if (byId("claim")?.matches("form")) byId("claim").action = "https://pour.sh/claim"
  } else if (byId("boards")) collections()
  return isStatic
}

document.addEventListener("DOMContentLoaded", () => {
  const header = document.querySelector("header")
  const onScroll = () => header.classList.toggle("scrolled", scrollY > 0)
  onScroll()
  addEventListener("scroll", onScroll, {passive:true})
  const query = new URLSearchParams(location.search)
  const requested = query.get("handle") || query.get("name")
  const publicClaim = byId("public-claim")
  if (publicClaim) {
    if (requested && valid(requested)) {
      publicClaim.href += "?handle=" + requested
      for (const element of document.querySelectorAll("[data-name]")) element.textContent = requested
    }
  } else {
    const routes = staticSite().then(routeLinks)
    if (byId("handle")) claim(routes)
  }

  let timer
  function notify(message) {
    const notice = byId("notice")
    notice.textContent = message
    clearTimeout(timer)
    timer = setTimeout(() => notice.textContent = "", 2600)
  }
  for (const block of document.querySelectorAll("pre")) {
    const button = document.createElement("button")
    button.className = "copy"
    button.textContent = "Copy"
    button.setAttribute("aria-label", "Copy " + block.id.replaceAll("-", " "))
    button.id = "copy-" + block.id
    button.onclick = async () => {
      const code = block.querySelector("code")
      try {
        await navigator.clipboard.writeText(code.textContent.trim())
        notify("Copied to clipboard")
      } catch {
        getSelection().selectAllChildren(code)
        notify("Text selected. Use your keyboard to copy.")
      }
    }
    block.append(button)
  }
})

function claim(routes) {
  const input = byId("handle")
  const status = byId("availability")
  const initial = status.textContent
  const address = input.parentElement
  const prefix = address.querySelector("label span")
  const submit = byId("submit")
  const context = document.createElement("canvas").getContext("2d")
  let timeout, checking, revision = 0

  function fit() {
    const width = address.clientWidth
    const size = parseFloat(getComputedStyle(address.parentElement).fontSize)
    context.font = "500 " + size + "px Geist"
    context.letterSpacing = -size * .04 + "px"
    const name = input.value || input.placeholder
    const fitted = text => Math.floor(size * (width - 6) / context.measureText(text).width)
    const full = fitted("pour.sh/@" + name)
    prefix.hidden = full < 16
    address.style.fontSize = Math.max(14, Math.min(size, prefix.hidden ? fitted("@" + name) : full)) + "px"
  }
  function message(text, style = "") {
    status.textContent = text
    status.className = style
    input.setAttribute("aria-invalid", style === "error")
  }
  async function check(name, request) {
    if (await routes) {
      if (request === revision) message("Continue on pour.sh to check availability.")
      return true
    }
    try {
      const response = await fetch("/api/handles/check?name=" + encodeURIComponent(name), {signal: AbortSignal.timeout(4000)})
      if (!response.ok) throw Error()
      const result = await response.json()
      if (request !== revision) return
      if (typeof result.available !== "boolean") throw Error()
      if (result.taken === true || result.reason === "That handle is taken.") {
        message("Already claimed. ")
        const profile = document.createElement("a")
        profile.href = "/@" + name
        profile.textContent = "View profile"
        status.append(profile)
        submit.textContent = "Manage handle"
        return true
      }
      if (result.available) message("This handle is available.", "success")
      else message(result.reason || "That handle is taken.", "error")
      return result.available
    } catch {
      if (request === revision) message("Continue to check availability.")
      return true
    }
  }
  function update() {
    clearTimeout(timeout)
    revision++
    checking = null
    submit.textContent = "Claim handle"
    input.value = input.value.toLowerCase().replace(/^@/, "")
    const name = input.value
    fit()
    if (!name) return message(initial)
    if (name.length > 24) return message("Use at most 24 characters.", "error")
    if (name.length < 3) return message("Use at least 3 characters.", "error")
    if (!valid(name)) return message("Use letters, digits, underscores or internal hyphens.", "error")
    message("Checking availability…")
    timeout = setTimeout(() => { checking = check(name, revision) }, 250)
  }
  input.oninput = update
  input.form.onsubmit = async event => {
    event.preventDefault()
    const name = input.value
    const request = revision
    clearTimeout(timeout)
    checking ??= check(name, request)
    const available = await checking
    if (request !== revision) return
    if (!available) return input.focus()
    location.assign(input.form.action + "?handle=" + encodeURIComponent(name))
  }
  new ResizeObserver(fit).observe(address)
  document.fonts.ready.then(fit)
  update()
}

function collection(board) {
  if (typeof board?.handle !== "string" || typeof board.slug !== "string") return
  const handle = board.handle.replace(/^@/, "")
  if (!valid(handle) || !/^[a-z0-9_-]+$/.test(board.slug)) return
  let node
  try { node = new URL(board.node_url) } catch { return }
  if (!["http:", "https:"].includes(node.protocol) || node.username || node.password || node.search || node.hash) return
  const base = node.href.replace(/\/$/, "")
  const article = document.createElement("article")
  const link = document.createElement("a")
  link.href = "/discover?" + new URLSearchParams({handle, board:board.slug})
  link.dataset.key = "board-" + handle + "-" + board.slug
  link.setAttribute("aria-label", "Open " + (board.title || board.slug) + " by @" + handle)
  const cover = document.createElement("span")
  cover.className = "cover"
  const prefix = base + "/thumbs/"
  const images = Array.isArray(board.thumbnails) ? board.thumbnails.filter(url =>
    typeof url === "string" && url.startsWith(prefix) && /^[a-f0-9]{64}$/.test(url.slice(prefix.length))).slice(0, 3) : []
  const image = new Image()
  image.alt = ""
  image.referrerPolicy = "no-referrer"
  function next() {
    if (images.length) {
      image.src = images.shift()
      cover.replaceChildren(image)
    } else cover.textContent = "Open board ↗"
  }
  image.onerror = next
  next()
  const title = document.createElement("h3")
  title.textContent = board.title || board.slug
  link.append(cover, title)
  const profile = document.createElement("a")
  profile.href = "/@" + handle
  profile.className = "creator"
  profile.textContent = "@" + handle
  profile.dataset.key = "creator-" + handle + "-" + board.slug
  article.append(link, profile)
  return article
}

async function collections() {
  const boards = byId("boards")
  const status = byId("board-status")
  let data
  try {
    const response = await fetch("/api/discover", {signal: AbortSignal.timeout(5000)})
    if (!response.ok) throw Error()
    data = await response.json()
    if (!Array.isArray(data.boards)) throw Error()
  } catch {
    status.textContent = "Public boards couldn’t load. You can still start a private library on your Mac."
    return
  }
  const creators = new Set()
  const more = []
  for (const board of data.boards) {
    if (creators.has(board?.handle)) {
      if (more.length < 3) more.push(board)
      continue
    }
    const article = collection(board)
    if (article) {
      creators.add(board.handle)
      boards.append(article)
    }
    if (boards.childElementCount === 4) break
  }
  for (const board of more) {
    if (boards.childElementCount === 4) break
    const article = collection(board)
    if (article) boards.append(article)
  }
  if (boards.childElementCount) status.hidden = true
  else status.textContent = "No public boards yet."
}
