import { createHash } from "node:crypto"
import { existsSync, readFileSync, writeFileSync } from "node:fs"
import { join } from "node:path"
import { chromium } from "playwright-core"
import { PNG } from "pngjs"

const [input, output, maximum] = process.argv.slice(2)
const limit = Number(maximum || 10000)
if (!input || !output || !Number.isInteger(limit) || limit < 1) throw Error("Use INPUT.jsonl EMPTY_OUTPUT_DIRECTORY [LIMIT]")
const jobs = readFileSync(input,"utf8").trim().split("\n").map(line => JSON.parse(line))
const policy = "default-src 'none'; script-src 'none'; connect-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; object-src 'none'; form-action 'none'; frame-src 'none'"
const browser = await chromium.launch({headless:true})
const context = await browser.newContext({
  viewport:{width:520,height:500}, deviceScaleFactor:3,
  offline:true, serviceWorkers:"block", acceptDownloads:false
})
await context.route("**/*", route => route.abort())

function prepared(data, pattern) {
  const {width:w,height:h,data:p} = PNG.sync.read(data)
  let left=w,right=0,top=h,bottom=0,weight=0,light=0
  for (let y=0;y<h;y+=3) for (let x=0;x<w;x+=3) {
    const i=(w*y+x)*4
    if (p[i+3]<26) continue
    left=Math.min(left,x)
    right=Math.max(right,x)
    top=Math.min(top,y)
    bottom=Math.max(bottom,y)
    weight+=p[i+3]
    light+=(p[i]*.22+p[i+1]*.71+p[i+2]*.07)*p[i+3]
  }
  if (weight<100000 || right-left<28 || bottom-top<28) return
  if (!pattern && (left<3 || top<3 || right>w-5 || bottom>h-5)) return
  if (pattern && (right-left < w*.91 || bottom-top < h*.91)) return
  const dark = light/weight>156
  const size = Math.max(right-left,bottom-top)
  const x0=(right+left)/2, y0=(bottom+top)/2
  const width=pattern ? w : Math.max(670,Math.ceil(Math.max((right-left)*1.34,size*.91)))
  const height=pattern ? h : Math.max(500,Math.ceil(Math.max((bottom-top)*1.34,size*.83)))
  const png=new PNG({width,height})
  for (let y=0;y<height;y++) for (let x=0;x<width;x++) {
    const sx=pattern?x:Math.round(x+x0-width/2), sy=pattern?y:Math.round(y+y0-height/2)
    const i=(sy*w+sx)*4, j=(y*width+x)*4
    const a=sx>=0 && sy>=0 && sx<w && sy<h?p[i+3]/255:0
    for (let b=0;b<3;b++) {
      const tone=dark?[28,29,33][b]:[238,238,235][b]
      png.data[j+b]=Math.round((a?p[i+b]*a:0)+tone*(1-a))
    }
    png.data[j+3]=255
  }
  return PNG.sync.write(png,{colorType:2,deflateLevel:2})
}

async function still(page, row) {
  const html=`<!doctype html><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${policy}"><style>html,body{margin:0;height:100%;font-family:Arial,sans-serif} body{display:grid;place-items:center} #work{display:flex;align-items:center;justify-content:center;flex-wrap:wrap;max-width:100%;gap:12px;${row.pattern?"height:100%;width:100%":""}}</style><div id="work">${row.html}</div>`
  await page.setContent(html, {waitUntil:"domcontentloaded",timeout:4000})
  const label=await page.evaluate(pattern => {
    const work=document.getElementById("work")
    for(const anim of document.getAnimations()) {
      anim.pause()
      anim.currentTime=720
    }
    if (!pattern) {
      const box=work.getBoundingClientRect()
      const zoom=Math.min(4.5,350/Math.max(1,box.width),350/Math.max(1,box.height))
      work.style.transform="scale("+zoom+")"
    }
    return work.innerText.trim().slice(0,160)
  }, row.pattern)
  const data=prepared(await page.screenshot({omitBackground:true,timeout:5000}),row.pattern)
  if (!data) return false
  const base=join(output,row.id)
  const sha256=createHash("sha256").update(data).digest("hex")
  writeFileSync(base+".png",data,{flag:"wx"})
  writeFileSync(base+".json",JSON.stringify({sha256,label}),{flag:"wx"})
  return true
}

async function bounded(task, ms) {
  let timer
  try {
    return await Promise.race([task,new Promise((_,reject) => {
      timer=setTimeout(()=>reject(Error("Frame timed out")),ms)
    })])
  } finally {
    clearTimeout(timer)
  }
}

let page, seen=0, captured=0, errors=0
try {
  for (const row of jobs) {
    if (seen>=limit) break
    if (!/^[a-f0-9]{24}$/.test(row.id) || typeof row.html!=="string" || row.html.length>90000) throw Error("Bad manifest")
    if (existsSync(join(output,row.id+".png")) && existsSync(join(output,row.id+".json"))) continue
    if (seen%32===0 || !page) {
      if (page) await bounded(page.close(),3000).catch(()=>{})
      page=await bounded(context.newPage(),12000)
    }
    try {
      if (await bounded(still(page,row),13000)) captured++
    } catch (error) {
      if (error.code || ++errors>25) throw error
      console.error(row.id, String(error.message).slice(0,80))
      await bounded(page.close(),3000).catch(()=>{})
      page=null
    }
    if (++seen%50===0) console.log(JSON.stringify({seen,captured,errors}))
  }
  console.log(JSON.stringify({seen,captured,errors}))
} finally {
  await browser.close()
}
