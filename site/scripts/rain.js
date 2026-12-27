function paint() {
  const canvas = $("canvas"),
    box = canvas.getBoundingClientRect()
  const W = (canvas.width = Math.ceil(box.width * Math.min(2, devicePixelRatio + 0.65))),
    H = (canvas.height = Math.ceil(box.height * Math.min(2, devicePixelRatio + 0.65)))
  if (!W || !H) return
  const c = canvas.getContext("2d", { willReadFrequently: true }),
    scale = Math.min(W / 942, H / 830),
    w = W / scale,
    h = H / scale
  let seed = 349
  const r = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296,
    pick = (a) => a[Math.floor(r() * a.length)]
  const grad = (t, b, stops) => {
    const g = c.createLinearGradient(0, t, 0, b)
    for (let [p, v] of stops) g.addColorStop(p, v)
    return g
  }
  const rect = (color, x, y, a, b) => {
    c.fillStyle = color
    c.fillRect(x, y, a, b)
  }
  const fill = (color, d) => {
    c.fillStyle = color
    c.fill(new Path2D(d))
  }
  const line = (color, n, d) => {
    c.strokeStyle = color
    c.lineWidth = n
    c.stroke(new Path2D(d))
  }
  const scratch = (color, n, x, y, u, v) => {
    c.strokeStyle = color
    c.lineWidth = n
    c.beginPath()
    c.moveTo(x, y)
    c.lineTo(u, v)
    c.stroke()
  }
  const dot = (color, x, y, a, b = a, angle = 0) => {
    c.fillStyle = color
    c.beginPath()
    c.ellipse(x, y, a, b, angle, 0, Math.PI * 2)
    c.fill()
  }
  c.scale(scale, scale)
  const sea = h * 0.652,
    base = h * 0.791,
    mid = w * 0.484
  rect(
    grad(0, sea, [
      [0, "#153e51"],
      [0.25, "#36677a"],
      [0.54, "#74a2aa"],
      [0.78, "#b3c7bb"],
      [0.92, "#ecd2aa"],
      [1, "#ffd39d"],
    ]),
    0,
    0,
    w,
    h,
  )
  const mist = c.createRadialGradient(w * 0.74, sea, 0, w * 0.74, sea, w * 0.72)
  mist.addColorStop(0, "#ffedbf99")
  mist.addColorStop(1, "#ffc99800")
  rect(mist, 0, 0, w, sea)
  const a = new Float32Array(256 * 256)
  for (let j = 0; j < a.length; j++) a[j] = r() - 0.5
  function noise(x, y) {
    const i = Math.floor(x),
      j = Math.floor(y),
      k = (i & 255) + (j & 255) * 256
    let s = x - i,
      t = y - j
    s = s * s * (3 - 2 * s)
    t = t * t * (3 - 2 * t)
    return (
      (1 - t) * (a[k] * (1 - s) + a[(k + 1) & 65535] * s) +
      t * (a[(k + 256) & 65535] * (1 - s) + a[(k + 257) & 65535] * s)
    )
  }
  let sky = c.getImageData(0, 0, W, Math.ceil(sea * scale)),
    pixels = sky.data
  for (let y = 0, j = 0; y < sky.height; y++)
    for (let x = 0; x < W; x++, j += 4) {
      let s = x / scale,
        t = y / scale + s * 0.077,
        cloud =
          noise(s / 340, t / 115) * 0.56 +
          noise(s / 150, t / 50) * 0.26 +
          noise(s / 75, t / 21) * 0.13 +
          noise(s / 36, t / 11) * 0.08 +
          noise(s / 15, t / 5) * 0.045
      const q = cloud * 42 + Math.min(0, cloud + 0.015) * 94 + noise((s + t * 0.34) / 79, t / 800) * 14
      pixels[j] += q
      pixels[j + 1] += q
      pixels[j + 2] += q * 0.9
    }
  c.putImageData(sky, 0, 0)
  for (let i = 0; i < 350; i++) {
    let x = r() * w,
      y = sea - r() ** 2 * sea * 0.19,
      l = r() ** 3 * 160
    scratch(pick(["#fff9da50", "#b0766c21", "#fcdfbd49"]), 0.3 + r() * 1.1, x, y, x + l, y - 0.018 * l)
  }
  rect(
    grad(sea, h, [
      [0, "#87a8a3"],
      [0.16, "#6f9492"],
      [0.65, "#225767"],
      [1, "#17404a"],
    ]),
    0,
    sea,
    w,
    h - sea,
  )
  for (let i = 0; i < (2200 * w) / 950; i++) {
    const t = r() ** 1.55,
      x = r() * w,
      y = sea + t * h * 0.35,
      b = 0.3 + t * 2
    dot(
      pick(["#25496542", "#e1eda556", "#193f4d42", "#ccdae147", "#fff6d199"]),
      x,
      y,
      r() ** 2 * (14 + 25 * t),
      r() * b,
      -0.008,
    )
  }
  for (let i = 0; i < 440; i++) {
    let t = r(),
      x = w * (0.742 + (r() - r()) * (0.23 + t * 0.32)),
      y = sea + t * h * 0.27
    dot("#ffe8ba9b", x, y, r() ** 2 * 27, 0.1 + r() * 0.9)
  }
  const rise = Math.min(0.33, (0.28 * h) / w)
  function hill(x) {
    const u = x - mid
    const y = u * rise + 14 * Math.sin(u / 124) + 5 * Math.sin(u / 46)
    const lip = Math.max(0, Math.min(1, (u - 80) / 105))
    return (
      base +
      (u <= 0 ? y : Math.min(y, 1.5) + Math.max(0, y - 1.5) * lip * lip * (3 - 2 * lip)) +
      noise(x * 0.054, 0) * 5
    )
  }
  let bank = "M-4 " + h
  for (let x = -4; x < w + 6; x += 3) bank += " L" + x + " " + hill(x)
  bank += " L" + (w + 4) + " " + h + "Z"
  fill(
    grad(base - h * 0.15, h, [
      [0, "#566546"],
      [0.37, "#5f693e"],
      [0.62, "#364d38"],
      [1, "#122f33"],
    ]),
    bank,
  )
  function blade(x, y, l, color, bend, thick) {
    const dx = -l * bend
    c.beginPath()
    c.moveTo(x, y)
    c.quadraticCurveTo(x + dx * 0.25, y - l * 0.68, x + dx, y - l)
    c.quadraticCurveTo(x + dx * 0.28 + thick, y - l * 0.72, x + thick, y)
    c.fillStyle = color
    c.fill()
  }
  for (let i = 0; i < w * 4; i++) {
    let x = r() * w,
      y = hill(x) + 5,
      l = 4 + r() ** 3 * 27
    blade(x, y, l, pick(["#566549", "#677147", "#a9a85d", "#405846", "#394e40"]), r() * 1.7, 0.8 + r() * 3)
  }
  function field(start, end, count, front) {
    for (let i = 0; i < count; i++) {
      let t = start + ((end - start) * i) / count,
        x = r() * (w + 180) - 12,
        y = hill(x) + t * (h - hill(x) + 25),
        l = 5 + r() ** 2 * (28 + 70 * t)
      if (y > h + l) continue
      const light = Math.sin(x / 56 + t * 7) + Math.sin(x / 25 + t * 19) + Math.sin(21 * t + x / 90)
      const tone = front
        ? pick(["#102c30", "#132e2d", "#0d2930", "#1f3a32", "#294034", "#335041"])
        : light > 1
          ? pick(["#9b9a51", "#829055", "#818444", "#536337", "#bfac5c", "#606635"])
          : pick(["#425738", "#314538", "#677544", "#404f31", "#263e36", "#5b6937"])
      let bend = 0.45 + r() * 1.54
      blade(x, y, l, tone, bend, 1 + r() * 5)
      if (r() < 0.085) {
        const stem = pick(["#d4b66a", "#abb071", "#caa358", "#829055", "#e5c782"])
        const len = l * (1 + r() * 0.85),
          u = x - bend * len,
          v = y - len
        line(
          stem,
          0.68 + r() * 0.73,
          "M" + x + " " + y + " Q" + (x - bend * len * 0.23) + " " + (y - len * 0.66) + " " + u + " " + v,
        )
        dot(stem, u, v, 3 + r() * 8, 1 + r() * 1.5, Math.atan2(0.4, bend))
      }
    }
  }
  field(0, 0.9, Math.floor(w * 6), false)
  c.save()
  c.translate(mid, base + 3)
  c.scale(1.08, 1.08)
  const ink = "#192c2d",
    black = "#262729",
    rust = "#a23f23",
    fire = "#e45e25",
    sun = "#ff9f45",
    buff = "#ffdc9a",
    cream = "#fff1cb"
  fill("#1a302d98", "M-263 -19 Q-151 -52 -86 -40 L7 -27 Q88 5 84 18 Q17 34 -85 6Z")
  const tail =
    "M-48 -81 C-102 -83 -113 -52 -163 -51 C-212 -51 -238 -77 -295 -49 L-279 -48 L-291 -41 Q-272 -46 -256 -34 L-264 -34 Q-239 -27 -229 -18 L-238 -18 Q-205 -3 -171 -5 L-180 -1 Q-120 3 -90 -12 Q-28 -34 -48 -81Z"
  fill(
    grad(-80, 0, [
      [0, "#9d3b22"],
      [0.39, "#d05121"],
      [1, "#632e24"],
    ]),
    tail,
  )
  fill(
    "#f5ce93",
    "M-201 -57 Q-249 -72 -295 -49 L-279 -48 L-291 -41 Q-272 -46 -256 -34 L-264 -34 Q-239 -27 -229 -18 L-238 -18 Q-218 -10 -210 -10 L-188 -15 L-198 -16 L-174 -25 L-192 -24 L-180 -31 L-201 -31 L-187 -42 L-200 -40 L-191 -47 L-211 -47Z",
  )
  fill(
    cream,
    "M-211 -58 Q-246 -70 -293 -49 L-275 -51 L-287 -43 Q-270 -51 -243 -48 L-248 -51 L-218 -46 L-228 -52 L-203 -50Z",
  )
  function hatch(d, n, x, y, b, v, colors, angle, len) {
    c.save()
    c.clip(new Path2D(d))
    for (let i = 0; i < n; i++) {
      const u = x + r() * b,
        m = y + r() * v,
        a = angle + r() * 0.55,
        l = r() * len
      scratch(pick(colors), r() * 1.4 + 0.2, u, m, u + Math.cos(a) * l, m + Math.sin(a) * l)
    }
    c.restore()
  }
  hatch(tail, 750, -300, -85, 262, 98, ["#61281f55", "#fb9a4a7d", "#fff8d435"], 3.08, 21)
  fill(black, "M29 -101 L67 -79 L69 -14 Q89 -9 82 -2 L55 -3 L36 -62Z")
  const body =
    "M6 -208 C-2 -169 -16 -160 -45 -128 Q-85 -93 -94 -63 L-89 -67 L-98 -46 L-93 -47 Q-98 -21 -79 -12 Q-62 -2 -7 -5 L28 2 L49 -33 Q55 -63 70 -88 L66 -88 Q88 -127 69 -175 L52 -196Z"
  fill(
    grad(-189, -10, [
      [0, "#c7471c"],
      [0.43, fire],
      [0.75, "#c7441a"],
      [1, "#8f3620"],
    ]),
    body,
  )
  fill(
    "#92351e",
    "M5 -190 Q-7 -151 -51 -121 L-38 -126 Q-83 -93 -95 -55 Q-71 -88 -48 -90 L-55 -85 Q-22 -96 -15 -120 L-16 -104 Q8 -136 5 -190Z",
  )
  fill("#f38130", "M10 -179 Q14 -137 -25 -84 L-10 -92 Q-5 -72 -46 -29 Q18 -57 32 -109Z")
  hatch(body, 1180, -95, -200, 180, 213, ["#fb994358", "#75272046", "#ffdf7c53"], 2.03, 23)
  fill("#bd401c", "M-89 -40 Q-75 -97 -25 -84 Q6 -70 -21 -25 L17 -10 L12 -4 L-52 -5 Q-90 -7 -89 -40Z")
  line("#903519", 2, "M-49 -83 Q7 -97 -20 -27 L14 -11")
  fill("#672d25", "M-88 -42 Q-71 -11 -25 -21 L9 -11 L14 -4 L-53 -5 Q-88 -6 -88 -42Z")
  fill(black, "M-22 -18 Q14 -17 20 -8 L21 -1 L-19 -5Z")
  fill("#ef7428", "M7 -135 Q-3 -101 13 -68 L15 -75 L22 -31 L31 0 L62 3 Q64 -9 48 -12 L46 -84 L57 -125Z")
  fill(black, "M17 -66 L25 -60 L27 -76 L36 -62 L46 -80 L49 -12 Q69 -8 62 4 L32 2Z")
  fill("#462b26", "M32 -60 L41 -47 L43 -10 L54 -6 L38 -7Z")
  const bib =
    "M5 -200 Q33 -181 38 -148 L32 -153 Q33 -121 46 -110 L41 -112 L50 -85 L54 -89 L56 -76 Q67 -86 71 -112 L73 -104 Q90 -144 60 -190Z"
  fill(
    grad(-184, -82, [
      [0, cream],
      [0.48, buff],
      [1, "#d79962"],
    ]),
    bib,
  )
  hatch(bib, 260, 22, -186, 56, 113, ["#fff9d59e", "#e7a659a1"], 1.04, 16)
  fill(ink, "M39 -217 L54 -272 Q71 -264 71 -220Z")
  fill("#cc531d", "M54 -272 Q74 -267 81 -217 L63 -223Z")
  const head =
    "M8 -216 Q25 -247 56 -237 Q71 -235 82 -220 L126 -226 Q116 -205 90 -194 Q80 -187 69 -184 L71 -179 L50 -173 L53 -169 Q11 -164 -22 -186 L-11 -185 L-28 -199 L-14 -196 L-23 -212Z"
  fill(fire, head)
  fill("#ff9341", "M41 -235 Q66 -244 83 -220 L122 -225 L99 -211 L78 -212 Q68 -224 54 -221Z")
  fill(
    cream,
    "M-23 -188 Q6 -185 29 -198 Q60 -211 79 -205 L121 -220 Q104 -199 70 -186 L76 -181 L51 -177 L58 -172 Q41 -164 39 -155 L30 -163 L30 -154 Q15 -180 -23 -188Z",
  )
  fill("#d0551e", "M-16 -203 L16 -233 L50 -219 Q21 -194 -7 -190 L3 -197 L-18 -193 L-5 -201Z")
  hatch(head, 520, -21, -245, 140, 76, ["#a342202c", "#ffce834b", "#fff6b850"], 2.55, 14)
  fill("#892f1a", "M-2 -211 Q-14 -244 -8 -289 Q21 -268 41 -233 L32 -221Z")
  fill("#ed6b22", "M-8 -289 Q21 -271 42 -230 L32 -229 L21 -236Z")
  fill(ink, "M-8 -288 Q-7 -250 19 -225 L7 -228 L11 -217 Q-10 -231 -8 -288Z")
  fill("#512b25", "M-6 -277 L33 -228 L22 -230 L19 -221 Q0 -241 -6 -277Z")
  fill("#e19757", "M1 -258 L25 -233 L18 -235 L23 -227 L11 -232 L16 -225 Q6 -232 1 -258Z")
  line(sun, 1.8, "M-8 -288 Q20 -269 41 -233 M55 -237 Q72 -235 82 -220 L118 -225")
  fill(ink, "M111 -224 Q122 -230 128 -226 L125 -220 L118 -215 Q112 -217 111 -224Z")
  line("#ffdfa5", 1.6, "M115 -224 L123 -226")
  fill(ink, "M54 -215 Q66 -212 76 -222 Q71 -210 54 -215Z")
  line("#ffbf60", 2.5, "M56 -221 Q63 -225 69 -224")
  line("#543428", 1.7, "M84 -202 Q96 -202 119 -216")
  for (let i = 0; i < 16; i++) dot("#703723", 86 + r() * 19, -209 + r() * 5, 0.65)
  for (let i = 0; i < 6; i++)
    line(
      "#462a24bd",
      0.7,
      "M" + (86 + r() * 13) + " " + (-208 + r() * 5) + " q19 0 " + (32 + r() * 21) + " " + (r() * 24 - 7),
    )
  for (let i = 0; i < 26; i++) {
    const x = 3 + r() * 49,
      y = -179 + r() * 6
    scratch(cream, 0.5 + r(), x, y, x - 4 - r() * 17, y - 5)
  }
  c.restore()
  for (let i = 0; i < 350; i++) {
    const x = mid + (r() - 0.73) * 590,
      y = Math.max(hill(x) + 7, base + 12 + Math.min(0, (x - mid + 70) * 0.12)) + 35 * r()
    blade(x, y, 12 + r() * 27, pick(["#a39c54", "#384834", "#263e35", "#525e32"]), r() * 1.2, 1 + r() * 3)
  }
  field(0.42, 1.12, Math.floor(w * 4), true)
  for (let i = 0; i < w * 0.065; i++) {
    const x = r() * w,
      y = h + 60 * r(),
      l = 35 + r() * h * 0.14
    blade(x, y, l, pick(["#192e2b", "#0f292d", "#233833", "#42503a"]), 1.1 + r(), 5 + r() * 15)
  }
  for (let i = 0; i < (w * h) / 1040; i++) {
    const x = r() * (w + 150),
      y = r() * (h + 280) - 280,
      len = 12 + r() ** 2 * 239,
      n = 0.44 + r() ** 3 * 1.24
    scratch(
      pick(["#f1f9ea62", "#f8ffef50", "#e7fbff7a", "#eaf7ed41", "#153a4628"]),
      n,
      x,
      y,
      x - len * (0.357 + r() * 0.023),
      y + len,
    )
  }
  let sheet = c.getImageData(0, 0, W, H),
    p = sheet.data
  for (let j = 0; j < p.length; j += 4) {
    const tooth = (r() + r() - 1) * 27
    p[j] += tooth
    p[j + 1] += tooth
    p[j + 2] += tooth
  }
  c.putImageData(sheet, 0, 0)
}

const paths = {
  edit: "M16 4l4 4M4 20l5-1 12-12-4-4L5 15Z",
  back: "M20 12H4m7-7-7 7 7 7",
  next: "M4 12h16m-7-7 7 7-7 7",
  add: "M12 4v16M4 12h16",
  check: "M4 12l5 5L20 6",
  arrow: "M9 5l7 7-7 7",
  pin: "M19.5 10c0 5.1-7.5 12-7.5 12S4.5 15.1 4.5 10a7.5 7.5 0 1 1 15 0M15 10a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
  rain: "M13 2C10 7 5.7 11.2 5.7 15.1a6.3 6.3 0 0 0 12.6 0C18.3 11 15.5 6.9 13 2ZM9 15q0 2 2 3",
  sound: "M3 10v4m4-8v12m5-15v18m5-14v10m4-7v4",
  wind: "M3 9h10a3 3 0 1 0-3-3M2 13h17a2.8 2.8 0 1 0-2.4-4.2M5 17h8a2.5 2.5 0 1 1-2.4 3",
}
const icon = (k) =>
  `<svg aria-hidden="true" class="${k}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[k]}"/></svg>`
function sketch(k, small = false) {
  const hatches = (x, y, num, l, dx = 3) =>
    Array.from(
      { length: num },
      (_, i) =>
        "M" +
        (x + dx * i) +
        " " +
        (y + Math.sin(i * 0.5) * 2) +
        "l-" +
        l * (1 + 0.27 * Math.sin(i * 3)) +
        " " +
        l * 1.6 * (1 + 0.27 * Math.sin(i * 3)),
    ).join(" ")
  const mist = '<path d="M11 55 Q40 53 88 54 L117 55 M6 58H72 M90 58h27 M42 61h44" stroke-width="1.1"/>'
  const cloud = `<path d="M21 54 C9 49 16 34 26 36 Q27 26 40 28 C42 5 77 1 82 26 C94 20 104 31 101 39 C115 36 119 50 108 54 Q64 55 21 54Z" fill="var(--paper)"/>
 <path d="M27 36Q32 37 33 42 M36 28Q43 27 47 32 M82 26L78 29 M102 39Q97 39 95 42 M46 24Q50 12 65 14 M70 16Q76 18 77 23 M52 43Q58 32 70 37 M30 49 Q35 42 42 46 M82 42Q86 37 90 41" stroke-width="1.35"/>
 <path d="${hatches(26, 46, 10, 4)} ${hatches(56, 42, 9, 6)} ${hatches(80, 46, 10, 4)}" stroke-width="1" opacity=".8"/>${mist}
 <path d="M31 65l-5 10 M44 65l-10 19 M68 65l-8 16 M93 64l-9 17 M104 64l-4 8 M78 65l-3 6 M53 66l-3 6"/>
 <path d="M56 64l-3 6 M81 64l-6 13 M37 65l-3 6 M23 64l-3 6" stroke="var(--rust)" stroke-width="2.8"/>`
  const pics = {
    rain: cloud,
    sound:
      '<path d="M51 42C33 42 13 47 13 55C13 65 39 70 65 70S116 64 116 55Q116 44 80 42 M48 48Q26 50 27 56C29 64 100 65 101 55Q101 50 82 48 M46 54Q64 59 81 54 M26 71Q51 80 88 74 M5 50L11 46 M106 68L117 63 M49 38 L42 31 M78 33L84 25"/><path stroke="var(--rust)" fill="var(--rust)" d="M68 10C64 24 49 39 62 43C76 46 72 24 68 10Z"/><path stroke="var(--paper)" d="M61 37L63 39"/>',
    wind: '<path d="M8 38C36 38 101 44 92 19C88 7 72 13 75 23Q78 30 84 24 M20 48Q88 47 101 44C126 39 114 22 105 29Q100 32 102 36 M10 55C31 53 90 51 86 68C82 85 57 76 68 65 M26 60L51 60 M46 31L61 31 M70 32Q90 34 88 21M95 50L114 49" /><path stroke="var(--rust)" fill="var(--rust)" d="M31 27Q19 27 14 13Q32 13 38 28Z"/><path stroke="var(--rust)" d="M29 23Q37 26 41 31"/>',
    spot: `<path d="M4 71 Q31 52 59 56 T123 62 M6 78 Q38 64 64 64 M79 74Q103 65 121 68 M14 60Q26 51 40 51 M15 48L22 45M90 55l31-4M94 49l11-1"/>
 <path stroke-width="1" d="${hatches(29, 64, 12, 4)} ${hatches(65, 66, 11, 4)}"/>
 <path d="M64 63 C51 48 39 34 45 21 C52 5 76 4 84 21 C90 35 75 50 64 63Z" fill="var(--rust)" stroke="var(--rust)"/><circle cx="64" cy="29" r="8" fill="var(--paper)" stroke="var(--paper)"/><path d="M48 31Q47 19 58 15" stroke="var(--paper)" stroke-width="1.3"/>`,
  }
  return `<svg class="${small ? "etch" : "vignette"}" aria-hidden="true" viewBox="0 0 128 92" fill="none" stroke="currentColor" stroke-width="${small ? 2.8 : 2.1}" stroke-linecap="round" stroke-linejoin="round">${pics[k]}</svg>`
}
const fields = {
  rain: ["Rainfall", "Drizzle", "Steady", "Heavy"],
  sound: ["Sound", "Patter", "Hiss", "Roar"],
  wind: ["Wind", "Still", "Breezy", "Gusty"],
}
const all = Object.keys(fields)
const root = document.getElementById("rain")
const $ = (s) => root.querySelector(s)
const escape = (v) =>
  String(v).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;")
const data = { spot: "", track: ["rain", "sound"], entries: [] }
let view = "sample",
  spot = "",
  track = [...data.track],
  draft = {},
  editing = null,
  first = true,
  setup = false
const action = (id, title, glyph = "next", disabled = false) =>
  `<button id="${id}" class="action" ${disabled ? "disabled" : ""}>${title}${icon(glyph)}</button>`
const stamp = (name) => `<span class="stamp">${icon("pin")}${escape(name)}</span>`
const datetime = (time) =>
  `<time datetime="${new Date(time).toISOString()}">${new Date(time).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" })} · ${new Date(time).toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" })}</time>`
function progress(n) {
  return `<span class="meter" aria-label="Step ${n} of 5"><svg aria-hidden="true" viewBox="0 0 78 22">${Array.from({ length: 5 }, (_, i) => `<path d="M${9 + 15 * i} 4l-6 14" stroke="${i < n ? "var(--rust)" : "#bdc4b9"}" stroke-width="3.2" stroke-linecap="round"/>`).join("")}</svg>0${n} / 05</span>`
}
function sample() {
  return `${sketch("rain")}<h2>A diary for rainy days</h2>
 <div class="excerpt"><div class="meta">${stamp("Cliff path")}<time>14 Oct · 06:42</time></div>
 <p>Soft rain blowing in off the sea. A fox in the long grass tipped its nose up to meet it.</p></div>${action("begin", "Start my diary")}`
}
function place() {
  return `${sketch("spot")}<h2>Name your watching spot</h2>
 <form id="place"><label class="field"><span>Spot name</span><input autocomplete="off" id="spot" maxlength="48" placeholder="Kitchen window" value="${escape(spot)}"></label>
 ${action("choose", "Continue", "next", !spot.trim())}</form>`
}
function tracking() {
  return `<span class="label">At ${escape(spot)}</span><h2>What will you track?</h2>
 <div class="choices">${all.map((k) => `<button class="choice" id="track-${k}" aria-pressed="${track.includes(k)}">${sketch(k, true)}${fields[k][0]}<span class="box">${icon("check")}</span></button>`).join("")}</div>
 ${action("observe", setup ? "Save changes" : track.length ? "Continue" : "Continue with notes only", setup ? "check" : "next")}`
}
const valid = () => Boolean(draft.note?.trim() || all.some((k) => draft[k]))
function write() {
  const selected = all.filter((k) => track.includes(k) || data.entries.find((e) => e.id === editing)?.[k])
  return `<div class="meta">${stamp(spot)}</div><h2>${editing ? "Edit observation" : first ? "First observation" : "New observation"}</h2>
 ${selected
   .map(
     (k) =>
       `<fieldset><legend class="caption">${fields[k][0]}</legend><div class="opts">${fields[k]
         .slice(1)
         .map((v, i) => `<button id="${k}-${i}" data-field="${k}" aria-pressed="${draft[k] === v}">${v}</button>`)
         .join("")}</div></fieldset>`,
   )
   .join("")}
 <label class="field"><span>Field note</span><textarea autocomplete="off" id="note" rows="2" maxlength="2000" placeholder="What do you notice?">${escape(draft.note || "")}</textarea></label>
 <div class="actions">${action("save", editing ? "Save changes" : "Save entry", "check", !valid())}${first ? `<button id="skip" class="skip">${editing ? "Keep original" : "Skip for now"}</button>` : ""}</div>`
}
function diary() {
  return `<span class="label">Rain diary · ${data.entries.length} ${data.entries.length === 1 ? "entry" : "entries"}</span><h2>${escape(data.spot)}</h2>
 ${action("add", "New observation", "add")}
 ${
   data.entries.length
     ? `<div class="list">${data.entries
         .map(
           (
             e,
           ) => `<button class="entry" id="entry-${e.id}" aria-label="Edit observation from ${new Date(e.id).toLocaleString()}">
 <span class="entryline">${datetime(e.id)}${icon("arrow")}</span>
 ${
   all.some((k) => e[k])
     ? `<span class="conditions">${all
         .filter((k) => e[k])
         .map((k) => `<span>${icon(k)}${escape(e[k])}</span>`)
         .join("")}</span>`
     : ""
 }
 ${e.note ? `<p>${escape(e.note)}</p>` : ""}</button>`,
         )
         .join("")}</div>`
     : `<div class="empty">${sketch("sound")}<p>No rain recorded yet.</p></div>`
 }`
}
const shortScreen = matchMedia("(max-width: 800px) and (max-height: 700px)")
function placeSkip() {
  const skip = $("#skip")
  if (!skip) return
  const focused = document.activeElement === skip
  $(shortScreen.matches ? ".write .meta" : ".write .actions").append(skip)
  if (focused) skip.focus({ preventScroll: true })
}
shortScreen.addEventListener("change", placeSkip)
function render(next) {
  if (next) view = next
  root.dataset.view = view
  const n = ["sample", "place", "tracking", "write", "diary"].indexOf(view) + 1
  const back =
    view === "diary" && !first
      ? '<button id="setup" class="back">' + icon("edit") + "Edit diary</button>"
      : view === "sample"
        ? '<span class="caption">Sample entry</span>'
        : `<button class="back" id="back">${icon("back")}${(view === "write" && !first) || (setup && view === "place") ? "Diary" : "Back"}</button>`
  $("nav").innerHTML = back + (first ? progress(n) : setup ? '<span class="caption">Diary settings</span>' : "")
  const section = document.createElement("section")
  section.className = view
  section.innerHTML = { sample, place, tracking, write, diary }[view]()
  $("section").replaceWith(section)
  placeSkip()
  for (const control of root.querySelectorAll("button,input,textarea")) control.dataset.key = control.id
  if (next) {
    const start = $(".meta .skip") ? section : $("h2")
    start.tabIndex = -1
    start.focus({ preventScroll: true })
    root.scrollIntoView({ block: "start" })
  }
}
function finish(save) {
  data.spot = spot
  data.track = [...track]
  if (save) {
    const entry = { ...draft, id: editing || Date.now(), note: (draft.note || "").trim() }
    if (editing) data.entries = data.entries.map((e) => (e.id === editing ? entry : e))
    else data.entries.unshift(entry)
  }
  draft = {}
  editing = null
  render("diary")
}
function beginEdit(entry, setup) {
  first = setup
  editing = entry?.id || null
  draft = { ...entry }
  render("write")
}
root.addEventListener("submit", (e) => {
  e.preventDefault()
  if (!spot.trim()) return
  spot = spot.trim()
  render("tracking")
})
root.addEventListener("input", (e) => {
  if (e.target.id === "spot") {
    spot = e.target.value
    $("#choose").disabled = !spot.trim()
  }
  if (e.target.id === "note") {
    draft.note = e.target.value
    $("#save").disabled = !valid()
  }
})
root.addEventListener("click", (e) => {
  const b = e.target.closest("button")
  if (!b) return
  const id = b.id
  if (id === "setup") {
    setup = true
    render("place")
    return
  }
  if (id === "begin") {
    render("place")
    return
  }
  if (id === "back") {
    if (setup && view === "place") {
      setup = false
      spot = data.spot
      track = [...data.track]
      render("diary")
      return
    }
    if (view === "diary") {
      beginEdit(data.entries.at(-1), true)
      return
    }
    if (view === "write" && !first) {
      editing = null
      draft = {}
      render("diary")
      return
    }
    render({ place: "sample", tracking: "place", write: "tracking" }[view])
    return
  }
  if (id.startsWith("track-")) {
    const k = id.slice(6)
    track = track.includes(k) ? track.filter((t) => t !== k) : [...track, k]
    b.setAttribute("aria-pressed", track.includes(k))
    if (!setup) $("#observe").firstChild.nodeValue = track.length ? "Continue" : "Continue with notes only"
  }
  if (id === "observe") {
    if (setup) {
      setup = false
      finish(false)
      return
    }
    first = true
    const prior = data.entries.find((e) => e.id === editing)
    for (let k of all) if (!track.includes(k) && !prior?.[k]) delete draft[k]
    render("write")
  }
  if (b.dataset.field) {
    const k = b.dataset.field,
      v = b.textContent
    if (draft[k] === v) delete draft[k]
    else draft[k] = v
    for (let item of b.parentElement.children) item.setAttribute("aria-pressed", draft[k] === item.textContent)
    $("#save").disabled = !valid()
  }
  if (id === "save" && valid()) finish(true)
  if (id === "skip") finish(false)
  if (id === "add") beginEdit(null, false)
  if (id.startsWith("entry-"))
    beginEdit(
      data.entries.find((e) => String(e.id) === id.slice(6)),
      false,
    )
})
window.rainkeep = () => ({
  view,
  spot,
  tracking: [...track],
  draft: { ...draft },
  entries: structuredClone(data.entries),
  controls: [...root.querySelectorAll("button,input,textarea")].map((e) => ({
    key: e.id,
    disabled: e.disabled,
    pressed: e.getAttribute("aria-pressed"),
  })),
})
root.hidden = false
render()
new ResizeObserver(paint).observe($("canvas"))
