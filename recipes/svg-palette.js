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

function contrast(a, b) {
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
}

function recipe(board, tokens) {
  const paper = "#F5F4F1"
  const obsidian = "#181817"
  const title = (board.title || board.slug).replace(/[\r\n\t]+/g, " ").trim()
  const swatches = tokens.palette.filter(color => /^#[0-9a-f]{6}$/i.test(color.hex)).slice(0, 12)
  const rows = Math.ceil(swatches.length / 8)
  const columns = Math.ceil(swatches.length / (rows || 1))
  const height = rows ? 118 + rows * 112 + (rows - 1) * 12 + 40 : 210
  const lines = [
    '<svg xmlns="http://www.w3.org/2000/svg" width="800" height="' + height + '" viewBox="0 0 800 ' + height + '" role="img" aria-labelledby="palette-title">',
    '<title id="palette-title">' + xml(title) + ' — Board palette</title>',
    '<rect width="800" height="' + height + '" fill="' + paper + '"/>',
    '<g font-family="Geist, system-ui, sans-serif" fill="' + obsidian + '">',
    '<text x="40" y="43" font-size="13" fill="#625F58">Board palette</text>',
    '<svg x="40" y="55" width="720" height="48" overflow="hidden">',
    '<text x="0" y="33" font-size="32" font-weight="500">' + xml(title) + '</text>',
    '</svg>'
  ]
  if (!rows) lines.push('<text x="40" y="150" font-size="16" fill="#625F58">No palette swatches yet.</text>')
  const paperLight = luminance(paper)
  const obsidianLight = luminance(obsidian)
  for (let row = 0; row < rows; row++) {
    const colors = swatches.slice(row * columns, (row + 1) * columns)
    const y = 118 + row * 124
    colors.forEach((swatch, index) => {
      const hex = swatch.hex.toLowerCase()
      const light = luminance(hex)
      const onPaper = contrast(light, paperLight)
      const onObsidian = contrast(light, obsidianLight)
      const ink = onPaper >= onObsidian ? paper : obsidian
      const ratio = Math.max(onPaper, onObsidian)
      const rating = ratio >= 7 ? "AAA" : ratio >= 4.5 ? "AA" : "Below AA"
      const left = 40 + Math.round(720 * index / colors.length)
      const right = 40 + Math.round(720 * (index + 1) / colors.length)
      lines.push(
        '<g>',
        '<title>' + xml(hex + ' with ' + ink + ' ink: ' + ratio.toFixed(2) + ':1 (' + rating + ')') + '</title>',
        '<rect x="' + left + '" y="' + y + '" width="' + (right - left) + '" height="112" fill="' + xml(hex) + '"/>'
      )
      if (ratio < 4.5) {
        const backing = ink === paper ? obsidian : paper
        lines.push('<rect x="' + (left + 8) + '" y="' + (y + 60) + '" width="74" height="44" fill="' + backing + '"/>')
      }
      lines.push(
        '<text x="' + (left + 14) + '" y="' + (y + 78) + '" font-family="Geist Mono, ui-monospace, monospace" font-size="14" font-weight="500" fill="' + ink + '">' + xml(hex) + '</text>',
        '<text x="' + (left + 14) + '" y="' + (y + 96) + '" font-size="11" font-weight="500" fill="' + ink + '">' + rating + '</text>',
        '</g>'
      )
    })
  }
  lines.push('</g>', '</svg>')
  return lines.join("\n") + "\n"
}
