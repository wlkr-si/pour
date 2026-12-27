function linear(byte) {
  const x = byte / 255
  return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4)
}

function rgb(hex) {
  return [1, 3, 5].map(offset => linear(parseInt(hex.slice(offset, offset + 2), 16)))
}

function luminance([r, g, b]) {
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

function contrast(a, b) {
  const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
  const level = ratio >= 7 ? "AAA" : ratio >= 4.5 ? "AA" : ratio >= 3 ? "AA Large" : "Low"
  return ratio.toFixed(2) + ":1 · " + level
}

function distance(x, y) {
  const l = x.l - y.l
  const a = x.a - y.a
  const b = x.b - y.b
  return Math.sqrt(l * l + a * a + b * b)
}

function srgbByte(channel) {
  const x = Math.min(1, Math.max(0, channel))
  const value = x <= 0.0031308 ? 12.92 * x : 1.055 * Math.pow(x, 1 / 2.4) - 0.055
  return Math.floor(value * 255 + 0.5)
}

function simulate([r, g, b], matrix) {
  const bytes = [0, 3, 6].map(i => srgbByte(matrix[i] * r + matrix[i + 1] * g + matrix[i + 2] * b))
  const digits = "0123456789abcdef"
  const hex = "#" + bytes.map(byte => digits[Math.floor(byte / 16)] + digits[byte % 16]).join("")
  const [red, green, blue] = bytes.map(linear)
  const l = Math.cbrt(0.4122214708 * red + 0.5363325363 * green + 0.0514459929 * blue)
  const m = Math.cbrt(0.2119034982 * red + 0.6806995451 * green + 0.1073969566 * blue)
  const s = Math.cbrt(0.0883024619 * red + 0.2817188376 * green + 0.6299787005 * blue)
  return {
    hex,
    l: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    a: 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    b: 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
  }
}

function visible(swatch) {
  return swatch.weight > 0 && /^#[0-9a-f]{6}$/i.test(swatch.hex)
}

function byLightness(x, y) {
  return x.l - y.l || (x.hex < y.hex ? -1 : x.hex > y.hex ? 1 : 0)
}

function nearDuplicates(items, palette) {
  const unique = new Map()
  for (const swatch of palette) unique.set(swatch.hex.toLowerCase(), swatch)
  for (const item of items) {
    for (const swatch of item.palette) {
      if (!visible(swatch)) continue
      const hex = swatch.hex.toLowerCase()
      if (!unique.has(hex)) unique.set(hex, swatch)
    }
  }
  const colors = []
  unique.forEach(swatch => colors.push(swatch))
  colors.sort(byLightness)
  const rows = []
  for (let i = 0; i < colors.length; i++) {
    const a = colors[i]
    for (let j = i + 1; j < colors.length; j++) {
      const b = colors[j]
      if (b.l - a.l >= 0.04) break
      const delta = distance(a, b)
      if (delta >= 0.04) continue
      if (rows.length === 100) return [...rows, "", "Showing the first 100 pairs."]
      rows.push("| `" + a.hex + "` | `" + b.hex + "` | " + delta.toFixed(4) + " |")
    }
  }
  return rows
}

function collisions(swatches, matrix) {
  const simulated = swatches.map(swatch => simulate(rgb(swatch.hex), matrix))
  const rows = []
  for (let i = 0; i < swatches.length; i++) {
    for (let j = i + 1; j < swatches.length; j++) {
      const normal = distance(swatches[i], swatches[j])
      if (normal < 0.08) continue
      const delta = distance(simulated[i], simulated[j])
      if (delta >= 0.05) continue
      rows.push("| `" + swatches[i].hex + "` | `" + swatches[j].hex + "` | `" + simulated[i].hex +
        "` | `" + simulated[j].hex + "` | " + normal.toFixed(4) + " | " + delta.toFixed(4) + " |")
    }
  }
  return rows
}

function recipe(board, tokens) {
  const title = (board.title || board.slug).replace(/[\r\n\t]+/g, " ").trim()
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/([\\`*_\[\]~#!])/g, "\\$1")
  const palette = tokens.palette.filter(visible)
  const paper = luminance(rgb("#F5F4F1"))
  const obsidian = luminance(rgb("#181817"))
  const lines = ["# " + title + " — Accessibility report", "", "## WCAG 2.1 text contrast", ""]
  if (palette.length) {
    lines.push("| Swatch | On Paper `#F5F4F1` | On Obsidian `#181817` |", "| --- | ---: | ---: |")
    for (const swatch of palette) {
      const y = luminance(rgb(swatch.hex))
      lines.push("| `" + swatch.hex + "` | " + contrast(y, paper) + " | " + contrast(y, obsidian) + " |")
    }
  } else lines.push("No palette swatches yet.")

  const pairs = nearDuplicates(board.items, palette)
  lines.push("", "## Near-duplicate swatches", "", "Distinct saved colors with an OkLab distance below 0.04.", "")
  if (pairs.length) lines.push("| Swatch A | Swatch B | OkLab distance |", "| --- | --- | ---: |", ...pairs)
  else lines.push("No near-duplicate pairs.")

  const modes = [
    ["Protanopia", [0.152286, 1.052583, -0.204868, 0.114503, 0.786281, 0.099216, -0.003882, -0.048116, 1.051998]],
    ["Deuteranopia", [0.367322, 0.860646, -0.227968, 0.280085, 0.672501, 0.047413, -0.011820, 0.042940, 0.968881]],
    ["Tritanopia", [1.255528, -0.076749, -0.178779, -0.078411, 0.930809, 0.147602, 0.004733, 0.691367, 0.303900]]
  ]
  lines.push("", "## Color vision deficiency collisions", "",
    "Full-severity Machado simulation of the ranked board palette. A collision has an OkLab distance of at least 0.08 before simulation and below 0.05 after simulation.")
  const sorted = palette.slice().sort(byLightness)
  for (const [mode, matrix] of modes) {
    const rows = collisions(sorted, matrix)
    lines.push("", "### " + mode, "")
    if (rows.length) lines.push("| Swatch A | Swatch B | Simulated A | Simulated B | Normal distance | Simulated distance |",
      "| --- | --- | --- | --- | ---: | ---: |", ...rows)
    else lines.push("No collisions.")
  }
  return lines.join("\n") + "\n"
}
