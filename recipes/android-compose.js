function channel(hex, offset) {
  return parseInt(hex.slice(offset, offset + 2), 16)
}

function linearChannel(hex, offset) {
  const value = channel(hex, offset) / 255
  return value <= 0.04045 ? value / 12.92 : Math.pow((value + 0.055) / 1.055, 2.4)
}

function luminance(hex) {
  return 0.2126 * linearChannel(hex, 1) + 0.7152 * linearChannel(hex, 3) + 0.0722 * linearChannel(hex, 5)
}

function contrast(a, b) {
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
}

function inkFor(hex) {
  const background = luminance(hex)
  const paper = "#F5F4F1"
  const obsidian = "#181817"
  const light = contrast(background, luminance(paper))
  const dark = contrast(background, luminance(obsidian))
  if (Math.max(light, dark) >= 4.5) return light >= dark ? paper : obsidian
  return contrast(background, 1) >= contrast(background, 0) ? "#FFFFFF" : "#000000"
}

function mixedColor(seed, target, amount) {
  return "#" + [1, 3, 5].map(offset => {
    const value = Math.round(channel(seed, offset) * (1 - amount) + channel(target, offset) * amount)
    return value.toString(16).padStart(2, "0")
  }).join("")
}

function accentOn(seed, surface, target) {
  const background = luminance(surface)
  for (let step = 0; step < 16; step++) {
    const hex = mixedColor(seed, target, step / 16)
    if (contrast(luminance(hex), background) >= 4.5) return hex
  }
  return target
}

function chroma(swatch) {
  return swatch.a * swatch.a + swatch.b * swatch.b
}

function kotlinColor(hex) {
  return "Color(0xFF" + hex.slice(1).toUpperCase() + ")"
}

function scheme(name, factory, seeds, mode, inverse) {
  const colors = {}
  const roles = ["Primary", "Secondary", "Tertiary"]
  roles.forEach((role, index) => {
    const key = role.toLowerCase()
    const accent = accentOn(seeds[index], mode.accentSurface, mode.toward)
    const container = mixedColor(seeds[index], mode.surface, 0.78)
    colors[key] = accent
    colors["on" + role] = inkFor(accent)
    colors[key + "Container"] = container
    colors["on" + role + "Container"] = inkFor(container)
  })
  Object.assign(colors, {
    background: mode.surface,
    onBackground: mode.ink,
    surface: mode.surface,
    onSurface: mode.ink,
    surfaceVariant: mode.variant,
    onSurfaceVariant: mode.soft,
    surfaceTint: colors.primary,
    surfaceBright: mode.bright,
    surfaceDim: mode.dim,
    surfaceContainerLowest: mode.lowest,
    surfaceContainerLow: mode.low,
    surfaceContainer: mode.container,
    surfaceContainerHigh: mode.high,
    surfaceContainerHighest: mode.variant,
    inverseSurface: inverse.surface,
    inverseOnSurface: inverse.ink,
    inversePrimary: accentOn(seeds[0], inverse.accentSurface, inverse.toward),
    outline: mode.soft,
    outlineVariant: mode.variant
  })
  const lines = Object.entries(colors).map(([role, hex]) => "    " + role + " = " + kotlinColor(hex) + ",")
  return ["val " + name + " = " + factory + "(", ...lines, ")"]
}

function recipe(board, tokens) {
  const swatches = tokens.palette.filter(swatch => /^#[0-9a-f]{6}$/i.test(swatch.hex))
  const ranked = swatches.slice().sort((a, b) => chroma(b) - chroma(a)).map(swatch => swatch.hex)
  const guide = tokens.styles.colors.map(value => value.replace(/^[^:]+:\s*/, "").trim())
    .find(value => /^#[0-9a-f]{6}$/i.test(value))
  const primary = ranked[0] || guide || "#98904A"
  const seeds = [primary, ranked[1] || primary, ranked[2] || primary]
  const light = {
    surface: "#F7F6F3", ink: "#161513", soft: "#625F58", variant: "#E3E0D9", toward: "#000000",
    accentSurface: "#E3E0D9", lowest: "#FFFFFF", low: "#F7F6F3", container: "#F0EEE9",
    high: "#E9E6DF", dim: "#E3E0D9", bright: "#FDFCFA"
  }
  const dark = {
    surface: "#0B0B0C", ink: "#EDECE8", soft: "#9C9A95", variant: "#2C2C2E", toward: "#FFFFFF",
    accentSurface: "#313133", lowest: "#080809", low: "#141415", container: "#1B1B1D",
    high: "#232325", dim: "#0B0B0C", bright: "#313133"
  }
  const lines = [
    "package pour.theme",
    "",
    "import androidx.compose.material3.darkColorScheme",
    "import androidx.compose.material3.lightColorScheme",
    "import androidx.compose.ui.graphics.Color",
    ""
  ]
  swatches.forEach((swatch, index) => {
    lines.push("val PourSwatch" + (index + 1) + " = " + kotlinColor(swatch.hex))
  })
  if (swatches.length) lines.push("")
  lines.push(...scheme("PourLightColors", "lightColorScheme", seeds, light, dark), "",
    ...scheme("PourDarkColors", "darkColorScheme", seeds, dark, light))
  return lines.join("\n") + "\n"
}
