import { strict as assert } from "node:assert"
import { createHash } from "node:crypto"
import { existsSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs"
import { dirname, join, resolve } from "node:path"
import { parseArgs } from "node:util"
import { sourceKey } from "./source-key.mjs"
import { command, listing } from "./seed.mjs"

const {values, positionals} = parseArgs({
  allowPositionals:true, options:{
    origin:{ type:"string", default:"https://pour.sh" }, moderation:{ type:"string" }, selection:{type:"string", default:"selection.json"},
    approve:{ type:"string" }, out:{ type:"string" }, json:{ type:"boolean" }
  }
})
const [mode, directory] = positionals
const hex = /^[a-f0-9]{64}$/
const slug = /^[a-z0-9]+(?:-[a-z0-9]+)*$/
const sha = content => createHash("sha256").update(content).digest("hex")
const clean = s => String(s ?? "").replace(/[\p{Cc}\s]+/gu, " ").trim()
const publicTerms = new Set([
  "https://www.nypl.org/research/collections/digital-collections/public-domain",
  "https://www.nga.gov/artworks/free-images-and-open-access",
  "https://creativecommons.org/publicdomain/mark/1.0/",
  "https://creativecommons.org/share-your-work/public-domain/pdm/",
  "https://guides.loc.gov/p-and-p-rights-and-restrictions",
  "https://www.copyright.gov/title17/92chap1.html#105",
  "https://www.digitalcommonwealth.org/about/rights"
])

function terms(row) {
  const {license, maker} = row
  if (license === "Public domain") return publicTerms.has(row.license_url) || publicTerms.has(row.license_url + "/")
  if (license === "MIT") {
    const name = row.url.split("/").at(-1)
    const repo = "https://github.com/uiverse-io/galaxy/blob/adbd2adde0a299a3956ea288fb444ec01891ca41/"
    return row.source === "Uiverse" && row.license_url === repo+"LICENSE" && row.url.startsWith(repo) &&
      clean(maker) && name.startsWith(maker+"_") && name.endsWith(".html") &&
      sha(row.credit) === "442792ba5224f02ee7b7afc1c7d00d0b154a2ca4a7d35c4b847f984740d6ffec"
  }
  const url = row.license_url.replace(/(?:\/deed\.en|\/)?$/, "/")
  if (/^CC0( 1\.0)?$/.test(license)) return url === "https://creativecommons.org/publicdomain/zero/1.0/"
  const [,family,version,region] = /^CC (BY(?:-SA)?) ([1234]\.0|2\.5)(?: ([A-Z]{2,3}))?$/.exec(license) ?? []
  if (!family || !clean(maker) || /^(?:unknown|anonymous|n\/a)$/i.test(clean(maker))) return false
  return url === ["https://creativecommons.org/licenses",family,version,...(region ? [region] : []),""].join("/").toLowerCase()
}

function url(s) {
  const u = new URL(s)
  assert(u.protocol === "https:" && u.hostname.includes(".") && !u.username && !u.password &&
    !u.port && !/^[0-9.]+$/.test(u.hostname) && !/\.(?:local|internal|test|invalid)$/.test(u.hostname) &&
    !/[\p{Cc}\\]/u.test(s) && !/[?&](?:access_token|token|signature|x-amz-signature|api_key|key)=/i.test(s), "Use an open HTTPS permalink")
}

function read(path, limit = 16_000_000) {
  const file = lstatSync(path)
  assert(file.isFile() && file.size > 0 && file.size <= limit && realpathSync(path) === path, "Invalid input " + path)
  return readFileSync(path)
}

function put(path, data) {
  mkdirSync(dirname(path), {recursive:true})
  writeFileSync(path, data, {flag:"wx"})
}

function unique(set, key) {
  assert(key && !set.has(key), "Missing or repeated key " + key)
  set.add(key)
}

function item(row, meta, created_at) {
  const {hash, width, height, license, license_url, url:source_url} = row
  const {thumb_sha256,palette,phash} = meta
  assert(meta.hash === hash && hex.test(hash) && hex.test(row.raw) && /^\d{1,20}$/.test(phash) && BigInt(phash) <= 18446744073709551615n)
  assert([width,height].every(n => Number.isSafeInteger(n) && n >= 275 && n <= 4096))
  assert(Array.isArray(palette) && palette.length > 0 && palette.length <= 32)
  url(source_url)
  url(row.src)
  assert(hex.test(thumb_sha256) && hex.test(meta.preview_sha256))
  assert(terms(row) && clean(row.evidence) && clean(row.source) && clean(row.title), "Check the license and provenance of " + row.id)
  const author = clean(row.maker)
  const provider = clean(row.source)
  const credit = clean(row.credit)
  const rights = {license,license_url,credit,provider,changes:clean(row.changes) || "Resized and converted to WebP by Pour."}
  const maker = provider.startsWith(author + " (") ? "" : author
  const caption = [...new Set([maker,clean(row.year),provider].filter(Boolean))].join(" · ")
  return {id:hash.slice(0,16),kind:"save",title:clean(row.title),hash,mime:"image/webp",thumb_sha256,width,height,
    author,caption,section:clean(row.section),source_url,tags:[...new Set(row.tags.map(clean).filter(Boolean))].slice(0,24),
    rights,palette,phash:JSON.rawJSON(phash),created_at}
}

function edition(root, destination, moderation) {
  const {origin} = values
  assert(origin === "https://pour.sh" || /^http:\/\/127\.0\.0\.1:\d{2,5}$/.test(origin))
  const approval = createHash("sha256").update(origin).update(read(moderation))
  const input = (...parts) => {
    const data = read(join(root,...parts))
    approval.update(data)
    return JSON.parse(data)
  }
  const {version,published_at:updated_at,first_published,publishers,baseline = [],baseline_sources = [],baseline_raw = [],neighbors = false} = input(values.selection)
  assert(version === 1 && Number.isSafeInteger(updated_at) && updated_at > 0)
  assert(publishers.length > 0 && publishers.length <= 48 && baseline.every(hash => hex.test(hash)))
  for (const prior of [baseline,baseline_sources,baseline_raw]) {
    assert(Array.isArray(prior) && new Set(prior).size === prior.length && prior.every(hash => hex.test(hash)))
  }
  const handles = new Set(), hashes = new Set(baseline), originals = new Set(baseline_raw), links = new Set(), sources = new Set(baseline_sources)
  const latest = new Map(JSON.parse(read(moderation)).map(d => {
    assert(hex.test(d.id) && hex.test(d.hash) && (d.source_key === "" || hex.test(d.source_key)) &&
      ["hidden","dismissed","restored"].includes(d.status), "Invalid moderation record")
    return [d.id,d]
  }))
  const blocked = [...latest.values()].filter(d => d.status === "hidden")
  const licenses = new Map()
  let count = 0, storage = 0
  for (const {handle, name:display_name, bio, boards} of publishers) {
    assert(/^pour-[a-z0-9-]{1,19}$/.test(handle) && slug.test(handle) && display_name && bio)
    unique(handles,handle)
    assert(boards.length && boards.length <= 100)
    const home = destination && join(destination,"nodes",handle)
    const pinned_boards = [boards[0].slug]
    const shared = {handle,node_url:origin + "/nodes/" + handle,bio,sheets:true}
    const profile = {...shared,display_name,verified:true,pinned_boards,boards:[]}
    const search = []
    const slugs = new Set()
    let totalThumbs = 0, size = 0
    if (home) put(join(home,"pour.json"),JSON.stringify({protocol:1,handle,display_name,bio,pinned_boards,node_url:origin,avatar_hash:"",claim_token:"",updated_at,boards:[]}))
    for (const {slug:key,title,description,tags,items:ids} of boards) {
      assert(slug.test(key) && title && description && Array.isArray(tags) && ids.length && ids.length <= 512)
      unique(slugs,key)
      const board = {slug:key,title,description,tags,visibility:"public",items:[],flows:[]}
      let bytes = 0
      for (const id of ids) {
        assert(/^[a-f0-9]{24}$/.test(id))
        const row = input("receipts",id + ".json")
        const meta = input("analysis",id + ".json")
        assert(id === row.id && sha(row.url).slice(0,24) === id)
        const stamp = first_published ? first_published[id] : updated_at - size
        assert(Number.isSafeInteger(stamp) && stamp > 0 && stamp <= updated_at, "Invalid publication date for " + id)
        const save = item(row,meta,stamp)
        size++
        const {hash} = save
        unique(hashes,hash)
        unique(links,row.url)
        unique(originals,row.raw)
        const key = sourceKey(row.url)
        unique(sources,key)
        assert(!blocked.some(d => d.hash === hash || d.source_key === key), "Suppressed work " + id)
        licenses.set(row.license,(licenses.get(row.license) || 0) + 1)
        for (const [folder,ext,digest,length,subpath] of [
          ["output",".webp",hash,row.bytes,["blobs",hash.slice(0,2),hash+".webp"]],
          ["thumbs",".png",meta.thumb_sha256,meta.thumb_bytes,["thumbs",hash+"_400.png"]],
          ["previews",".jpg",meta.preview_sha256,meta.preview_bytes,null]
        ]) {
          const data = read(join(root,folder,id + ext))
          assert(data.length === length && sha(data) === digest, "Changed media " + id)
          storage += length
          if (folder === "thumbs") totalThumbs += length
          if (folder === "output") bytes += length
          if (destination) {
            const edge = join(destination,"edge","pour.sh","nodes",handle,folder === "output" ? "blobs" : folder,hash + ext)
            put(edge,data)
            if (subpath) {
              const local = join(home,...subpath)
              mkdirSync(dirname(local),{recursive:true})
              linkSync(edge,local)
            }
          }
        }
        board.items.push(save)
      }
      count++
      const manifest = JSON.stringify(board)
      assert(bytes < 245_000_000 && Buffer.byteLength(manifest) < 7_900_000, "Split board " + key)
      if (!home) continue
      put(join(home,"boards",key,"board.json"),manifest)
      const {index} = command(home)("registry","index",key)
      assert(index.slug === key && !index.partial && index.saves.length === ids.length)
      for (const [i,entry] of index.saves.entries()) {
        assert(entry.item.hash === board.items[i].hash && entry.item.rights && hex.test(entry.source_key))
        assert.equal(entry.item.created_at,board.items[i].created_at,"Build the current Pour CLI to preserve dates")
        assert(entry.source_key === sourceKey(board.items[i].source_url), "Mismatched source " + entry.item.id)
      }
      search.push(index)
      const row = listing(board,shared,Math.max(...board.items.map(it => it.created_at)))
      row.thumbnails = row.thumbnails.slice(0,6)
      row.thumbnail_ids = board.items.slice(0,6).map(it => it.id)
      row.palette = row.palette.slice(0,16)
      row.tags = board.tags
      profile.boards.push(row)
    }
    assert(totalThumbs < 245_000_000 && size <= 2300 && Buffer.byteLength(JSON.stringify(search)) < 8_000_000, "Split publisher " + handle)
    if (destination) put(join(destination,"registry","registry",handle+".json"),JSON.stringify({subject:"showcase-"+handle,challenge:"",profile,search}))
  }
  if (neighbors) {
    for (const hash of hashes) {
      const path = ["neighbors",hash.slice(0,2),hash+".json"]
      const related = input(...path)
      assert(Array.isArray(related) && related.length > 0 && related.length <= 256 && new Set(related).size === related.length)
      assert(related.every(h => hashes.has(h) && h !== hash), "Unknown neighbor")
      if (destination) put(join(destination,"registry",...path),JSON.stringify(related))
    }
  }
  const digest = approval.digest("hex")
  assert(sha(read(moderation)) === initial, "Moderation changed during review")
  if (destination) {
    assert(digest === values.approve, "Review changed, stage canceled")
    put(join(destination,"registry","edition.json"),JSON.stringify({publishers:[...handles],digest,updated_at,moderation:initial}))
  }
  return {mode,digest,publishers:handles.size,boards:count,images:links.size,bytes:storage,neighbors,licenses:Object.fromEntries(licenses)}
}

let initial, tmp
try {
  assert(positionals.length === 2 && values.moderation && ["review","stage"].includes(mode),
    "Usage: node deploy/edition.mjs review|stage ARCHIVE --moderation FILE [--selection FILE.json] [--out NEW_DIRECTORY --approve DIGEST] --json")
  assert(/^[a-z0-9][a-z0-9-.]{0,126}\.json$/.test(values.selection), "Use a selection in the archive root")
  const root = realpathSync(directory)
  const decisions = resolve(values.moderation)
  initial = sha(read(decisions))
  if (mode === "stage") {
    assert(process.env.POUR_BIN && values.out && hex.test(values.approve) && !existsSync(values.out))
    tmp = mkdtempSync(resolve(values.out) + ".partial-")
  }
  const result = edition(root,tmp,decisions)
  if (tmp) {
    assert(!lstatSync(values.out,{throwIfNoEntry:false}))
    renameSync(tmp,resolve(values.out))
    tmp = null
  }
  console.log(JSON.stringify(result))
} catch (error) {
  if (tmp) rmSync(tmp,{recursive:true,force:true})
  console.error(JSON.stringify({code:"edition_refused",error:error.message}))
  process.exitCode = 1
}
