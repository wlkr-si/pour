function xml(text) {
  return text.replace(/[\x00-\x08\x0B\x0C\x0E-\x1F\uFFFE\uFFFF]/g, "")
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;").replace(/'/g, "&apos;")
}

function linearChannel(hex, offset) {
  const channel = parseInt(hex.slice(offset, offset + 2), 16) / 255
  return channel <= 0.04045 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4)
}

function luminance(hex) {
  return 0.2126 * linearChannel(hex, 1) + 0.7152 * linearChannel(hex, 3) + 0.0722 * linearChannel(hex, 5)
}

function rating(ratio) {
  return ratio >= 7 ? "AAA" : ratio >= 4.5 ? "AA" : ratio >= 3 ? "AA+" : "—"
}

function rect(x, y, width, height, fill, stroke) {
  return '<rect x="' + x + '" y="' + y + '" width="' + width + '" height="' + height +
    '" fill="' + fill + '"' + (stroke ? ' stroke="' + stroke + '"' : '') + '/>'
}

function header(color, x, y) {
  return [
    rect(x, y, 84, 14, color.hex, "#C9C5BB"),
    '<text x="' + x + '" y="' + (y + 32) + '" font-family="Geist Mono, monospace" font-size="12">' + color.hex + '</text>',
    '<text x="' + x + '" y="' + (y + 48) + '" font-size="11" fill="#625F58">' + color.name + '</text>'
  ]
}

function recipe(board, tokens) {
  const paper = "#F5F4F1"
  const obsidian = "#181817"
  const seen = new Set([paper, obsidian])
  const colors = []
  for (const swatch of tokens.palette) {
    if (!/^#[0-9a-f]{6}$/i.test(swatch.hex)) continue
    const hex = swatch.hex.toUpperCase()
    if (seen.has(hex)) continue
    seen.add(hex)
    colors.push({ hex, name: "", light: luminance(hex) })
    if (colors.length === 6) break
  }
  colors.push({ hex: paper, name: "Paper", light: luminance(paper) },
    { hex: obsidian, name: "Obsidian", light: luminance(obsidian) })

  const title = xml((board.title || board.slug).replace(/[\r\n\t]+/g, " ").trim())
  const margin = 28
  const cellWidth = 108
  const cellHeight = 62
  const left = margin + cellWidth
  const top = 152
  const bottom = top + colors.length * cellHeight
  const width = Math.max(468, left + colors.length * cellWidth + margin)
  const height = bottom + 56
  const lines = [
    '<svg xmlns="http://www.w3.org/2000/svg" width="' + width + '" height="' + height +
      '" viewBox="0 0 ' + width + ' ' + height + '" role="img" aria-labelledby="contrast-title contrast-desc">',
    '<title id="contrast-title">' + title + ' — WCAG 2.1 contrast matrix</title>',
    '<desc id="contrast-desc">Columns are foreground swatches and rows are backgrounds. Each cell shows the contrast ratio and WCAG text grade.</desc>',
    rect(0, 0, width, height, paper),
    '<g fill="' + obsidian + '" font-family="Geist, Arial, sans-serif">',
    '<text x="28" y="32" font-size="13" fill="#625F58">WCAG 2.1 contrast matrix</text>',
    '<svg x="28" y="39" width="' + (width - 2 * margin) + '" height="41" overflow="hidden">',
    '<text x="0" y="30" font-size="28" font-weight="500">' + title + '</text>',
    '</svg>',
    '<text x="28" y="111" font-size="11" fill="#625F58">Foreground →</text>',
    '<text x="28" y="130" font-size="11" fill="#625F58">Background ↓</text>'
  ]
  colors.forEach((color, index) => {
    lines.push(...header(color, left + index * cellWidth + 12, top - 55))
    lines.push(...header(color, margin, top + index * cellHeight + 9))
  })
  colors.forEach((background, row) => {
    colors.forEach((foreground, column) => {
      const ratio = (Math.max(background.light, foreground.light) + 0.05) /
        (Math.min(background.light, foreground.light) + 0.05)
      const level = rating(ratio)
      const x = left + column * cellWidth
      const y = top + row * cellHeight
      lines.push(
        '<g transform="translate(' + x + ' ' + y + ')">',
        '<title>' + foreground.hex + ' on ' + background.hex + ' · ' + ratio + ':1 · ' + level + '</title>',
        rect(0, 0, cellWidth, cellHeight, "#FDFCFA", "#E3E0D9"),
        rect(12, 13, 24, 36, background.hex, "#C9C5BB"),
        rect(19, 22, 10, 18, foreground.hex),
        '<text x="45" y="28" font-family="Geist Mono, monospace" font-size="13" font-weight="600">' + ratio.toFixed(2) + ':1</text>',
        rect(44, 34, 33, 17, "#EFEDE8"),
        '<text x="60.5" y="46" font-size="10" font-weight="600" text-anchor="middle">' + level + '</text>',
        '</g>'
      )
    })
  })
  lines.push('<text x="28" y="' + (bottom + 32) + '" font-size="12" fill="#625F58">' +
    'AAA ≥ 7:1 · AA ≥ 4.5:1 · AA+ ≥ 3:1 (large text) · — below 3:1</text>', '</g>', '</svg>')
  return lines.join("\n") + "\n"
}
