import { execFileSync } from "node:child_process"
import { createHash } from "node:crypto"
import { closeSync, existsSync, fsyncSync, linkSync, lstatSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs"
import { join } from "node:path"
import { isDeepStrictEqual } from "node:util"

const libraries = {
  atelier: {
    name: "Atelier",
    bio: "Studio notes on pigment, light and the surfaces in between.",
    boards: [
      {
        slug: "objects-in-color", title: "Objects in color", tags: "art,color,interiors",
        description: "From a bedroom in Arles to a single fold in a sheet of paper.",
        saves: [
          ["blue-hour.webp", "Blue Hour", "Let the darkest blue set the edge of the glass."],
          ["clay-study.webp", "Clay Study", "A warm relief catches a second, cooler shadow."],
          ["paper-weight.webp", "Paper Weight", "A fold is enough to divide the page."],
          ["bedroom.jpg", "The Bedroom, 1889", "Vincent van Gogh placed a cool wall behind the yellow bed.", "https://www.artic.edu/artworks/28560/the-bedroom"]
        ],
        note: "Try the same blue beside paper, burnt clay and yellow wood."
      },
      {
        slug: "material-studies", title: "Material studies", tags: "material,editorial,texture",
        description: "A kiln dial, woven reeds and a curl of polished metal.",
        saves: [
          ["kiln-signal.webp", "Kiln Signal", "Follow the needle around the red enamel face."],
          ["reed-panel.svg", "Reed Panel", "The weave changes direction along the seam."],
          ["silver-gel.svg", "Silver Gel", "A narrow highlight describes the whole curve."]
        ],
        note: "Turn the object until its edge almost disappears into the table.",
        colors: ["#862519", "#5a6864", "#e14c2f", "#899883", "#bac3c6"]
      }
    ]
  },
  mono: {
    name: "Mono",
    bio: "Interaction studies, from the first tap to a well-used shortcut.",
    boards: [
      {
        slug: "mobile-onboarding-flow", title: "Mobile onboarding", tags: "onboarding,mobile,nav",
        description: "Five screens from first launch to a populated library.",
        flow: "First run",
        saves: [
          ["welcome.webp", "Welcome", "Introduce the library with one example.", "Tap Get started."],
          ["handle-claim.webp", "Claim a handle", "Show availability beside the name.", "Choose a handle."],
          ["theme-pick.webp", "Choose a theme", "Keep the examples in place as the background changes.", "Select a theme."],
          ["import-saves.webp", "Import saves", "Leave a way to start with an empty collection.", "Choose a source or skip."],
          ["ready.webp", "Ready", "Preview where the first saves landed.", "Open the library."]
        ],
        note: "Give every step one decision and a way back."
      },
      {
        slug: "design-systems", title: "Design systems", tags: "typography,dark-mode,dashboard",
        description: "Three interface decisions that make a collection easier to scan.",
        saves: [
          ["masonry-card.webp", "Masonry card", "Keep the image tall and the credit line short."],
          ["command-bar.webp", "Command bar", "Line up shortcut labels at the trailing edge."],
          ["typography-scale.webp", "Type scale", "Compare the small caption with the largest heading."]
        ],
        note: "The label can be quiet when the image is doing the talking.",
        colors: ["#202224", "#777f79", "#d1d3cc", "#d6ee6d", "#f2f1ef"]
      }
    ]
  }
}

const readJson = path => JSON.parse(readFileSync(path, "utf8"))
const boardFile = (home, slug) => join(home, "boards", slug, "board.json")
const occupied = path => Boolean(lstatSync(path, { throwIfNoEntry:false }))

export function featuredImages(root) {
  const images = new Map()
  function record(handle, path, file) {
    images.set(path, { handle, hash:createHash("sha256").update(readFileSync(file)).digest("hex") })
  }
  for (const [handle, library] of Object.entries(libraries)) {
    for (const { saves } of library.boards) {
      for (const [file] of saves) {
        const path = file === "bedroom.jpg" ? "/" + file : "/portfolio/" + file
        record(handle, path, join(root, "site", path))
      }
    }
  }
  for (const file of ["below-the-summit.webp", "kanbara.webp", "cranes.webp"]) {
    record("atelier", "/portfolio/" + file, join(root, "examples/showcase/weather-in-ink", file))
  }
  return images
}

export function command(home) {
  return (...args) => {
    const result = execFileSync(process.env.POUR_BIN, [...args, "--json"], {
      env: { ...process.env, POUR_HOME:home }, encoding:"utf8", timeout:60000, maxBuffer:8_000_000
    })
    return JSON.parse(result)
  }
}

function publishLegacy(home, handle, origin) {
  const { name, bio, boards } = libraries[handle]
  const pour = command(home)
  pour("init", "--handle", handle, "--display-name", name, "--bio", bio, "--node-url", origin)
  for (const { slug, title, description, tags, saves, flow, note, colors } of boards) {
    pour("board", "create", slug, "--title", title, "--description", description, "--tags", tags)
    if (flow) pour("flow", "create", slug, "onboarding", "--title", flow, "--app-name", "Fieldnote", "--tags", tags)
    for (const [file, label, caption, extra] of saves) {
      const source = join(process.env.POUR_APP_DIR, "site", file === "bedroom.jpg" ? "" : "portfolio", file)
      const url = !flow && extra ? ["--source-url", extra] : []
      const { item } = pour("save", source, "--board", slug, "--title", label, "--caption", caption, "--tags", tags, ...url)
      if (flow) pour("flow", "add-step", slug, "onboarding", item.id, "--screen-name", label, "--caption", caption, "--interaction", extra)
    }
    pour("note", note, "--board", slug, "--author", name, "--tags", "studio-notes")
    if (colors) {
      const path = join(home, "boards", slug, "styleguide.json")
      writeFileSync(path, JSON.stringify({
        colors, fonts:["Geist", "Geist Mono"], type_scale:["Heading 32px", "Body 16px", "Label 12px"],
        radii:["4px", "12px"], spacing:["4px", "8px", "16px", "32px"]
      }))
      pour("styleguide", path, "--board", slug, "--title", title + " tokens", "--tags", "styleguide,typography")
    }
    pour("board", "publish", slug)
  }
  pour("profile", "--pin-boards", boards[0].slug)
}

export function listing(board, shared, updated_at) {
  const { slug, title, description, tags, items, flows, visibility } = board
  if (visibility !== "public") throw Error("Unpublished showcase board")
  const kinds = [...new Set(items.map(item => item.kind))]
  if (flows.length) kinds.push("flow")
  return {
    ...shared, slug, title, description, updated_at, kinds,
    tags:[...new Set([...tags, ...items.flatMap(item => item.tags)])],
    thumbnails:items.filter(item => item.kind === "save").map(item => shared.node_url + "/thumbs/" + item.hash),
    palette:items.flatMap(item => item.palette), item_count:items.length, flow_count:flows.length
  }
}

function account(home, node_url) {
  const { handle, display_name, bio, pinned_boards, updated_at } = readJson(join(home, "pour.json"))
  const shared = { handle, node_url, bio, sheets:true }
  const boards = libraries[handle].boards
    .filter(({ slug }) => lstatSync(boardFile(home, slug), { throwIfNoEntry:false })?.isFile())
    .map(({ slug }) => readJson(boardFile(home, slug)))
    .filter(board => board.visibility === "public")
    .map(board => listing(board, shared, updated_at))
  const pins = (pinned_boards ?? []).filter(slug => boards.some(board => board.slug === slug))
  return { subject:"showcase-" + handle, challenge:"", profile:{ ...shared, display_name, pinned_boards:pins, boards, verified:true } }
}

function bootstrap(nodes, registry, stage) {
  for (const { handle, url, home } of nodes) {
    const record = join(registry, handle + ".json")
    if (occupied(record)) continue
    const receipt = ".showcase-bootstrap"
    if (!occupied(home)) {
      const temp = join(stage, handle)
      mkdirSync(temp)
      publishLegacy(temp, handle, url.origin)
      writeFileSync(join(temp, receipt), handle)
      renameSync(temp, home)
    }
    if (!existsSync(join(home, receipt)) || readFileSync(join(home, receipt), "utf8") !== handle) continue
    const path = join(stage, handle + ".json")
    writeFileSync(path, JSON.stringify(account(home, url.href.replace(/\/$/, ""))), { mode:0o600 })
    try {
      linkSync(path, record)
    } catch (error) {
      if (error.code !== "EEXIST") throw error
    }
  }
}

function prepareBoard(stage, pending, media, board) {
  const { slug, title, description, tags, items } = board
  const temp = mkdtempSync(join(stage, "board-"))
  const library = join(temp, "library")
  const pour = command(library)
  pour("init")
  pour("board", "create", slug, "--title", title, "--description", description, "--tags", tags.join(","))
  for (const { file, title, caption, source, tags: itemTags } of items) {
    pour("save", join(media, slug, file), "--board", slug, "--title", title,
      "--caption", caption, "--source-url", source, "--tags", itemTags.join(","))
  }
  const prepared = join(temp, "prepared")
  mkdirSync(prepared)
  writeFileSync(join(prepared, "board.json"), readFileSync(boardFile(library, slug)))
  writeFileSync(join(prepared, "styleguide.json"), readFileSync(join(library, "boards", slug, "styleguide.json")))
  pour("bundle", "create", slug, "--out", join(prepared, "board.pourpack"))
  renameSync(prepared, pending)
}

function writeReceipt(pending, name, value) {
  const temp = join(pending, name + ".tmp")
  const file = openSync(temp, "w", 0o600)
  try {
    writeFileSync(file, JSON.stringify(value))
    fsyncSync(file)
  } finally {
    closeSync(file)
  }
  renameSync(temp, join(pending, name + ".json"))
  const directory = openSync(pending, "r")
  try {
    fsyncSync(directory)
  } finally {
    closeSync(directory)
  }
}

function importIdentity(destination, pending) {
  if (!isDeepStrictEqual(readdirSync(destination).sort(), ["board.json", "flows", "styleguide.json"])) return
  const manifest = lstatSync(join(destination, "board.json"), { bigint:true })
  const styles = lstatSync(join(destination, "styleguide.json"), { bigint:true })
  const flows = join(destination, "flows")
  if (!manifest.isFile() || !styles.isFile() || !lstatSync(flows).isDirectory() || readdirSync(flows).length) return
  if (!readFileSync(join(destination, "styleguide.json")).equals(readFileSync(join(pending, "styleguide.json")))) return
  return [manifest, styles].map(stat => [stat.dev, stat.ino, stat.mtimeNs, stat.ctimeNs].map(String))
}

function addBoard(home, stage, pending, media, board, reconcile, deferred) {
  const { slug } = board
  const destination = join(home, "boards", slug)
  if (occupied(join(home, "trash", "board-" + slug))) return
  if (!occupied(pending)) {
    if (reconcile || occupied(destination)) return
    prepareBoard(stage, pending, media, board)
  }
  const pour = command(home)
  const attempt = join(pending, "publish-attempt.json")
  const published = join(pending, "published.json")
  if (!occupied(destination)) {
    if (reconcile || occupied(attempt) || occupied(published)) return
    pour("bundle", "import", join(pending, "board.pourpack"))
    const identity = importIdentity(destination, pending)
    if (!identity) return
    writeReceipt(pending, "publish-attempt", identity)
  }
  if (!lstatSync(destination, { throwIfNoEntry:false })?.isDirectory()) return
  const path = boardFile(home, slug)
  if (!lstatSync(path, { throwIfNoEntry:false })?.isFile()) return
  const current = readJson(path)
  const expected = readJson(join(pending, "board.json"))
  const identity = importIdentity(destination, pending)
  if (isDeepStrictEqual({ ...expected, visibility:"public" }, current)) {
    if ((reconcile || !existsSync(attempt)) && !identity) return
    if (!existsSync(published)) writeReceipt(pending, "published", true)
    const dirty = join(home, ".dirty")
    if (existsSync(dirty) && readFileSync(dirty, "utf8") === slug) pour("reindex")
    return current
  }
  if (!isDeepStrictEqual(expected, current) || !identity) return
  if (reconcile || existsSync(published) || !existsSync(attempt) || !isDeepStrictEqual(identity, readJson(attempt))) {
    deferred.add(pending)
    return
  }
  const result = pour("board", "publish", slug).board
  writeReceipt(pending, "published", true)
  return result
}

const originalMetadata = {
  atelier: {
    "objects-in-color": "4babce14d4450f70c185e2cdb7061c325a577aa04e206bb0902f870320c65419",
    "material-studies": "4b7d8004bd103175f33b2cb82ebb6917fff5c114af8a5d661a67b916801953e8",
    "weather-in-ink": "ebd045cf6e16977fabc8b62545072a558e87f7a91c4f1879e555baf7d146418e",
    "window-light": "1e898dc22fdda9dcbf230fc6342f5ed6b1847426267d52290f224f6d757d8812"
  },
  mono: {
    "mobile-onboarding-flow": "468db4d7fc550f1183cda2dff63d4636135d3fcf953a2cb6bcf7d51041d328be",
    "design-systems": "c5ca9ecd64195ddd91c3f3cf479e53000b975538e04f850b1ba6e51613336940",
    "lettering-at-street-scale": "d0adb5a5520457e0991d790cecdf240c4db0fb64b708fab7f699c255ba0a4032",
    "designed-to-pour": "905cb0b41e4ddfe7b6bbde60c9dfe6e84c8ade2ab0de65ab5a11554b096ace58"
  }
}

const searchLabels = {
  "7b0cb3c2514181a95a15706c5863bf6a9602d52d7d844259475a98434d0ae556": "Van Gogh painting with two yellow chairs",
  "4cb49e28a71590bd28c96f3b4b470fa0298058ac17d3abd585b4c01756c8294e": "Mobile signup screen with handle availability"
}

function parseExisting(text) {
  try {
    return JSON.parse(text)
  } catch {
    return null
  }
}

function publicBoard(home, slug) {
  const path = boardFile(home, slug)
  if (occupied(join(home, "trash", "board-" + slug)) ||
      !lstatSync(join(home, "boards"), { throwIfNoEntry:false })?.isDirectory() ||
      !lstatSync(join(home, "boards", slug), { throwIfNoEntry:false })?.isDirectory() ||
      !lstatSync(path, { throwIfNoEntry:false })?.isFile()) return
  const initial = readFileSync(path, "utf8")
  const board = parseExisting(initial)
  if (board?.visibility === "public" && !board.smart && board.slug === slug) return { path, initial, board }
}

function orderedKeys(key, value) {
  if (!value || typeof value !== "object" || Array.isArray(value)) return value
  return Object.fromEntries(Object.keys(value).sort().map(name => [name, value[name]]))
}

function matchesStudio(board, shared, listed, original) {
  if (!Array.isArray(board.items) || board.items.some(item => !item)) return false
  const items = board.items.map(({ created_at, phash, palette, thumb_sha256, ...metadata }) => metadata)
  if (createHash("sha256").update(JSON.stringify({ ...board, items }, orderedKeys)).digest("hex") !== original) return false
  const expected = listing(board, shared, listed.updated_at)
  if (listed.thumbnail_ids !== undefined) {
    const previews = items.filter(item => item.kind === "save" || item.kind === "note").slice(0, 6)
    expected.thumbnail_ids = previews.map(item => item.id)
    expected.thumbnails = previews.map(item => shared.node_url + "/thumbs/" + item.hash)
    if (board.flows.length) expected.kinds = ["flow", ...new Set(items.map(item => item.kind))]
    const palette = []
    for (const color of expected.palette) {
      if (color?.weight > 0 && palette.every(c => Math.hypot(c.l - color.l, c.a - color.a, c.b - color.b) > 0.01)) palette.push(color)
    }
    expected.palette = palette
  }
  return Object.keys(expected).every(key => isDeepStrictEqual(expected[key], listed[key]))
}

function publicIndex(home, { path, initial, board }) {
  const { index } = command(home)("registry", "index", board.slug)
  if (index.slug !== board.slug || readFileSync(path, "utf8") !== initial) throw Error("Showcase board changed during startup")
  return index
}

function studioIndex(home, source, existing) {
  if (existing && (!Array.isArray(existing.saves) ||
    existing.saves.some(save => !save?.item?.hash || typeof save.labels !== "string"))) return
  if (existing && !existing.saves.some(save => {
    const label = searchLabels[save.item.hash]
    return !Array.isArray(save.colors) || (label && !save.labels.endsWith(label))
  })) return
  const index = publicIndex(home, source)
  if (index.partial) throw Error("Incomplete showcase index")
  const enrich = entry => ({
    ...entry,
    saves:entry.saves.map((save, i) => {
      const label = searchLabels[save.item.hash]
      const labels = label && !save.labels.endsWith(label) ? [save.labels, label].filter(Boolean).join(" ") : save.labels
      return { ...save, labels, colors:save.colors ?? index.saves[i]?.colors }
    })
  })
  const updated = enrich(index)
  if (existing && !isDeepStrictEqual(enrich(existing), updated)) return
  return updated
}

function enrich(node, registry, staging, progress, media, boards, reconcile, deferred) {
  const { handle, home, url } = node
  const record = join(registry, handle + ".json")
  if (!lstatSync(record, { throwIfNoEntry:false })?.isFile()) return
  const initial = readFileSync(record, "utf8")
  const entry = parseExisting(initial)
  if (entry?.subject !== "showcase-" + handle || entry.challenge !== "") return
  const { profile } = entry
  const nodeUrl = url.href.replace(/\/$/, "")
  if (profile?.handle !== handle || profile.verified !== true || profile.node_url !== nodeUrl ||
      !Array.isArray(entry.search ?? []) || !Array.isArray(profile.boards) ||
      !lstatSync(home, { throwIfNoEntry:false })?.isDirectory()) return
  const configFile = join(home, "pour.json")
  if (!lstatSync(configFile, { throwIfNoEntry:false })?.isFile()) return
  const config = parseExisting(readFileSync(configFile, "utf8"))
  if (config?.handle !== handle || config.node_url !== url.origin) return

  const pending = join(progress, handle)
  if (boards.length) mkdirSync(pending, { recursive:true })
  const shared = { handle, node_url:nodeUrl, bio:profile.bio, sheets:profile.sheets, domain_alias:profile.domain_alias }
  const additions = []
  for (const board of boards) {
    if (profile.boards.some(({ slug }) => slug === board.slug)) continue
    const path = join(pending, board.slug)
    const added = addBoard(home, staging(), path, media, board, reconcile, deferred)
    if (added) additions.push(listing(added, shared, Date.now()))
    if (deferred.has(path)) {
      console.warn(`Showcase @${handle}/${board.slug} is private and absent from Discover. To list it, explicitly publish the board in the showcase library and restart Pour.`)
    }
  }
  profile.boards.push(...additions)
  const search = entry.search ?? []
  let indexed = false
  const stale = new Set()
  const withdrawn = new Set()
  const local = board => board.handle === handle && board.node_url === nodeUrl
  for (const [slug, original] of Object.entries(originalMetadata[handle])) {
    const position = search.findIndex(index => index?.slug === slug)
    const existing = search[position]
    const matches = profile.boards.filter(board => board?.slug === slug)
    const source = matches.length && publicBoard(home, slug)
    if (!source) {
      if (matches.some(local) || (!matches.length && profile.pinned_boards?.includes(slug))) withdrawn.add(slug)
      if (existing) stale.add(slug)
      continue
    }
    const listed = matches.length === 1 && local(matches[0]) && matches[0]
    if (listed && matchesStudio(source.board, shared, listed, original)) {
      const index = studioIndex(home, source, existing)
      if (!index) continue
      if (existing) search[position] = index
      else search.push(index)
      indexed = true
    } else if (existing && (!listed || listed.title !== source.board.title || listed.description !== source.board.description ||
        !isDeepStrictEqual(existing, publicIndex(home, source)))) {
      stale.add(slug)
    }
  }
  if (!indexed && !additions.length && !stale.size && !withdrawn.size) return
  if (indexed || stale.size) entry.search = search.filter(index => !stale.has(index?.slug))
  if (withdrawn.size) {
    profile.boards = profile.boards.filter(board => !withdrawn.has(board?.slug) || !local(board))
    if (Array.isArray(profile.pinned_boards)) profile.pinned_boards = profile.pinned_boards.filter(slug => !withdrawn.has(slug))
  }
  const updated = join(staging(), handle + "-updated.json")
  writeFileSync(updated, JSON.stringify(entry), { mode:0o600 })
  const current = readJson(configFile)
  if (current.handle !== handle || current.node_url !== url.origin ||
      readFileSync(record, "utf8") !== initial) throw Error("Showcase registry changed during startup")
  renameSync(updated, record)
}

export function seed(data, nodes) {
  const legacy = join(data, "seed-v1")
  const marker = join(data, "seed-v2")
  const progress = join(data, ".seed-v2-pending")
  const reconcile = existsSync(marker)
  const indexOnly = reconcile && !existsSync(progress)
  const media = join(process.env.POUR_APP_DIR, "examples", "showcase")
  const collections = indexOnly ? {} : readJson(join(media, "collections.json"))
  const registry = join(data, "registry", "registry")
  if (!indexOnly) {
    mkdirSync(registry, { recursive:true })
    mkdirSync(join(data, "nodes"), { recursive:true })
  }
  const showcases = nodes.filter(({ handle }) => Object.hasOwn(libraries, handle))
  let stage
  const staging = () => stage ??= mkdtempSync(join(data, ".seed-"))
  const deferred = new Set()
  try {
    if (!reconcile && !existsSync(legacy)) {
      bootstrap(showcases, registry, staging())
      writeFileSync(legacy, "")
    }
    for (const node of showcases) enrich(node, registry, staging, progress, media, collections[node.handle] ?? [], reconcile, deferred)
    if (indexOnly) return
    if (!reconcile) writeFileSync(marker, "")
    if (deferred.size) {
      for (const { handle } of showcases) {
        for (const { slug } of collections[handle]) {
          const path = join(progress, handle, slug)
          if (deferred.has(path)) rmSync(join(path, "board.pourpack"), { force:true })
          else rmSync(path, { recursive:true, force:true })
        }
      }
    } else {
      rmSync(progress, { recursive:true, force:true })
    }
  } finally {
    if (stage) rmSync(stage, { recursive:true, force:true })
  }
}
