import { strict as assert } from "node:assert"
import { createHash } from "node:crypto"
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs"
import { dirname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"
import { command, featuredImages } from "./seed.mjs"

const repo = realpathSync(fileURLToPath(new URL("../", import.meta.url)))
const sha = bytes => createHash("sha256").update(bytes).digest("hex")
const parse = bytes => JSON.parse(bytes, (k, v, context) =>
  k === "phash" && typeof v === "number" ? JSON.rawJSON(context.source) : v)
function read(path) {
  const file = lstatSync(path)
  assert(file.isFile() && file.size <= 12_000_000 && realpathSync(path) === path)
  return parse(readFileSync(path, "utf8"))
}
function write(path, data) {
  mkdirSync(dirname(path), {recursive:true})
  writeFileSync(path, JSON.stringify(data), {flag:"wx", mode:0o600})
}

function creditBook(path) {
  const bytes = readFileSync(path)
  assert.equal(sha(bytes), "dcfa561ecc595fcec0e63957de24d1b2bbaefa5502e99b0c98707c008492c330", "Check the original Pour-Discover.json receipt")
  const book = new Map()
  const record = (item, handle, slug) => {
    const {hash, source_url, author, provider, license, license_url, credit = "", changes} = item
    assert(!book.has(hash) && /^[a-f0-9]{64}$/.test(hash) && provider && source_url.startsWith("https://"))
    assert(license && license_url.startsWith("https://") && (!license.startsWith("CC BY") || author))
    book.set(hash,{handle, slug, source_url, author, rights:{provider, license, license_url, credit, changes}})
  }
  const changes = "Resized and converted to WebP by Pour."
  for (const row of parse(bytes).items) {
    record({...row, author:row.creator || "", provider:row.source, license:row.rights, license_url:row.terms_url, changes}, row.handle, row.board)
  }
  const cc0 = {license:"CC0 1.0", license_url:"https://creativecommons.org/publicdomain/zero/1.0/"}
  const dir = join(repo, "examples", "showcase")
  const providers = new Map([["www.artic.edu","Art Institute of Chicago"],["clevelandart.org","Cleveland Museum of Art"]])
  for (const [handle, boards] of Object.entries(read(join(dir,"collections.json")))) {
    for (const {slug,items} of boards) {
      for (const {file,source,author} of items) {
        const hash = sha(readFileSync(join(dir,slug,file)))
        record({hash, source_url:source, author, provider:providers.get(new URL(source).hostname), ...cc0, changes}, handle, slug)
      }
    }
  }
  const project = "https://github.com/wlkr-si/pour/blob/83ee35eabd18b81c0c9a818fa0f3e5e332ba13ee"
  const notice = readFileSync(join(repo,"LICENSE"),"utf8")
  assert.equal(sha(notice),"96e5f560a1b0cddb7cc4115a79b08b8b0a1601f5163b2dcf70ac3cef9e04282f")
  const credit = notice.trim().replace(/\s+/g," ")
  for (const [path,{handle,hash}] of featuredImages(repo)) {
    if (book.has(hash)) continue
    if (path === "/bedroom.jpg") {
      record({hash, source_url:"https://www.artic.edu/artworks/28560/the-bedroom", author:"Vincent van Gogh",
        provider:"Art Institute of Chicago", ...cc0, changes:""}, handle, "objects-in-color")
    } else {
      record({hash, source_url:project + "/site" + path, author:"WLKR.SI", provider:"Pour",
        license:"MIT", license_url:project + "/LICENSE", credit, changes:""}, handle)
    }
  }
  assert.equal(book.size, 4039)
  return book
}

function prepare(root, book, out) {
  const catalogue = read(join(repo,"deploy","atlas.json"))
  const sources = new Set()
  for (const handle of ["mono","atelier"]) {
    const target = join("registry","registry",handle + ".json")
    const account = read(join(root,target))
    const {profile} = account
    assert(account.subject === "showcase-" + handle && account.challenge === "" && profile.verified === true)
    assert(profile.handle === handle && profile.node_url === "https://" + handle + ".pour.sh")
    const home = join(out,"nodes",handle)
    const search = []
    for (const listing of profile.boards) {
      const {slug} = listing
      assert(listing.handle === handle && /^[a-z0-9-]+$/.test(slug))
      const file = join("nodes",handle,"boards",slug,"board.json")
      const board = read(join(root,file))
      const old = account.search.find(b => b.slug === slug)
      assert(board.slug === slug && !board.smart && board.visibility === "public" && old)
      const atlas = catalogue.find(row => row.handle === handle && row.slug === slug)
      if (atlas) {
        const saves = board.items.map(({hash,thumb_sha256,title,caption,source_url}) => [hash,thumb_sha256,title,caption,source_url])
        assert.equal(sha(JSON.stringify(saves)), atlas.content)
      }
      for (const it of board.items.filter(i => i.kind === "save")) {
        const row = book.get(it.hash)
        assert(row && row.handle === handle && (!row.slug || row.slug === slug))
        assert(!it.source_url || it.source_url === row.source_url)
        assert(!it.author || it.author === row.author)
        if (it.rights) assert.deepEqual(it.rights, row.rights)
        assert(!sources.has(row.source_url))
        sources.add(row.source_url)
        Object.assign(it, {source_url:row.source_url, author:row.author, rights:row.rights})
        book.delete(it.hash)
      }
      write(join(out,file),board)
      const {index} = command(home)("registry","index",slug)
      assert(!index.partial && index.slug === slug && old.saves.length === index.saves.length)
      for (const [i,save] of index.saves.entries()) {
        const former = old.saves[i]
        assert.equal(former.item.hash, save.item.hash)
        assert(save.item.rights && save.item.source_url && save.source_key)
        if (former.labels?.includes(save.labels)) save.labels = former.labels
      }
      search.push(index)
    }
    assert(Buffer.byteLength(JSON.stringify(search)) < 8_000_000)
    write(join(out,target),{...account,search})
  }
  assert.equal(book.size, 0)
  return {images:sources.size}
}

let tmp
try {
  const [root,receipt,out] = process.argv.slice(2)
  assert(root && receipt && out && process.env.POUR_BIN, "Usage: node deploy/atlas-credits.mjs STAGED_DATA Pour-Discover.json NEW_DIRECTORY")
  assert(!existsSync(out))
  const data = realpathSync(root)
  assert(data !== "/data" && data !== resolve(process.env.POUR_DATA_DIR || "/data"))
  const book = creditBook(receipt)
  tmp = mkdtempSync(resolve(out) + ".partial-")
  const result = prepare(data,book,tmp)
  assert(!lstatSync(out,{throwIfNoEntry:false}))
  renameSync(tmp, resolve(out))
  tmp = null
  console.log(JSON.stringify(result))
} catch (error) {
  if (tmp) rmSync(tmp,{recursive:true,force:true})
  console.error(JSON.stringify({code:"credits_refused",error:error.message}))
  process.exitCode = 1
}
