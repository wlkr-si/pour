import { execFileSync } from "node:child_process"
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

function command(home) {
  return (...args) => {
    const result = execFileSync(process.env.POUR_BIN, [...args, "--json"], {
      env: { ...process.env, POUR_HOME:home }, encoding:"utf8", timeout:60000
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

function listing(board, shared, updated_at) {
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

function enrich(node, registry, stage, progress, media, boards, reconcile, deferred) {
  const { handle, home, url } = node
  const record = join(registry, handle + ".json")
  if (!lstatSync(record, { throwIfNoEntry:false })?.isFile()) return
  const initial = readFileSync(record, "utf8")
  const entry = JSON.parse(initial)
  const { profile } = entry
  const nodeUrl = url.href.replace(/\/$/, "")
  if (entry.subject !== "showcase-" + handle || profile?.handle !== handle ||
      profile.verified !== true || profile.node_url !== nodeUrl ||
      !Array.isArray(profile.boards) || !lstatSync(home, { throwIfNoEntry:false })?.isDirectory()) return
  const configFile = join(home, "pour.json")
  if (!lstatSync(configFile, { throwIfNoEntry:false })?.isFile()) return
  const config = readJson(configFile)
  if (config.handle !== handle || config.node_url !== url.origin) return

  const pending = join(progress, handle)
  mkdirSync(pending, { recursive:true })
  const shared = { handle, node_url:nodeUrl, bio:profile.bio, sheets:profile.sheets, domain_alias:profile.domain_alias }
  const additions = []
  for (const board of boards) {
    if (profile.boards.some(({ slug }) => slug === board.slug)) continue
    const path = join(pending, board.slug)
    const added = addBoard(home, stage, path, media, board, reconcile, deferred)
    if (added) additions.push(listing(added, shared, Date.now()))
    if (deferred.has(path)) {
      console.warn(`Showcase @${handle}/${board.slug} is private and absent from Discover. To list it, explicitly publish the board in the showcase library and restart Pour.`)
    }
  }
  if (!additions.length) return
  profile.boards.push(...additions)
  const updated = join(stage, handle + "-updated.json")
  writeFileSync(updated, JSON.stringify(entry), { mode:0o600 })
  if (readFileSync(record, "utf8") !== initial) throw Error("Showcase registry changed during startup")
  renameSync(updated, record)
}

export function seed(data, nodes) {
  const legacy = join(data, "seed-v1")
  const marker = join(data, "seed-v2")
  const progress = join(data, ".seed-v2-pending")
  const reconcile = existsSync(marker)
  if (reconcile && !existsSync(progress)) return
  const media = join(process.env.POUR_APP_DIR, "examples", "showcase")
  const collections = readJson(join(media, "collections.json"))
  const registry = join(data, "registry", "registry")
  mkdirSync(registry, { recursive:true })
  mkdirSync(join(data, "nodes"), { recursive:true })
  const showcases = nodes.filter(({ handle }) => Object.hasOwn(libraries, handle))
  const stage = mkdtempSync(join(data, ".seed-"))
  const deferred = new Set()
  try {
    if (!existsSync(legacy)) {
      bootstrap(showcases, registry, stage)
      writeFileSync(legacy, "")
    }
    for (const node of showcases) enrich(node, registry, stage, progress, media, collections[node.handle], reconcile, deferred)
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
    rmSync(stage, { recursive:true, force:true })
  }
}
