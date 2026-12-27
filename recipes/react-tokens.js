function namedValue(raw) {
  const match = raw.match(/^([^:]+):\s*(.+)$/)
  return match ? { name: match[1].trim(), value: match[2].trim() } : { value: raw }
}

function pixels(value) {
  return /^(\d+(\.\d+)?|\.\d+)$/.test(value) ? value + "px" : value
}

function scaleEntry(raw) {
  const entry = namedValue(raw)
  const match = entry.value.match(/^((?:\d+(?:\.\d+)?|\.\d+)(?:px|rem|em|%)?)(?:\s*\/\s*((?:\d+(?:\.\d+)?|\.\d+)(?:px|rem|em|%)?))?(?:,\s*(\d{1,4})(?:,\s*(.+))?)?$/)
  if (!match) return entry
  const token = entry.name ? { name: entry.name } : {}
  token.fontSize = pixels(match[1])
  if (match[2]) token.lineHeight = match[2]
  if (match[3]) token.fontWeight = Number(match[3])
  if (match[4]) token.fontFamily = match[4]
  return token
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

function accentInk(hex) {
  const paper = "#F5F4F1"
  const obsidian = "#181817"
  const light = luminance(hex)
  const onPaper = contrast(light, luminance(paper))
  const onObsidian = contrast(light, luminance(obsidian))
  if (Math.max(onPaper, onObsidian) < 4.5) return ""
  return onPaper >= onObsidian ? paper : obsidian
}

function accentColors(swatches, guide) {
  let bestChroma = -1
  let best = { accent: "#98904A", accentInk: "#181817" }
  for (const swatch of swatches) {
    const chroma = swatch.a * swatch.a + swatch.b * swatch.b
    if (chroma <= bestChroma) continue
    const ink = accentInk(swatch.hex)
    if (!ink) continue
    best = { accent: swatch.hex, accentInk: ink }
    bestChroma = chroma
  }
  if (bestChroma >= 0) return best
  for (const { value } of guide) {
    if (!/^#[0-9a-f]{6}$/i.test(value)) continue
    const ink = accentInk(value)
    if (ink) return { accent: value, accentInk: ink }
  }
  return best
}

function moduleExport(name, value) {
  return "export const " + name + " = " + JSON.stringify(value, null, 2) + " as const;\n"
}

function recipe(board, tokens) {
  const swatches = tokens.palette.filter(swatch => /^#[0-9a-f]{6}$/i.test(swatch.hex))
  const guide = tokens.styles.colors.map(namedValue)
  const palette = { swatches: swatches.map(swatch => swatch.hex), guide }
  const { accent, accentInk } = accentColors(swatches, guide)
  const theme = {
    light: {
      surface: "#F7F6F3", surfaceRaised: "#FDFCFA", ink: "#161513", inkSoft: "#625F58",
      accent, accentInk, border: "#E3E0D9"
    },
    dark: {
      surface: "#0B0B0C", surfaceRaised: "#141415", ink: "#EDECE8", inkSoft: "#9C9A95",
      accent, accentInk, border: "#232325"
    }
  }
  const typography = {
    fontFamilies: tokens.styles.fonts,
    typeScale: tokens.styles.type_scale.map(scaleEntry)
  }
  return [moduleExport("palette", palette), moduleExport("theme", theme), moduleExport("typography", typography)].join("\n")
}
