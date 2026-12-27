const profileName = location.pathname.match(/^\/(?:u\/|@)([a-z0-9_-]{3,24})\/?$/)?.[1]
const valid = name => /^(?!-)[a-z0-9_-]{3,24}(?<!-)$/.test(name)
let handle = "", timer, available = "", clerkPromise, devId
const profilePath = () => location.hostname === "pour.sh" ? "/@" + handle : "/u/" + handle
const share = () => copy(location.origin + profilePath(), "Profile link copied")
function view(id) {
  for (const name of ["claim", "connect", "profile"]) $(name).hidden = name !== id
}
function printCard(name) {
  const label = name || "yourname"
  $("printed").textContent = "@" + label
  $("permalink").textContent = "pour.sh/@" + label
  const context = $("art").getContext("2d")
  const seed = Array.from(label).reduce((n, c) => (n * 31 + c.charCodeAt()) >>> 0, 0)
  const inks = [
    ["#f25e33", "#2f191e", "#ffc87e"],
    ["#bcb7ed", "#252457", "#f8d3ba"],
    ["#c9d99a", "#163533", "#f5f6d9"],
    ["#1747c1", "#101b4c", "#a7d8fc"],
    ["#faafc5", "#8a2747", "#ffdb9a"]
  ]
  const [ground, shadow, light] = inks[name ? seed % inks.length : 0]
  context.fillStyle = ground
  context.fillRect(0, 0, 880, 980)
  context.save()
  context.translate(440, 490)
  context.rotate((seed % 51 - 25) / 45)
  const ink = context.createLinearGradient(-420, -360, 370, 430)
  ink.addColorStop(0, light)
  ink.addColorStop(.6, shadow)
  ink.addColorStop(1, light)
  context.strokeStyle = ink
  context.lineWidth = 4
  for (let i = 0; i < 110; i++) {
    const a = i / 109
    context.beginPath()
    context.ellipse(130 * Math.sin(a * 4.7), 540 * a - 270, 314 + 75 * Math.cos(a * 6), 75 + 58 * Math.sin(a * 3.1), a * (2.2 + seed % 8 / 5) - 1.1, 0, Math.PI * 2)
    context.stroke()
  }
  context.restore()
}
function loadScript(src, key) {
  return new Promise((resolve, reject) => {
    const script = el("script")
    script.crossOrigin = "anonymous"
    if (key) script.dataset.clerkPublishableKey = key
    script.src = src
    script.onload = resolve
    script.onerror = () => reject(new Error("Sign-in couldn’t load. Try again."))
    document.head.append(script)
  })
}
async function loadClerk(key) {
  if (!window.Clerk) {
    const host = atob(key.replace(/^pk_(test|live)_/, "")).replace(/\$$/, "")
    if (!/^[a-z0-9.-]+$/i.test(host)) throw new Error("Invalid Clerk configuration.")
    const base = "https://" + host + "/npm/@clerk/"
    await Promise.all([
      loadScript(base + "ui@1/dist/ui.browser.js"),
      loadScript(base + "clerk-js@6/dist/clerk.browser.js", key)
    ])
  }
  await window.Clerk.load(window.__internal_ClerkUICtor ? { ui: { ClerkUI: window.__internal_ClerkUICtor } } : undefined)
  return window.Clerk
}
async function session() {
  const key = window.POUR_CLERK_KEY || (await request("/api/config")).clerk_publishable_key
  if (!key) {
    if (!["127.0.0.1", "localhost", "[::1]"].includes(location.hostname)) throw new Error("This registry needs Clerk sign-in configured.")
    try { devId ||= localStorage.getItem("pour-dev-id") } catch {}
    devId ||= crypto.randomUUID?.() || "xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx".replace(/[xy]/g, type => {
      const n = crypto.getRandomValues(new Uint8Array(1))[0] & 15
      return (type === "x" ? n : (n & 3) | 8).toString(16)
    })
    try { localStorage.setItem("pour-dev-id", devId) } catch {}
    return "dev-" + devId
  }
  clerkPromise ||= loadClerk(key).catch(error => {
    clerkPromise = null
    throw error
  })
  const clerk = await clerkPromise
  if (!clerk.session) {
    try { sessionStorage.setItem("pour-pending", handle) } catch {}
    clerk.openSignIn()
    throw new Error("Finish signing in, then try again.")
  }
  const token = await clerk.session.getToken()
  if (!token) throw new Error("Sign in again to continue.")
  return token
}
async function submit(path, fields) {
  const token = await session()
  return request("/api/handles/" + path, {
    method: "POST",
    headers: {"Content-Type":"application/json", Authorization:"Bearer " + token},
    body: JSON.stringify(fields)
  })
}
function check() {
  clearTimeout(timer)
  const name = $("handle").value.toLowerCase().replace(/^@/, "")
  $("handle").value = name
  available = ""
  $("submit").disabled = true
  printCard(name)
  $("availability").textContent = !name ? "" : valid(name) ? "Checking…" : "Use 3–24 letters, numbers, underscores or internal hyphens."
  if (!valid(name)) return
  timer = setTimeout(async () => {
    try {
      const result = await request("/api/handles/check?name=" + encodeURIComponent(name))
      if (name !== $("handle").value) return
      if (result.available) available = name
      $("submit").disabled = !result.available
      $("availability").textContent = result.available ? "@" + name + " is available." : result.reason || "That handle is taken."
    } catch (error) {
      if (name === $("handle").value) $("availability").textContent = error.message
    }
  }, 220)
}
function setupCommand() {
  const url = http($("node-url").value) || "https://pour.yourdomain.com"
  const token = $("token").textContent
  $("setup-command").textContent = "pour init --handle " + handle + " --node-url " + url + " --claim-token " + token
}
function connect(data) {
  handle = data.handle
  $("reserved").textContent = "@" + handle
  $("token").textContent = data.claim_token
  setupCommand()
  printCard(handle)
  view("connect")
}
$("handle").oninput = check
document.addEventListener("keydown", event => {
  const input = $("handle")
  if ($("claim").hidden || input.disabled || event.defaultPrevented || event.isComposing) return
  if (isSearchShortcut(event)) {
    event.preventDefault()
    input.focus()
  } else if (event.key === "Escape" && event.target === input) {
    event.preventDefault()
    input.value = ""
    check()
  }
})
$("reserve").onsubmit = async event => {
  event.preventDefault()
  if (!available || available !== $("handle").value) return
  handle = available
  $("submit").disabled = $("handle").disabled = true
  $("availability").textContent = "Reserving @" + handle + "…"
  try {
    const data = await submit("claim", {handle})
    connect(data)
    try {
      sessionStorage.removeItem("pour-pending")
      sessionStorage.setItem("pour-reservation", JSON.stringify({handle, claim_token:data.claim_token}))
    } catch {}
  } catch (error) {
    if (error.status === 409) available = ""
    $("availability").textContent = error.message
  } finally {
    $("handle").disabled = false
    $("submit").disabled = !available
  }
}
$("node-url").oninput = () => { if ($("token").textContent) setupCommand() }
$("copy-command").onclick = () => copy($("setup-command").textContent, "Command copied")
$("copy-token").onclick = () => copy($("token").textContent, "Token copied")
$("share").onclick = share
$("verify").onsubmit = async event => {
  event.preventDefault()
  const node_url = http($("node-url").value)
  if (!node_url) {
    $("result").textContent = "Enter an HTTP or HTTPS address."
    return
  }
  $("verify-node").disabled = true
  $("result").textContent = "Checking your node…"
  try {
    const profile = await submit("verify", {handle, node_url})
    if (!profile.verified) throw new Error("The published token didn’t match. Check the manifest and try again.")
    try { sessionStorage.removeItem("pour-reservation") } catch {}
    location.assign(profilePath())
  } catch (error) {
    $("result").textContent = error.message
    $("verify-node").disabled = false
  }
}
function profileBoard(board, node, single) {
  const article = el("article", "community")
  const anchor = listingLink(board, node, board.slug, single ? 5 : 3)
  const info = el("div", "credit")
  const command = "pour repour @" + handle + "/" + board.slug + " --into inbox"
  const repour = action("Repour", () => copy(command, "Repour command copied"), "", "repour-" + board.slug)
  repour.title = "Copy " + command
  info.append(boardCredit(board.featured, board.item_count, board.flow_count), repour)
  article.append(anchor, info)
  return article
}
async function showTasteCard(profile, origin) {
  const manifest = profile.sheets == null
    ? await request(origin + "/.well-known/pour.json", {credentials:"omit", referrerPolicy:"no-referrer"}).catch(() => null)
    : profile
  if (manifest?.sheets === true && publicSlugs(manifest.boards).length) {
    $("profile-actions").append(sheetLink(origin + "/taste.png", "Taste Card PNG", "profile-taste-png"))
  }
}
async function showProfile() {
  handle = profileName
  view("profile")
  $("print").hidden = true
  $("name").append(el("span", "muted", "pour.sh/"), el("span", "", "@" + handle))
  document.title = "@" + handle + " · Pour"
  const actions = $("profile-actions")
  try {
    const data = await request("/api/handles/" + encodeURIComponent(handle))
    const address = http(data.node_url)
    const node = data.verified && address ? new URL(address) : null
    $("verified").textContent = data.verified ? "Verified node" : "Handle reserved"
    $("bio").textContent = data.bio || ""
    const website = profileWebsite(data.website)
    if (website) $("bio").after(website)
    if (node) {
      const home = link(node.href, "Self-hosted at " + (data.domain_alias || node.host))
      home.dataset.key = "profile-node"
      $("verified").replaceChildren("Verified · ", home)
      if (data.display_name) $("name").after(el("h2", "", data.display_name))
      const command = "pour follow @" + handle
      const follow = action("Follow in Pour", () => copy(command, "Follow command copied"), "primary", "follow")
      follow.title = "Copy " + command
      follow.setAttribute("aria-description", follow.title)
      actions.append(follow)
      const listings = Array.isArray(data.boards) ? data.boards.filter(publicListing) : []
      const boards = profileBoards(listings, data.pinned_boards)
      if (boards.length) {
        $("profile").parentElement.className = "portfolio"
        $("profile-boards").replaceChildren(...boards.map(board => profileBoard(board, node.origin, boards.length === 1)))
        $("profile-boards").hidden = false
      }
    }
    const digest = action("Copy weekly digest command", () => {
      const theme = matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"
      return copy("pour digest --days 7 --out digest.png --theme " + theme)
    }, "", "copy-digest-command")
    digest.setAttribute("aria-description", "Creates a PNG summary of the last seven days in your local library, including private saves.")
    actions.append(action("Copy profile link", share, "", "share-profile"), portfolioAction(), digest)
    if (node) showTasteCard(data, node.origin)
  } catch (error) {
    $("bio").textContent = error.message
    actions.append(link("/", "Claim a handle", "primary"))
  }
  if ($("profile-boards").hidden) {
    printCard(handle)
    $("print").hidden = false
  }
}
if (profileName) showProfile()
else {
  let saved
  try {
    saved = JSON.parse(sessionStorage.getItem("pour-reservation"))
    $("handle").value = sessionStorage.getItem("pour-pending") || ""
  } catch {}
  const requested = new URLSearchParams(location.search).get("handle")?.toLowerCase().replace(/^@/, "")
  if (saved?.claim_token && valid(saved.handle)) connect(saved)
  else {
    if (requested && valid(requested)) $("handle").value = requested
    check()
  }
}
