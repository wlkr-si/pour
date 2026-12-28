import { strict as assert } from "node:assert"
import { createHash } from "node:crypto"
import { existsSync, lstatSync, readFileSync, realpathSync, renameSync, writeFileSync } from "node:fs"
import { join, resolve } from "node:path"
import { fileURLToPath, pathToFileURL } from "node:url"
import { command, listing } from "./seed.mjs"

const digest = bytes => createHash("sha256").update(bytes).digest("hex")
const text = path => {
  assert(lstatSync(path).isFile() && realpathSync(path) === path)
  return readFileSync(path, "utf8")
}

export function importAtlas(staging, bundles) {
  assert(staging && bundles && process.env.POUR_BIN, "Set POUR_BIN and supply a staged data tree and pack directory")
  const data = realpathSync(staging)
  const packs = realpathSync(bundles)
  assert(data !== "/data" && data !== resolve(process.env.POUR_DATA_DIR || "/data"), "Use an offline copy of the data directory")
  const catalog = JSON.parse(text(fileURLToPath(new URL("./atlas.json", import.meta.url))))
  assert(catalog.length && new Set(catalog.map(b => b.slug)).size === catalog.length)
  const hashes = new Set(), links = new Set()
  const updates = []
  for (const { handle, slug, pack, count } of catalog) {
    assert(count === 200 && ["atelier", "mono"].includes(handle) && /^[a-z0-9-]+$/.test(slug))
    const path = join(packs, slug + ".pourpack")
    assert(lstatSync(path).isFile() && realpathSync(path) === path && digest(readFileSync(path)) === pack, "Wrong pack for " + slug)
  }
  for (const handle of new Set(catalog.map(b => b.handle))) {
    const home = join(data, "nodes", handle)
    const pour = command(home)
    const file = join(data, "registry", "registry", handle + ".json")
    const initial = text(file)
    const entry = JSON.parse(initial)
    const profile = entry.profile
    const config = JSON.parse(text(join(home, "pour.json")))
    assert(entry.subject === "showcase-" + handle && entry.challenge === "" && profile.verified === true)
    assert(profile.handle === handle && config.handle === handle && config.node_url === new URL(profile.node_url).origin)
    const url = new URL(profile.node_url)
    assert(profile.node_url === "https://" + handle + ".pour.sh" ||
      (url.hostname === "127.0.0.1" && url.pathname === "/nodes/" + handle))
    const shared = {handle, node_url:profile.node_url, bio:profile.bio, sheets:profile.sheets, domain_alias:profile.domain_alias}
    entry.search ??= []
    for (const { slug, count, content } of catalog.filter(b => b.handle === handle)) {
      const path = join(home, "boards", slug, "board.json")
      assert(!existsSync(join(home, "boards", slug)) && !existsSync(join(home, "trash", "board-" + slug)))
      assert(!entry.search.some(b => b.slug === slug) && !profile.boards.some(b => b.slug === slug))
      pour("bundle", "import", join(packs, slug + ".pourpack"), "--into", slug)
      const board = JSON.parse(text(path))
      assert(board.slug === slug && board.visibility === "private" && !board.smart && !board.flows.length)
      assert(board.tags.includes("atlas") && board.tags.includes(slug) && board.items.length === count)
      const saves = board.items.map(({kind, mime, title, caption, hash, thumb_sha256, source_url}) => {
        assert(kind === "save" && mime === "image/webp" && title && caption && thumb_sha256)
        assert(/^https:\/\//.test(source_url) && !links.has(source_url) && !hashes.has(hash))
        links.add(source_url)
        hashes.add(hash)
        return [hash, thumb_sha256, title, caption, source_url]
      })
      assert.equal(digest(JSON.stringify(saves)), content, "Mismatched saves on " + slug)
      const args = ["board", "publish", slug, "--visibility", "public"]
      const {revision} = pour(...args, "--dry-run")
      assert(revision)
      pour(...args, "--if-revision", revision)
      const published = JSON.parse(text(path))
      const {index} = pour("registry", "index", slug)
      assert(!index.partial && index.slug === slug && index.saves.length === count)
      const row = listing(published, shared, published.items.at(-1).created_at)
      row.thumbnails = row.thumbnails.slice(0, 6)
      row.thumbnail_ids = published.items.slice(0, 6).map(i => i.id)
      row.palette = row.palette.slice(0, 36)
      profile.boards.push(row)
      entry.search.push(index)
    }
    assert(Buffer.byteLength(JSON.stringify(entry.search)) <= 8_000_000)
    updates.push({file, initial, entry})
  }
  for (const {file, initial, entry} of updates) {
    assert(text(file) === initial, "Studio profile changed during staging")
    const temp = file + ".new"
    writeFileSync(temp, JSON.stringify(entry), {mode:0o600, flag:"wx"})
    renameSync(temp, file)
  }
  return {boards:catalog, images:hashes.size, sources:links.size}
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  const {boards, images, sources} = importAtlas(...process.argv.slice(2))
  console.log(JSON.stringify({boards:boards.length, images, sources}))
}
