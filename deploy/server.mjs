import { spawn } from "node:child_process"
import { readFile } from "node:fs/promises"
import { lstatSync, readFileSync } from "node:fs"
import { createServer, request } from "node:http"
import { isIP } from "node:net"
import { extname, join, resolve } from "node:path"
import { createGzip } from "node:zlib"
import { seed, featuredImages } from "./seed.mjs"

const env = process.env
const data = resolve(env.POUR_DATA_DIR)
const app = env.POUR_APP_DIR
const loopback = "127.0.0.1"
const registryPort = Number(env.POUR_INTERNAL_PORT || 4191)
if (!Number.isInteger(registryPort) || registryPort < 1024 || registryPort > 65533) throw Error("Invalid POUR_INTERNAL_PORT")
const catalogue = join(data, "registry", "edition.json")
const manifest = lstatSync(catalogue,{throwIfNoEntry:false})
if (manifest && !manifest.isFile()) throw Error("Invalid edition file")
const published = Boolean(manifest)
const publishers = published ? JSON.parse(readFileSync(catalogue, "utf8")).publishers : []
if (!Array.isArray(publishers) || publishers.length > 48 || publishers.length + registryPort + 2 > 65535 ||
    new Set(publishers).size !== publishers.length || publishers.some(h => typeof h !== "string" || !/^pour-[a-z0-9-]{1,19}$/.test(h))) {
  throw Error("Invalid publishers")
}
const nodes = ["atelier", "mono", ...publishers].map((handle, index) => {
  const key = "POUR_" + handle.toUpperCase()
  const prefix = "/nodes/" + handle
  const url = publishers.includes(handle) ? new URL(prefix, env.POUR_PUBLIC_ORIGIN) : new URL(env[key + "_ORIGIN"])
  if (!["http:", "https:"].includes(url.protocol) || url.username || url.password || url.search || url.hash ||
      !["/", prefix].includes(url.pathname)) throw Error("Invalid " + key + "_ORIGIN")
  const host = publishers.includes(handle) ? "" : env[key + "_HOST"] || (url.pathname === "/" ? url.hostname : "")
  return { handle, home:join(data, "nodes", handle), port:registryPort + 1 + index, url, prefix, host:host.toLowerCase() }
})

const featured = featuredImages(app)
const types = {
  ".html":"text/html; charset=utf-8", ".js":"text/javascript; charset=utf-8", ".css":"text/css; charset=utf-8",
  ".svg":"image/svg+xml", ".png":"image/png", ".jpg":"image/jpeg", ".webp":"image/webp", ".ttf":"font/ttf",
  ".sh":"text/plain; charset=utf-8", ".txt":"text/plain; charset=utf-8"
}
const web = /^\/(?:mark\.svg|styles\/(?:pour|fonts)\.css|pour\.js|(?:node|claim|discover)\.(?:html|js))$/
const site = /^\/(?:index\.html|docs\/[\w-]+\.html|favicon\.svg|og\.png|pour-mark-(?:dark|light)\.svg|bedroom\.jpg|(?:fonts|styles|scripts|portfolio)\/[\w-]+\.[\w]+)$/
const registry = /^\/(?:claim\/?|discover|(?:@|u\/)[\w-]+\/?|api\/(?:config|discover|handles\/[\w-]+))$/
const publicNode = /^\/(?:index\.html|\.well-known\/pour\.json|profile\.json|feed\.xml|oembed\.json|(?:og|taste)\.png|b\/[\w-]+(?:\/(?:index\.html|(?:og|taste|sheet)\.png)?)?|boards\/[\w-]+\/(?:board\.json|design\.md)|(?:blobs|thumbs|previews|published)\/[a-f0-9]{64})?$/

function send(res, status, body = "", type = "text/plain; charset=utf-8") {
  res.writeHead(status, { "Content-Type":type, "Content-Length":Buffer.byteLength(body) })
  res.end(body)
}

async function asset(res, file) {
  const body = await readFile(join(app, file))
  send(res, 200, body, types[extname(file)])
}

function acceptsGzip(req) {
  return req.headers["accept-encoding"]?.split(",").some(value => {
    const [encoding, quality = "q=1"] = value.trim().toLowerCase().split(/\s*;\s*/)
    return encoding === "gzip" && quality.startsWith("q=") && Number(quality.slice(2)) > 0
  })
}

function proxy(req, res, port, path, transform) {
  const headers = {}
  if (port === registryPort) {
    const forwarded = req.headers["x-forwarded-for"]?.split(",").at(-1).trim()
    headers["x-forwarded-for"] = env.POUR_TRUST_PROXY === "1" && isIP(forwarded) ? forwarded : req.socket.remoteAddress
    for (const key of ["authorization", "content-type", "content-length"]) {
      if (req.headers[key]) headers[key] = req.headers[key]
    }
  }
  const upstream = request({
    host:loopback, port, path, method:req.method === "HEAD" ? "GET" : req.method, headers, timeout:30000
  }, response => {
    const { statusCode, headers } = response
    if (port === registryPort && req.method === "GET" && statusCode === 200 &&
        /^\/api\/handles\/[a-z0-9_-]{3,24}$/.test(path)) {
      res.setHeader("Access-Control-Allow-Origin", "*")
    }
    for (const key of ["content-type", "cache-control", "content-security-policy", "access-control-allow-origin", "retry-after"]) {
      if (headers[key]) res.setHeader(key, headers[key])
    }
    if (published && port !== registryPort && statusCode === 200 && !/\bno-store\b/i.test(headers["cache-control"] || "")) {
      res.setHeader("Cache-Control", "public, max-age=0, must-revalidate")
    }
    response.on("error", fail)
    if (transform && statusCode === 200) {
      let body = ""
      response.setEncoding("utf8")
      response.on("data", chunk => { body += chunk })
      response.on("end", () => send(res, 200, transform(body), headers["content-type"]))
    } else {
      const compressible = statusCode === 200 && req.method !== "POST" &&
        /^(?:application\/json|text\/html)\b/i.test(headers["content-type"]) && Number(headers["content-length"]) >= 1024
      if (compressible) res.setHeader("Vary", "Accept-Encoding")
      if (compressible && acceptsGzip(req)) {
        res.setHeader("Content-Encoding", "gzip")
        const gzip = createGzip({level:4})
        gzip.on("error", fail)
        response.pipe(gzip).pipe(res)
        return
      }
      if (headers["content-length"]) res.setHeader("Content-Length", headers["content-length"])
      res.writeHead(statusCode)
      response.pipe(res)
    }
  })
  function fail() {
    if (res.headersSent) res.destroy()
    else send(res, 502, "Upstream unavailable")
  }
  upstream.on("timeout", () => upstream.destroy())
  upstream.on("error", fail)
  res.on("close", () => upstream.destroy())
  if (req.method === "POST") req.pipe(upstream)
  else upstream.end()
}

function serveNode(req, res, node, path, query, prefix) {
  if (web.test(path)) return asset(res, "web" + path)
  if (!publicNode.test(path)) return send(res, 404)
  const { port, url } = node
  if (!prefix) return proxy(req, res, port, path + query)
  const base = url.origin + prefix
  if (path === "/oembed.json") {
    const params = new URLSearchParams(query)
    const link = params.get("url")
    if (!link?.startsWith(base + "/b/")) return send(res, 400)
    params.set("url", url.origin + link.slice(base.length))
    query = "?" + params
  }
  const document = path === "/" || path === "/index.html" || /^\/b\/[\w-]+(?:\/(?:index\.html)?)?$/.test(path)
  const metadata = ["/profile.json", "/.well-known/pour.json", "/feed.xml", "/oembed.json"].includes(path)
  proxy(req, res, port, path + query, document || metadata ? body => body
    .replaceAll(url.origin, base)
    .replaceAll(encodeURIComponent(url.origin), encodeURIComponent(base))
    .replace(/(href|src)="\//g, '$1="' + prefix + "/") : null)
}

async function route(req, res) {
  res.setHeader("X-Content-Type-Options", "nosniff")
  const path = req.url.split("?", 1)[0]
  const query = req.url.slice(path.length)
  const host = req.headers.host?.split(":")[0].toLowerCase()
  const read = req.method === "GET" || req.method === "HEAD"
  for (const node of nodes) {
    if (node.host && host === node.host) return read ? serveNode(req, res, node, path, query, "") : send(res, 404)
  }
  if (req.method === "POST" && path === "/api/reports") return proxy(req, res, registryPort, path)
  if (req.method === "POST" && /^\/api\/handles\/(claim|verify|refresh)$/.test(path)) {
    if (!env.CLERK_PUBLISHABLE_KEY) return send(res, 503, '{"code":"unavailable","message":"Sign-in is not configured."}', "application/json")
    return proxy(req, res, registryPort, path + query)
  }
  if (!read) return send(res, 404)
  if (path === "/healthz") return send(res, 200, '{"ok":true}', "application/json")
  if (path === "/download/mac") {
    res.writeHead(302, {
      Location:"https://github.com/wlkr-si/pour/releases/latest/download/Pour-macOS-arm64.zip",
      "Cache-Control":"no-store"
    })
    return res.end()
  }
  if (path === "/install") return asset(res, "deploy/install.sh")
  if (path === "/") return asset(res, "site/index.html")
  if (path === "/rights" || path === "/rights/") return asset(res, "site/docs/rights.html")
  if (path === "/chair" || path === "/chair/") return asset(res, "site/docs/chair.html")
  if (path === "/first-run" || path === "/first-run/") return asset(res, "site/docs/first-run.html")
  if (path === "/rain" || path === "/rain/") return asset(res, "site/docs/rain.html")
  const image = featured.get(path)
  if (image) return proxy(req, res, nodes.find(node => node.handle === image.handle).port, "/blobs/" + image.hash)
  if (path === "/docs" || path === "/docs/") return asset(res, "site/docs/index.html")
  if (web.test(path)) return asset(res, "web" + path)
  if (site.test(path)) return asset(res, "site" + path)
  if (registry.test(path)) {
    const demo = nodes.find(node => node.url.pathname !== "/" && ["/@" + node.handle, "/u/" + node.handle].includes(path.replace(/\/$/, "")))
    return proxy(req, res, registryPort, path + query, demo && (body => body.replace('content="/og.png"', 'content="' + demo.url.href + '/og.png"')))
  }
  for (const node of nodes) {
    if (path !== node.prefix && !path.startsWith(node.prefix + "/")) continue
    const relative = path.slice(node.prefix.length) || "/"
    if (node.url.pathname === "/") {
      if (!publicNode.test(relative) && !web.test(relative)) return send(res, 404)
      res.writeHead(308, { Location:node.url.origin + relative + query })
      return res.end()
    }
    return serveNode(req, res, node, relative, query, node.prefix)
  }
  send(res, 404)
}

const server = createServer((req, res) => {
  route(req, res).catch(error => send(res, error.code === "ENOENT" ? 404 : 500))
})
const children = new Set()
let stopping = false
function stop(code) {
  if (stopping) return
  stopping = true
  process.exitCode = code
  server.close()
  server.closeAllConnections()
  for (const child of children) child.kill()
}
function start(home, port, args) {
  const child = spawn(env.POUR_BIN, [...args, "--port", String(port), "--json"], {
    env:{ ...env, POUR_HOME:home, POUR_TRUST_PROXY:"1", POUR_EDITION_ROOT:published ? data : "" }, stdio:["ignore", "pipe", "inherit"]
  })
  children.add(child)
  return new Promise((resolve, reject) => {
    child.once("error", reject)
    child.once("exit", () => {
      children.delete(child)
      if (!stopping) {
        console.error("Pour stopped on port", port)
        stop(1)
      }
      resolve()
    })
    child.stdout.once("data", data => {
      if (data.toString().includes('"port":' + port)) resolve()
      else reject(Error("Pour could not start on port " + port))
    })
  })
}

if (!published) seed(data, nodes)
process.on("SIGINT", () => stop(0))
process.on("SIGTERM", () => stop(0))
server.on("error", error => {
  console.error(error.message)
  stop(1)
})
try {
  await Promise.all([
    start(join(data, "registry"), registryPort, ["registry", "serve"]),
    ...nodes.map(node => start(node.home, node.port, ["serve"]))
  ])
  if (!stopping) server.listen(Number(env.PORT || 8791), env.POUR_BIND || "0.0.0.0")
} catch (error) {
  console.error(error.message)
  stop(1)
}
