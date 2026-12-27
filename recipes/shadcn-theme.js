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

function mix(a, b, amount) {
  return "#" + [1, 3, 5].map(offset => {
    const x = parseInt(a.slice(offset, offset + 2), 16)
    const y = parseInt(b.slice(offset, offset + 2), 16)
    return Math.round(x + (y - x) * amount).toString(16).padStart(2, "0")
  }).join("")
}

function ink(hex) {
  const light = luminance(hex)
  return contrast(light, 0) >= contrast(light, 1) ? "#000000" : "#FFFFFF"
}

function chroma(color) {
  return color.a * color.a + color.b * color.b
}

function roles(tokens) {
  const colors = tokens.palette.filter(color => /^#[0-9a-f]{6}$/i.test(color.hex))
  colors.sort((a, b) => chroma(b) - chroma(a))
  const primary = colors.length ? colors[0].hex : "#98904A"
  const accent = colors.length > 1 ? colors[1].hex : mix(primary, ink(primary), 0.35)
  colors.sort((a, b) => luminance(a.hex) - luminance(b.hex))
  const low = colors.length ? colors[0].hex : "#181817"
  const high = colors.length ? colors[colors.length - 1].hex : "#F5F4F1"
  const light = luminance(high) >= 0.75 ? high : mix(high, "#FFFFFF", 0.9)
  const dark = luminance(low) <= 0.05 ? low : mix(low, "#000000", 0.85)
  return { primary, accent, light, dark }
}

function theme(background, text, primary, accent, dark) {
  const values = {}
  function pair(name, surface, preferred) {
    values[name] = surface
    const key = name === "background" ? "foreground" : name + "-foreground"
    values[key] = contrast(luminance(surface), luminance(preferred)) >= 4.5 ? preferred : ink(surface)
  }
  const raised = mix(background, "#FFFFFF", dark ? 0.05 : 0.6)
  pair("background", background, text)
  pair("card", raised, text)
  pair("popover", raised, text)
  pair("primary", primary, text)
  pair("secondary", mix(background, primary, 0.16), text)
  pair("muted", mix(background, text, 0.08), mix(background, text, 0.72))
  pair("accent", accent, text)
  pair("destructive", dark ? "#FF8080" : "#B91C1C", text)
  values.border = mix(background, text, 0.16)
  values.input = mix(background, text, 0.24)
  values.ring = contrast(luminance(primary), luminance(background)) >= 3 ? primary : mix(primary, text, 0.7)
  return values
}

function block(selector, lines) {
  return selector + " {\n  " + lines.join(";\n  ") + ";\n}\n"
}

function declarations(values) {
  return Object.keys(values).map(key => "--" + key + ": " + values[key])
}

function recipe(board, tokens) {
  const { primary, accent, light, dark } = roles(tokens)
  const day = theme(light, dark, primary, accent, false)
  const night = theme(dark, light, primary, accent, true)
  const aliases = Object.keys(day).map(key => "--color-" + key + ": var(--" + key + ")")
  aliases.push("--radius-sm: calc(var(--radius) - 4px)", "--radius-md: calc(var(--radius) - 2px)",
    "--radius-lg: var(--radius)", "--radius-xl: calc(var(--radius) + 4px)")
  day.radius = "0.625rem"
  night.radius = day.radius
  return block("@theme inline", aliases) + "\n" + block(":root", declarations(day)) + "\n" + block(".dark", declarations(night))
}
