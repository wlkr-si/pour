import { deepStrictEqual, ok } from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { createHash } from "node:crypto"
import { chmodSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, extname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const root = realpathSync(fileURLToPath(new URL("../", import.meta.url)))
const binary = resolve(process.env.POUR_BIN || join(root, "build/pour"))
const web = ["mark.svg", "styles/pour.css", "styles/fonts.css", "pour.js", "claim.js", "discover.js", "node.js"]
const site = [
  "index.html", "docs/index.html", "docs/rights.html", "docs/agents.html", "docs/protocol.html", "docs/chair.html", "portfolio/chair.jpg", "favicon.svg", "og.png",
  "docs/first-run.html", "portfolio/first-run.jpg", "styles/first-run.css", "scripts/first-run.js",
  "docs/rain.html", "portfolio/rain.jpg", "portfolio/rain-print.webp", "styles/rain.css", "scripts/rain.js",
  "pour-mark-dark.svg", "pour-mark-light.svg", "styles/site.css", "scripts/site.js",
  "fonts/OFL.txt", "fonts/geist-400.ttf", "fonts/geist-500.ttf", "fonts/geist-mono-400.ttf"
]
const portfolio = {
  "objects-in-color": ["blue-hour.webp", "clay-study.webp", "paper-weight.webp", "bedroom.jpg"],
  "material-studies": ["kiln-signal.webp", "reed-panel.svg", "silver-gel.svg"],
  "mobile-onboarding-flow": ["welcome.webp", "handle-claim.webp", "theme-pick.webp", "import-saves.webp", "ready.webp"],
  "design-systems": ["masonry-card.webp", "command-bar.webp", "typography-scale.webp"]
}
const exhibits = {
  "weather-in-ink": ["shin-ohashi", "below-the-summit", "kanbara", "mishima", "karasaki", "cranes"],
  "window-light": ["girl-by-the-window", "music-room", "madame-escudier", "window-overlooking-the-woods", "sunshine-in-an-interior", "woman-at-her-toilette"],
  "lettering-at-street-scale": ["palais-de-glace", "a-la-bodiniere", "divan-japonais", "etendard-francais", "the-chap-book", "la-samaritaine"],
  "designed-to-pour": ["claret-jug", "gourd-shaped-ewer", "kettle", "figural-teapot", "suichu", "bianhu"]
}
const boards = {
  atelier: ["objects-in-color", "material-studies", "weather-in-ink", "window-light"],
  mono: ["mobile-onboarding-flow", "design-systems", "lettering-at-street-scale", "designed-to-pour"]
}
const types = { ".jpg":"image/jpeg", ".webp":"image/webp", ".png":"image/png", ".svg":"image/svg+xml" }
const digest = bytes => createHash("sha256").update(bytes).digest("hex")

function regular(path) {
  const stat = lstatSync(path)
  ok(stat.isFile() && stat.nlink === 1 && realpathSync(path) === path, "Expected a regular file: " + path)
  return path
}

const read = path => readFileSync(regular(path))
const json = path => JSON.parse(read(path))

function originals(assets) {
  const sources = new Map()
  const showcase = join(root, "examples/showcase")
  const collections = json(join(showcase, "collections.json"))
  for (const [handle, slugs] of Object.entries(boards)) {
    deepStrictEqual(collections[handle].map(board => board.slug).sort(), slugs.filter(slug => exhibits[slug]).sort())
    for (const slug of slugs) {
      const images = new Map()
      const files = portfolio[slug] ?? exhibits[slug].map(name => name + ".webp")
      if (exhibits[slug]) {
        const board = collections[handle].find(board => board.slug === slug)
        deepStrictEqual(board.items.map(item => item.file).sort(), files.sort())
      }
      for (const file of files) {
        const path = file === "bedroom.jpg" ? file : "portfolio/" + file
        const bytes = read(portfolio[slug] ? join(root, "site", path) : join(showcase, slug, file))
        if (portfolio[slug] && extname(file) !== ".svg") assets.set("pour.sh/" + path, bytes)
        if (slug === "weather-in-ink" && ["below-the-summit.webp", "kanbara.webp", "cranes.webp"].includes(file)) assets.set("pour.sh/portfolio/" + file, bytes)
        images.set(digest(bytes), { bytes, ext:extname(file) })
      }
      ok(images.size === files.length, "Duplicate media on " + slug)
      sources.set(slug, images)
    }
  }
  return sources
}

async function collect(stage, packs) {
  const assets = new Map()
  const sources = originals(assets)
  const nodes = Object.keys(boards).map(handle => ({
    handle, home:join(stage, "nodes", handle), url:new URL("https://" + handle + ".pour.sh")
  }))
  for (const file of web) {
    const bytes = read(join(root, "web", file))
    for (const host of ["pour.sh", "atelier.pour.sh", "mono.pour.sh"]) assets.set(host + "/" + file, bytes)
  }
  assets.set("pour.sh/discover.html", read(join(root, "web/discover.html")))
  for (const file of site) assets.set("pour.sh/" + file, read(join(root, "site", file)))

  regular(join(root, "deploy/seed.mjs"))
  process.env = { HOME:stage, TMPDIR:stage, POUR_APP_DIR:root, POUR_BIN:binary }
  const { seed } = await import("./seed.mjs")
  seed(stage, nodes)
  const collection = []
  if (packs) {
    regular(join(root, "deploy/atlas.mjs"))
    const { importAtlas } = await import("./atlas.mjs")
    collection.push(...importAtlas(stage, packs).boards)
  }
  for (const { home, handle, url } of nodes) {
    const exported = join(stage, "public-" + handle)
    execFileSync(binary, ["export", "--static", exported, "--json"], {
      env:{ ...process.env, POUR_HOME:home, POUR_WEB:join(root, "web") }, timeout:300000
    })
    const styles = collection.filter(b => b.handle === handle).map(b => b.slug)
    for (const slug of [...boards[handle], ...styles]) {
      const board = json(join(home, "boards", slug, "board.json"))
      ok(board.slug === slug && board.visibility === "public", "Expected public board " + slug)
      if (styles.includes(slug)) {
        const manifest = join(exported, "boards", slug, "board.json")
        deepStrictEqual(json(manifest), board)
        assets.set(url.hostname + "/boards/" + slug + "/board.json", manifest)
      }
      const expected = sources.get(slug)
      for (const { kind, hash, mime, thumb_sha256 } of board.items) {
        if (kind === "note" || kind === "styleguide") continue
        const image = expected ? expected.get(hash) : { ext:".webp" }
        ok(kind === "save" && image && types[image.ext] === mime, "Unexpected media on " + slug)
        const source = join(home, "blobs", hash.slice(0, 2), hash + image.ext)
        const blob = read(source)
        ok(digest(blob) === hash && (!expected || blob.equals(image.bytes)), "Original mismatch on " + slug)
        const png = join(home, "thumbs", hash + "_400.png")
        const thumb = read(png)
        ok(thumb.subarray(0, 8).toString("hex") === "89504e470d0a1a0a" && digest(thumb) === thumb_sha256, "Invalid preview on " + slug)
        if (image.ext !== ".svg") assets.set(url.hostname + "/blobs/" + hash + image.ext, source)
        assets.set(url.hostname + "/thumbs/" + hash + ".png", png)
        const jpg = join(exported, "previews", hash + ".jpg")
        if (lstatSync(jpg, { throwIfNoEntry:false })) {
          const compact = read(jpg)
          ok(compact.length < thumb.length && compact[0] === 255 && compact[1] === 216, "Invalid compact image on " + slug)
          assets.set(url.hostname + "/previews/" + hash + ".jpg", jpg)
        } else assets.set(url.hostname + "/previews/" + hash + ".png", png)
        expected?.delete(hash)
      }
      ok(!expected?.size, "Missing media on " + slug)
    }
  }
  return assets
}

function write(output, assets) {
  mkdirSync(output, { mode:0o700 })
  try {
    let bytes = 0
    const dirs = new Set([output])
    for (const [name, file] of assets) {
      const data = typeof file === "string" ? read(file) : file
      const path = join(output, name)
      for (let dir = dirname(path); !dirs.has(dir); dir = dirname(dir)) dirs.add(dir)
      mkdirSync(dirname(path), { recursive:true })
      writeFileSync(path, data, { flag:"wx" })
      chmodSync(path, 0o644)
      bytes += data.length
    }
    for (const dir of [...dirs].reverse()) {
      chmodSync(dir, 0o755)
    }
    console.log(JSON.stringify({ files:assets.size, bytes }))
  } catch (error) {
    rmSync(output, { recursive:true, force:true })
    throw error
  }
}

if (process.argv.length > 4 || !process.argv[2]) throw Error("Usage: node deploy/edge-assets.mjs OUTPUT [ATLAS_PACKS]")
const output = resolve(process.argv[2])
if (lstatSync(output, { throwIfNoEntry:false })) throw Error("Output already exists")
const stage = realpathSync(mkdtempSync(join(tmpdir(), "pour-edge-")))
try {
  write(output, await collect(stage, process.argv[3]))
} finally {
  rmSync(stage, { recursive:true, force:true })
}
