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

function theme(surface, raised, ink, soft, accent, accentInk, border) {
  return [
    "--surface: " + surface + ";",
    "--surface-raised: " + raised + ";",
    "--ink: " + ink + ";",
    "--ink-soft: " + soft + ";",
    "--accent: " + accent + ";",
    "--accent-ink: " + accentInk + ";",
    "--border: " + border + ";"
  ]
}

function recipe(board, tokens) {
  const paper = "#F5F4F1"
  const obsidian = "#181817"
  const paperLight = luminance(paper)
  const obsidianLight = luminance(obsidian)
  const palette = tokens.palette.filter(color => /^#[0-9a-f]{6}$/i.test(color.hex))
  let accent = "#98904A"
  let accentInk = obsidian
  let bestChroma = -1
  for (const swatch of palette) {
    const chroma = swatch.a * swatch.a + swatch.b * swatch.b
    if (chroma <= bestChroma) continue
    const light = luminance(swatch.hex)
    const onPaper = contrast(light, paperLight)
    const onObsidian = contrast(light, obsidianLight)
    if (Math.max(onPaper, onObsidian) < 4.5) continue
    accent = swatch.hex
    accentInk = onPaper >= onObsidian ? paper : obsidian
    bestChroma = chroma
  }

  const light = theme("#F7F6F3", "#FDFCFA", "#161513", "#625F58", accent, accentInk, "#E3E0D9")
  const dark = theme("#0B0B0C", "#141415", "#EDECE8", "#9C9A95", accent, accentInk, "#232325")
  palette.forEach((swatch, index) => light.push("--palette-" + (index + 1) + ": " + swatch.hex + ";"))
  return ":root {\n  " + light.join("\n  ") + "\n}\n\n" +
    "@media (prefers-color-scheme: dark) {\n  :root {\n    " + dark.join("\n    ") + "\n  }\n}\n"
}
