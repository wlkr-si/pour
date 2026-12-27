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

function plain(value) {
  return (value || "").replace(/\s+/g, " ").trim()
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/([\\`*_\[\]~#!|])/g, "\\$1")
}

function recipe(board, tokens) {
  const lines = ["# " + plain(board.title || board.slug) + " — Brand direction", ""]
  if (board.description) lines.push(plain(board.description), "")
  if (board.tags.length) lines.push("**Tags** " + board.tags.map(plain).join(" · "), "")

  const { primary, accent, neutral, light, dark } = roles(tokens)
  lines.push("## Color roles", "")
  if (!tokens.palette.length) lines.push("Starter colors until the board has a palette.", "")
  lines.push("| Role | Fill | Text | Contrast | WCAG text |", "| --- | --- | --- | ---: | --- |")
  for (const [name, hex] of [["Primary", primary], ["Accent", accent], ["Neutral", neutral], ["Surface Light", light], ["Surface Dark", dark]]) {
    const text = ink(hex)
    const ratio = contrast(luminance(hex), luminance(text))
    lines.push("| " + name + " | `" + hex + "` | `" + text + "` | " + ratio.toFixed(2) + ":1 | " + (ratio >= 7 ? "AAA" : "AA") + " |")
  }

  const styles = tokens.styles
  const rows = [["Typography", styles.fonts], ["Type scale", styles.type_scale], ["Spacing", styles.spacing], ["Radius", styles.radii]]
  if (rows.some(row => row[1].length)) {
    lines.push("", "## Style guide", "", "| Token | Samples |", "| --- | --- |")
    for (const [name, values] of rows) {
      if (values.length) lines.push("| " + name + " | " + values.map(plain).join(" · ") + " |")
    }
  }

  const highlights = board.items.filter(item => plain(item.caption)).slice(0, 3)
  if (highlights.length) {
    lines.push("", "## Rationale", "")
    for (const item of highlights) lines.push("- **" + plain(item.title || item.kind) + "** — " + plain(item.caption))
  }

  if (board.flows.length) {
    const titles = new Map(board.items.map(item => [item.id, item.title]))
    lines.push("", "## Mobbin flows", "")
    for (const flow of board.flows) {
      const screens = flow.steps.map(step => plain(step.screen_name || titles.get(step.item_id) || step.item_id))
      const app = flow.app_name ? plain(flow.app_name) + " · " : ""
      lines.push("- **" + app + plain(flow.title || flow.slug) + "** (" + screens.length + " steps)" +
        (screens.length ? " — " + screens.join(" → ") : ""))
    }
  }
  return lines.join("\n") + "\n"
}
