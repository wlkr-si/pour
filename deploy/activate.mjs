import { strict as assert } from "node:assert"
import { createHash } from "node:crypto"
import { lstatSync, mkdirSync, readFileSync, readdirSync, realpathSync, renameSync, writeFileSync } from "node:fs"
import { dirname, join, resolve } from "node:path"
import { parseArgs } from "node:util"
import { sourceKey } from "./source-key.mjs"

const {values,positionals} = parseArgs({allowPositionals:true,options:{
  approve:{type:"string"}, seal:{type:"string"}, json:{type:"boolean"}
}})
const [mode,dir] = positionals
const hex = /^[a-f0-9]{64}$/
const edition = "registry/edition.json"
const neighbors = "registry/neighbors"
const examples = ["atelier","mono"]
const sha = data => createHash("sha256").update(data).digest("hex")
const stat = path => lstatSync(path,{throwIfNoEntry:false,bigint:true})
const record = name => "registry/registry/" + name + ".json"

function identity(path) {
  const s = stat(path)
  if (!s) return null
  assert((s.isFile() || s.isDirectory()) && realpathSync(path) === path,"Unexpected filesystem entry")
  return s.dev + "/" + s.ino
}

function read(path) {
  assert(identity(path) && stat(path).isFile() && stat(path).size <= 16_000_000n)
  return JSON.parse(readFileSync(path,"utf8").replace(/("phash"\s*:\s*)(\d+)/g,'$1"$2"'))
}

function inventory(root, full) {
  const files = createHash("sha256"), status = createHash("sha256")
  let count = 0
  function visit(path) {
    const file = join(root,path)
    const s = stat(file)
    assert(s && !s.isSymbolicLink(),"Missing file or symbolic link in stage")
    if (s.isDirectory()) {
      for (const part of readdirSync(file).sort()) visit(join(path,part))
      return
    }
    assert(s.isFile() && s.size > 0n && s.size < 16_000_000n,"Invalid staged file")
    count++
    status.update(path + "\0" + [s.dev,s.ino,s.size,s.ctimeNs,s.mtimeNs].join("/") + "\n")
    if (full) files.update(path + "\0" + sha(readFileSync(file)) + "\n")
  }
  for (const folder of ["nodes","registry"]) visit(folder)
  return {count,status:status.digest("hex"),seal:full ? files.digest("hex") : undefined}
}

function catalog(root) {
  const data = read(join(root,edition))
  const names = data.publishers
  assert(hex.test(data.digest) && hex.test(data.moderation))
  assert(Array.isArray(names) && names.length && names.length <= 48 && new Set(names).size === names.length)
  assert(names.every(n => typeof n === "string" && /^pour-[a-z0-9-]{1,19}$/.test(n)))
  return data
}

function account(root,name) {
  const a = read(join(root,record(name)))
  const origin = examples.includes(name) ? "https://" + name + ".pour.sh" : "https://pour.sh/nodes/" + name
  assert(a.subject === "showcase-" + name && a.challenge === "" && a.profile.verified === true &&
    a.profile.handle === name && a.profile.node_url === origin, "Publisher collision")
  assert(a.profile.boards.length === a.search.length && new Set(a.search.map(i => i.slug)).size === a.search.length,"Invalid index count")
  return a
}

function verifyIndex(account,board) {
  const index = account.search.find(i => i.slug === board.slug)
  const saves = board.items.filter(i => i.kind === "save")
  assert(index && !index.partial && index.saves.length === saves.length,"Incomplete search index")
  assert.deepEqual(index.tags,board.tags)
  for (const [i,save] of saves.entries()) {
    const {item,source_key} = index.saves[i]
    assert(save.rights?.license?.trim() && save.rights.provider?.trim() && save.rights.license_url?.startsWith("https://") &&
      save.source_url?.startsWith("https://") && hex.test(save.hash) && source_key === sourceKey(save.source_url),"Incomplete credit")
    if (save.rights.license.startsWith("CC BY") || save.rights.license === "MIT") {
      assert(save.author?.trim() && (item.author?.trim() || save.rights.credit?.includes(save.author.trim())), "Missing creator in search")
    }
    if (save.rights.license === "MIT") assert(save.rights.credit?.includes("Permission is hereby granted"),"Missing MIT notice")
    for (const key of ["kind","hash","id","source_url","width","height","mime","tags","created_at"]) {
      assert.deepEqual(item[key] || null,save[key] || null,"Search mismatch for " + key)
    }
    for (const key of ["title","caption","author"]) {
      const value = save[key] || ""
      const urlOnly = /^https?:\/\/[^ \r\n]*$/i.test(value.trim())
      assert.equal(item[key] || "",urlOnly ? "" : value,"Search mismatch for " + key + " on " + save.id)
    }
    for (const key of ["license","license_url","provider","changes","credit"]) {
      assert.equal(item.rights[key] || "",save.rights[key] || "","Search credit mismatch")
    }
  }
}

function credits(root,stage,name) {
  const old = account(root,name), next = account(stage,name)
  const paths = [record(name)]
  assert.deepEqual({...old,search:null},{...next,search:null},"Profile changed")
  for (const {slug} of old.profile.boards) {
    assert(/^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug))
    const path = join("nodes",name,"boards",slug,"board.json")
    const before = read(join(root,path)), after = read(join(stage,path))
    assert(before.visibility === "public" && before.slug === slug && !before.smart)
    for (const [i,item] of before.items.entries()) {
      if (item.kind !== "save") continue
      const save = after.items[i]
      assert(save.rights && save.source_url?.startsWith("https://"))
      for (const key of ["rights","author","source_url"]) if (!item[key]) item[key] = save[key]
    }
    assert.deepEqual(before,after,"Unexpected changes in credit overlay")
    verifyIndex(next,after)
    paths.push(path)
  }
  return paths
}

function verifyDecisions(root,digest) {
  const path = join(root,"registry/moderation.json")
  assert.equal(sha(identity(path) ? readFileSync(path) : "[]"),digest,"Moderation changed")
}

function plan(root,stage,approved) {
  const data = catalog(stage)
  assert.equal(data.digest,approved)
  const prior = identity(join(root,edition)) ? catalog(root).publishers : []
  assert(prior.every(name => data.publishers.includes(name)),"Retiring a publisher requires a separate review")
  const steps = []
  function add(path,replace) {
    const live = join(root,path)
    const from = join(stage,path)
    const before = identity(live), after = identity(from)
    assert(Boolean(before) === replace && after && identity(dirname(live)),"Unexpected destination at " + path)
    assert.equal(stat(from).dev,stat(dirname(live)).dev,"Use one filesystem")
    steps.push({path,before,after})
  }
  for (const name of data.publishers) {
    const existing = prior.includes(name)
    if (existing) account(root,name)
    const publisher = account(stage,name)
    const {profile} = publisher
    const folder = join("nodes",name)
    const config = read(join(stage,folder,"pour.json"))
    assert(config.handle === name && config.claim_token === "" && config.node_url === "https://pour.sh")
    assert.deepEqual(readdirSync(join(stage,folder)).sort(),["blobs","boards","pour.json","thumbs"])
    assert.deepEqual(readdirSync(join(stage,folder,"boards")).sort(),profile.boards.map(b => b.slug).sort())
    for (const {slug,handle} of profile.boards) {
      assert(/^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug) && handle === name)
      const folderPath = join(stage,folder,"boards",slug)
      assert.deepEqual(readdirSync(folderPath),["board.json"])
      const b = read(join(folderPath,"board.json"))
      verifyIndex(publisher,b)
      assert(b.visibility === "public" && !b.smart && b.slug === slug && b.items.length &&
        b.items.every(it => it.kind === "save" && it.rights && it.source_url?.startsWith("https://")))
    }
    add(folder,existing)
    add(record(name),existing)
  }
  for (const name of examples) {
    if (identity(join(stage,record(name)))) {
      for (const file of credits(root,stage,name)) add(file,true)
    } else account(root,name)
  }
  if (identity(join(stage,neighbors))) add(neighbors,prior.length > 0 && Boolean(identity(join(root,neighbors))))
  else assert(!identity(join(root,neighbors)),"Missing neighbour index")
  add(edition,prior.length > 0)
  verifyDecisions(root,data.moderation)
  return {digest:approved,moderation:data.moderation,steps}
}

function move(src,dest,id) {
  assert(id && identity(src) === id && !identity(dest),"File changed during activation")
  mkdirSync(dirname(dest),{recursive:true,mode:0o700})
  assert(identity(dirname(dest)))
  renameSync(src,dest)
}

function run() {
  assert(positionals.length === 2 && ["inspect","prepare","publish","restore"].includes(mode),
    "Usage: node deploy/activate.mjs inspect STAGE | prepare|publish|restore DATA --approve DIGEST --seal SEAL --json")
  const root = realpathSync(resolve(dir))
  if (mode === "inspect") return {mode,digest:catalog(root).digest,...inventory(root,true)}
  const {approve,seal} = values
  assert(hex.test(approve) && hex.test(seal),"Supply both reviewed digests")
  const vault = join(root,".editions",approve)
  const stage = join(vault,"incoming"), saved = join(vault,"previous")
  const receipt = join(vault,"prepared.json"), journal = join(vault,"journal.json")
  assert(identity(stage) && stat(stage).isDirectory())
  if (mode === "restore") {
    const log = read(journal)
    assert(log.digest === approve && log.seal === seal && !identity(join(vault,"restored.json")))
    const decisions = join(root,"registry/moderation.json")
    if (!log.steps.find(s => s.path === edition).before && identity(decisions)) {
      const latest = new Map(read(decisions).map(d => [d.id,d.status]))
      assert(![...latest.values()].includes("hidden"),"An unmoderated legacy release would lift active restrictions")
    }
    for (const {path,before,after} of log.steps.reverse()) {
      assert(/^(?:nodes\/pour-[a-z0-9-]+|nodes\/(?:mono|atelier)\/boards\/[a-z0-9-]+\/board\.json|registry\/(?:edition\.json|neighbors|registry\/(?:mono|atelier|pour-[a-z0-9-]+)\.json))$/.test(path))
      const live = join(root,path), from = join(stage,path), backup = join(saved,path)
      if (!identity(from)) move(live,from,after)
      assert.equal(identity(from),after)
      if (identity(backup)) move(backup,live,before)
      assert.equal(identity(live),before)
    }
    writeFileSync(join(vault,"restored.json"),JSON.stringify({digest:approve}),{flag:"wx",mode:0o600,flush:true})
    return {mode,digest:approve,paths:log.steps.length}
  }
  assert(!identity(journal) && !identity(saved),"Use a fresh release directory")
  const listing = inventory(stage,mode === "prepare")
  const log = {...plan(root,stage,approve),status:listing.status,seal}
  if (mode === "prepare") {
    assert.equal(listing.seal,seal,"Staged files differ")
    writeFileSync(receipt,JSON.stringify(log),{flag:"wx",mode:0o600,flush:true})
  } else {
    assert.deepEqual(log,read(receipt),"Prepared files changed")
    writeFileSync(journal,JSON.stringify(log),{flag:"wx",mode:0o600,flush:true})
    for (const {path,before,after} of log.steps) {
      if (before) move(join(root,path),join(saved,path),before)
      move(join(stage,path),join(root,path),after)
    }
  }
  return {mode,digest:approve,seal,paths:log.steps.length,files:listing.count}
}

try {
  console.log(JSON.stringify(run()))
} catch (error) {
  console.error(JSON.stringify({code:"activation_refused",error:error.message.split("\n")[0].slice(0,256)}))
  process.exitCode = 1
}
