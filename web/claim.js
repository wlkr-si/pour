const profileName = location.pathname.match(/^\/(?:u\/|@)([a-z0-9_-]{3,24})\/?$/i)?.[1].toLowerCase()
const valid = name => typeof name === "string" && /^(?!-)[a-z0-9_-]{3,24}(?<!-)$/.test(name)
const loopback = host => ["127.0.0.1", "localhost", "[::1]"].includes(host)
const local = loopback(location.hostname)
const profilePath = name => "/@" + name
const claimPath = name => "/claim?handle=" + name
const profileURL = name => location.origin + profilePath(name)
const share = () => copy(profileURL(handle), "Profile link copied")
let handle, timer, checked, clerkPromise, devId, challenge

function view(id) {
  for (const name of ["claim", "reserved", "connect", "profile"]) $(name).hidden = name !== id
  $("print").hidden = id === "connect" || id === "profile"
  $("download").hidden = id === "claim"
  $("main").className = id === "connect" ? "setup" : "landing"
  $("main").focus({preventScroll:true})
  window.scrollTo(0, 0)
}

function printCard(name) {
  const label = location.host + "/@" + (name || "you")
  const canvas = $("art")
  canvas.setAttribute("aria-label", "Profile card for " + label)
  const ctx = canvas.getContext("2d")
  const seed = Array.from(name || "you").reduce((n, c) => (n * 31 + c.charCodeAt()) >>> 0, 0)
  const inks = [
    ["#f25e33", "#421820"], ["#bcb7ed", "#252457"], ["#c9d99a", "#163533"],
    ["#1747c1", "#a7d8fc"], ["#faafc5", "#8a2747"]
  ]
  const [ground, ink] = inks[seed % inks.length]
  ctx.fillStyle = ground
  ctx.fillRect(0, 0, 960, 960)
  ctx.save()
  ctx.translate(480, 480)
  ctx.rotate((seed % 51 - 25) / 40)
  ctx.strokeStyle = ink
  ctx.lineWidth = 4
  for (let i = 0; i < 96; i++) {
    const a = i / 95
    ctx.beginPath()
    ctx.ellipse(110 * Math.sin(a * 4.7), 500 * a - 250, 315 + 64 * Math.cos(a * 6), 75 + 58 * Math.sin(a * 3.1), a * (2.2 + seed % 8 / 5) - 1.1, 0, Math.PI * 2)
    ctx.stroke()
  }
  ctx.restore()
  ctx.fillStyle = "#f7f6f3"
  ctx.fillRect(0, 960, 960, 120)
  ctx.fillStyle = "#161513"
  ctx.font = "500 48px Geist, system-ui, sans-serif"
  ctx.letterSpacing = "-1.6px"
  ctx.fillText(label, 36, 1036, 888)
}

$("download").onclick = () => {
  const file = link($("art").toDataURL("image/png"), "")
  file.download = "pour-" + handle + ".png"
  file.click()
}

function loadScript(src, key) {
  return new Promise((resolve, reject) => {
    const script = el("script")
    const timeout = setTimeout(() => {
      script.remove()
      reject(new Error("Sign-in timed out."))
    }, 15000)
    script.crossOrigin = "anonymous"
    if (key) script.dataset.clerkPublishableKey = key
    script.src = src
    script.onload = () => {
      clearTimeout(timeout)
      resolve()
    }
    script.onerror = () => {
      clearTimeout(timeout)
      script.remove()
      reject(new Error("Sign-in couldn’t load. Try again."))
    }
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

class SignInError extends Error {}

async function session() {
  const key = window.POUR_CLERK_KEY || (await request("/api/config")).clerk_publishable_key
  if (!key) {
    if (!local) throw new SignInError("Sign-in is unavailable. Try again later.")
    try { devId ||= localStorage.getItem("pour-dev-id") } catch {}
    devId ||= crypto.randomUUID()
    try { localStorage.setItem("pour-dev-id", devId) } catch {}
    return "dev-" + devId
  }
  clerkPromise ||= loadClerk(key).catch(() => {
    clerkPromise = null
    throw new SignInError("Sign-in couldn’t load. Check your connection and retry.")
  })
  const clerk = await clerkPromise
  if (!clerk.session) {
    const back = location.origin + claimPath(handle)
    clerk.openSignIn({forceRedirectUrl:back, signUpForceRedirectUrl:back})
    return null
  }
  const token = await clerk.session.getToken()
  if (!token) throw new SignInError("Sign in again to continue.")
  return token
}

async function submit(path, fields) {
  const token = await session().catch(error => {
    if (error.status === 429 || error instanceof SignInError) throw error
    throw new SignInError("Couldn’t sign in. Check your connection and retry.")
  })
  if (!token) return null
  return request("/api/handles/" + path, {
    method:"POST",
    headers:{"Content-Type":"application/json", Authorization:"Bearer " + token},
    body:JSON.stringify(fields)
  })
}

function fitAddress() {
  const row = $("prefix").parentElement
  const width = row.clientWidth
  if (!width) return
  const input = $("handle")
  const ctx = $("art").getContext("2d")
  row.style.fontSize = ""
  const size = parseFloat(getComputedStyle(row).fontSize)
  ctx.font = "500 " + size + "px " + getComputedStyle(row).fontFamily
  ctx.letterSpacing = -size * .04 + "px"
  const name = "@" + (input.value || input.placeholder)
  const fit = text => Math.floor(size * (width - 6) / ctx.measureText(text).width)
  const full = fit($("prefix").textContent + name)
  row.classList.toggle("stacked", full < 16)
  row.style.fontSize = Math.max(14, Math.min(size, full < 16 ? fit(name) : full)) + "px"
}

function check() {
  clearTimeout(timer)
  const input = $("handle")
  const name = input.value.trim().toLowerCase().replace(/^@/, "")
  if (input.value !== name) input.value = name
  checked = null
  $("claim-title").textContent = "Claim your handle"
  $("submit").disabled = true
  $("submit").textContent = "Claim handle"
  $("visit").hidden = true
  $("claim-note").textContent = "Get a public profile now. Connect a site whenever you’re ready."
  fitAddress()
  printCard(/^[a-z0-9_-]{1,24}$/.test(name) ? name : "")
  const status = $("availability")
  status.textContent = !name ? "" : valid(name) ? "Checking…" : "Use 3–24 letters, numbers, underscores or internal hyphens."
  if (!valid(name)) return
  timer = setTimeout(async () => {
    try {
      const result = await request("/api/handles/check?name=" + name)
      if (name !== input.value) return
      const taken = result.taken === true || result.reason === "That handle is taken."
      if (taken) {
        $("claim-title").textContent = "Already claimed"
        $("visit").href = profilePath(name)
        $("visit").hidden = false
        $("claim-note").textContent = "To connect your site, sign in with the account that claimed this handle."
      }
      if (result.available || taken) checked = result
      $("submit").disabled = !checked
      $("submit").textContent = taken ? "Manage handle" : "Claim handle"
      status.textContent = result.available ? "@" + name + " is available." : taken ? "Manage this handle or try another name." : result.reason
    } catch (error) {
      if (name !== input.value) return
      status.textContent = error.status === 429 ? "Too many checks. Wait a minute and retry." : "Couldn’t check this handle. Try again."
      $("submit").textContent = "Check again"
      $("submit").disabled = false
    }
  }, 220)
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
  if ($("submit").disabled) return
  if (!checked || checked.handle !== $("handle").value) return check()
  handle = checked.handle
  $("submit").disabled = $("handle").disabled = true
  $("availability").textContent = "Checking your sign-in…"
  try {
    const data = await submit("claim", {handle})
    if (!data) {
      $("availability").textContent = "Finish signing in, then continue here."
      $("submit").textContent = "Continue"
      return
    }
    if (data.handle !== handle || !/^[a-f0-9]{64}$/.test(data.claim_token)) throw new Error("Couldn’t confirm your reservation. Try again.")
    challenge = data.claim_token
    try { localStorage.setItem("pour-last-handle", handle) } catch {}
    history.replaceState(null, "", claimPath(handle))
    if (!data.changed) return connect(data.verified)
    document.title = "@" + handle + " is yours · Pour"
    $("reserved-name").textContent = "@" + handle
    $("public-link").href = profilePath(handle)
    view("reserved")
  } catch (error) {
    if (error.status === 409 && checked.available) return check()
    $("submit").textContent = error instanceof SignInError ? "Retry sign-in" : checked.available ? "Claim handle" : "Manage handle"
    $("availability").textContent = error.status === 409 ? "This account doesn’t own @" + handle + "." : failure(error)
    if (error.status === 409 && window.Clerk?.session) {
      $("availability").append(" ", action("Sign out", switchAccount, "", "switch-account"))
    }
  } finally {
    $("handle").disabled = false
    $("submit").disabled = !checked
  }
}

async function switchAccount() {
  try {
    await window.Clerk.signOut({sessionId:window.Clerk.session.id, redirectUrl:claimPath(handle)})
  } catch {
    $("availability").textContent = "Couldn’t sign out. Check your connection and try again."
  }
}

function failure(error) {
  if (error instanceof SignInError) return error.message
  if (error.status === 429) return "Too many attempts. Wait a minute and try again."
  if (error.status === 401 || /authentication|Clerk session/.test(error.message)) return "Sign in again with the account that claimed this handle."
  if (error.status || error.name !== "Error") return "Couldn’t reach Pour. Check your connection and try again."
  return error.message
}

function connect(verified) {
  view("connect")
  document.title = "Connect @" + handle + " · Pour"
  $("back-profile").textContent = "← @" + handle
  $("back-profile").href = $("later").href = profilePath(handle)
  $("connection").textContent = verified
    ? "Your current site stays verified until you verify a replacement."
    : "Your handle is reserved. Site verification is pending."
  try { $("node-url").value = sessionStorage.getItem("pour-site-" + handle) || "" } catch {}
  setupCommand()
}

function siteOrigin(value) {
  if (!value || /[\s\\@?#]/.test(value)) return ""
  const address = http(value.includes("://") ? value : "https://" + value)
  if (!address) return ""
  const url = new URL(address)
  if (url.pathname !== "/" || !/^[a-z0-9.-]+$/.test(url.hostname)) return ""
  if (local && ["localhost", "127.0.0.1"].includes(url.hostname)) return url.origin
  return url.protocol === "https:" && !url.port && url.hostname.includes(".") && !loopback(url.hostname) ? url.origin : ""
}

function setupCommand() {
  const input = $("node-url")
  const url = siteOrigin(input.value.trim())
  $("publish").hidden = !url
  if (!url) $("command").open = false
  $("url-error").textContent = input.value && !url ? "Use the site’s HTTPS address without a page path, like https://art.example.com." : ""
  $("result").textContent = ""
  $("verify-node").textContent = "Verify site"
  $("setup-command").textContent = url ? "pour init --handle " + handle + " --node-url " + url + " --claim-token " + challenge : ""
  $("manifest").href = url + "/.well-known/pour.json"
  try {
    if (url) sessionStorage.setItem("pour-site-" + handle, url)
    else sessionStorage.removeItem("pour-site-" + handle)
  } catch {}
  return url
}

$("connect-site").onclick = () => connect(false)
$("share").onclick = share
$("node-url").oninput = setupCommand
$("node-url").onchange = () => {
  const url = siteOrigin($("node-url").value.trim())
  if (url) $("node-url").value = url
}
$("copy-command").onclick = () => copy($("setup-command").textContent, "Command copied")
$("verify").onsubmit = async event => {
  event.preventDefault()
  if ($("verify-node").disabled) return
  const node_url = setupCommand()
  if (!node_url) {
    $("node-url").focus()
    return
  }
  $("verify-node").disabled = $("node-url").disabled = true
  $("result").textContent = "Checking your site…"
  $("result").classList.remove("failed")
  try {
    const profile = await submit("verify", {handle, node_url})
    if (!profile) {
      $("result").textContent = "Finish signing in, then verify again."
      return
    }
    if (!profile.verified || profile.handle !== handle) throw new Error("Verification failed. Check the published manifest.")
    try { sessionStorage.removeItem("pour-site-" + handle) } catch {}
    location.replace(profilePath(handle))
  } catch (error) {
    $("result").classList.add("failed")
    const message = error.status === 404 && /Claim this handle first/.test(error.message) ? "Claim this handle before verifying your site."
      : error.status === 404 || /No Pour manifest/.test(error.message) ? "Open the public manifest above. If it’s missing, publish .well-known/pour.json at your site’s root. If it opens, check that every listed board is online. Then retry."
      : /ownership token/.test(error.message) ? "The manifest didn’t match. Run the command above, publish again and retry."
      : error.status === 409 ? "Use the account that claimed @" + handle + "."
      : error.status === 403 && !/authentication|Clerk session/.test(error.message) ? "Check that your site and public boards are online, then retry."
      : failure(error)
    $("result").textContent = message
    $("verify-node").textContent = error instanceof SignInError ? "Retry sign-in" : "Retry verification"
  } finally {
    $("verify-node").disabled = $("node-url").disabled = false
    $("result").scrollIntoView({block:"nearest"})
  }
}

function profileBoard(board, base, single) {
  const article = el("article", "community")
  const anchor = listingLink(board, base, board.slug, single ? 5 : 3)
  const info = el("div", "credit")
  info.append(boardCredit(board.featured, board.item_count, board.flow_count))
  if (window.PourSocial) info.append(PourSocial.saveButton(handle, board.slug, undefined, {node_url:base, title:board.title}))
  article.append(anchor, info)
  return article
}

async function showTasteCard(profile, base) {
  const manifest = profile.sheets == null
    ? await request(base + "/.well-known/pour.json", {credentials:"omit", referrerPolicy:"no-referrer"}).catch(() => null)
    : profile
  if (manifest?.sheets === true && publicSlugs(manifest.boards).length) {
    $("profile-actions").append(sheetLink(base + "/taste.png", "Taste card", "profile-taste-png"))
  }
}

async function showProfile() {
  handle = profileName
  view("profile")
  document.title = "@" + handle + " · Pour"
  const canonical = el("link")
  canonical.rel = "canonical"
  canonical.href = profileURL(handle)
  document.head.append(canonical)
  $("name").append(el("span", "muted", location.host + "/"), el("span", "", "@" + handle))
  const actions = $("profile-actions")
  const status = $("verified")
  status.textContent = "Loading profile…"
  let data
  try {
    data = await request("/api/handles/" + handle, {redirect:"error", cache:"no-store"})
  } catch (error) {
    if (error.status === 404 || error.status === 403 || error.status === 400) {
      status.textContent = "No profile at this address"
      actions.append(link(claimPath(handle), "Check availability", "primary"))
    } else {
      status.textContent = "Couldn’t load this profile."
      actions.append(action("Try again", () => location.reload(), "primary", "reload-profile"))
    }
    actions.append(link("/discover", "Discover boards"))
    return
  }
  const address = data.handle === handle && data.verified === true && http(data.node_url)
  const site = address && new URL(address)
  if (site) {
    const base = site.href.replace(/\/$/, "")
    const home = link(site.href, data.domain_alias || site.host)
    home.dataset.key = "profile-node"
    status.replaceChildren("Verified site · ", home)
    if (data.display_name) $("name").after(el("h2", "", data.display_name))
    $("bio").textContent = data.bio || ""
    const website = profileWebsite(data.website)
    if (website) $("bio").after(website)
    if (window.PourSocial) {
      const follow = PourSocial.followButton(handle, base)
      follow.classList.add("primary")
      actions.append(follow)
    }
    const listings = Array.isArray(data.boards) ? data.boards.filter(board =>
      publicListing(board) && board.handle === handle && http(board.node_url) === address) : []
    const boards = profileBoards(listings, data.pinned_boards)
    if (boards.length) {
      $("main").className = "portfolio"
      $("profile-boards").replaceChildren(...boards.map(board => profileBoard(board, base, boards.length === 1)))
      $("profile-boards").hidden = false
    } else if (!data.bio) $("bio").textContent = "No public boards yet."
  } else {
    status.textContent = "Handle reserved"
    $("bio").textContent = "No public boards yet."
    actions.append(link("/discover", "Discover boards", "primary"))
  }
  actions.append(action("Copy profile link", share, "", "share-profile"))
  if (!$("profile-boards").hidden) showTasteCard(data, site.href.replace(/\/$/, ""))
  const manage = link(claimPath(handle), "Manage handle", "manage")
  manage.dataset.key = "manage-handle"
  if ($("profile-boards").hidden) {
    printCard(handle)
    $("print").hidden = false
    $("profile").append(manage)
  } else $("main").append(manage)
}

try { sessionStorage.removeItem("pour-reservation") } catch {}
if (valid(profileName)) showProfile()
else {
  view("claim")
  $("prefix").textContent = location.host + "/"
  const requested = new URLSearchParams(location.search).get("handle")?.toLowerCase().replace(/^@/, "")
  if (valid(requested)) $("handle").value = requested
  try {
    const last = localStorage.getItem("pour-last-handle")
    if (valid(last) && last !== requested) {
      $("resume").href = claimPath(last)
      $("resume").textContent = "Manage @" + last
      $("resume").hidden = false
    }
  } catch {}
  check()
  new ResizeObserver(fitAddress).observe($("claim"))
}
document.fonts.ready.then(() => {
  if (!$("claim").hidden) fitAddress()
  if (!$("print").hidden) printCard(handle || $("handle").value)
})
