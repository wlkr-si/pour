function linearChannel(hex, offset) {
  const channel = parseInt(hex.slice(offset, offset + 2), 16) / 255
  return channel <= 0.04045 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4)
}

function relativeLuminance(hex) {
  return 0.2126 * linearChannel(hex, 1) + 0.7152 * linearChannel(hex, 3) + 0.0722 * linearChannel(hex, 5)
}

function level(ratio) {
  if (ratio >= 7) return "AAA"
  if (ratio >= 4.5) return "AA"
  if (ratio >= 3) return "AA Large"
  return "Fail"
}

function recipe(board, tokens) {
  const swatches = tokens.palette.map(color => ({
    hex: color.hex,
    luminance: relativeLuminance(color.hex)
  }))
  const pairs = []
  for (let first = 0; first < swatches.length; first++) {
    const a = swatches[first]
    for (let second = first + 1; second < swatches.length; second++) {
      const b = swatches[second]
      const lighter = Math.max(a.luminance, b.luminance)
      const darker = Math.min(a.luminance, b.luminance)
      const ratio = (lighter + 0.05) / (darker + 0.05)
      pairs.push({
        colorA: a.hex,
        colorB: b.hex,
        ratio,
        contrast: ratio.toFixed(2) + ":1",
        level: level(ratio)
      })
    }
  }
  return { board: board.slug, swatches, pairs }
}
