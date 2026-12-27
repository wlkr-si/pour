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
  const neutral = colors.length ? colors[colors.length - 1].hex : "#797979"
  colors.sort((a, b) => luminance(a.hex) - luminance(b.hex))
  const low = colors.length ? colors[0].hex : "#181817"
  const high = colors.length ? colors[colors.length - 1].hex : "#F5F4F1"
  const light = luminance(high) >= 0.75 ? high : mix(high, "#FFFFFF", 0.9)
  const dark = luminance(low) <= 0.05 ? low : mix(low, "#000000", 0.85)
  return { primary, accent, neutral, light, dark }
}

function rgba(hex) {
  const [r, g, b] = [1, 3, 5].map(offset => Math.round(parseInt(hex.slice(offset, offset + 2), 16) / 255 * 10000) / 10000)
  return { r, g, b, a: 1 }
}

function describe(hex) {
  const text = ink(hex)
  return "hex " + hex + ", contrast " + contrast(luminance(hex), luminance(text)).toFixed(2) + ":1 with " + text
}

function recipe(board, tokens) {
  const variables = []
  function color(name, light, dark) {
    variables.push({
      id: "color-" + name,
      name: "Color/" + name,
      resolvedType: "COLOR",
      valuesByMode: { Light: rgba(light), Dark: rgba(dark) },
      description: "Light " + describe(light) + "; Dark " + describe(dark)
    })
  }

  function lengths(group, samples) {
    samples.forEach((sample, index) => {
      const parts = sample.trim().match(/^(?:([^:]+):\s*)?(\d+(?:\.\d+)?|\.\d+)(px|rem)?$/i)
      if (!parts) return
      const value = parseFloat(parts[2]) * ((parts[3] || "").toLowerCase() === "rem" ? 16 : 1)
      if (!Number.isFinite(value)) return
      const label = (parts[1] || parts[2]).replace(/[.\/{}]/g, "-").trim()
      variables.push({
        id: group.toLowerCase() + "-" + (index + 1),
        name: group + "/" + (index + 1) + " " + label,
        resolvedType: "FLOAT",
        valuesByMode: { Light: value, Dark: value },
        description: sample
      })
    })
  }

  const { primary, accent, neutral, light, dark } = roles(tokens)
  color("Background", light, dark)
  color("Foreground", dark, light)
  color("Primary", primary, primary)
  color("Accent", accent, accent)
  color("Neutral", neutral, neutral)
  tokens.palette.forEach((swatch, index) => {
    if (/^#[0-9a-f]{6}$/i.test(swatch.hex)) color("Swatch " + (index + 1), swatch.hex, swatch.hex)
  })
  lengths("Spacing", tokens.styles.spacing)
  lengths("Radius", tokens.styles.radii)
  return JSON.stringify({ name: board.title || board.slug, modes: ["Light", "Dark"], variables }, null, 2) + "\n"
}
