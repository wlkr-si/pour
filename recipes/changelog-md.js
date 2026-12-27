function oneLine(value) {
  return (value || "").replace(/[\r\n]+/g, " ").trim()
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/[#\\\[\]*_`|~]/g, character => "&#" + character.charCodeAt(0) + ";")
    .replace(/^[-+=]/, character => "&#" + character.charCodeAt(0) + ";")
    .replace(/^(\d+)([.)])\s/, (prefix, number, marker) => number + "&#" + marker.charCodeAt(0) + "; ")
}

function linearChannel(hex, offset) {
  const channel = parseInt(hex.slice(offset, offset + 2), 16) / 255
  return channel <= 0.04045 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4)
}

function luminance(hex) {
  return 0.2126 * linearChannel(hex, 1) + 0.7152 * linearChannel(hex, 3) + 0.0722 * linearChannel(hex, 5)
}

function contrast(a, b) {
  return ((Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)).toFixed(2) + ":1"
}

function appendPalette(lines, palette) {
  if (!palette.length) return
  const paper = luminance("#F5F4F1")
  const obsidian = luminance("#181817")
  lines.push(
    "", "## Dominant palette", "",
    "| Swatch | Share | Paper `#F5F4F1` | Obsidian `#181817` |",
    "| --- | ---: | ---: | ---: |"
  )
  for (const swatch of palette) {
    const light = luminance(swatch.hex)
    const share = (swatch.weight * 100).toFixed(1) + "%"
    lines.push("| `" + swatch.hex + "` | " + share + " | " + contrast(light, paper) + " | " + contrast(light, obsidian) + " |")
  }
}

function appendTypography(lines, styles) {
  if (!styles.fonts.length && !styles.type_scale.length) return
  lines.push("", "## Typography", "")
  if (styles.fonts.length) lines.push("- **Font families** " + styles.fonts.map(oneLine).join(", "))
  if (styles.type_scale.length) {
    lines.push("- **Type scale**")
    for (const entry of styles.type_scale) lines.push("  - " + oneLine(entry))
  }
}

function appendSaves(lines, saves) {
  if (!saves.length) return
  const sections = new Map()
  for (const item of saves) {
    const section = (item.section || "").trim()
    if (!sections.has(section)) sections.set(section, [])
    sections.get(section).push(item)
  }
  lines.push("", "## References")
  sections.forEach((items, section) => {
    lines.push("", "### " + (oneLine(section) || "Unsectioned"), "")
    for (const item of items) {
      const rationale = oneLine(item.caption)
      lines.push("- **" + oneLine(item.title || item.id) + "**" + (rationale ? " — " + rationale : ""))
    }
  })
}

function appendQuotes(lines, quotes) {
  if (!quotes.length) return
  lines.push("", "## Quotes")
  for (const item of quotes) {
    lines.push("")
    const quote = (item.note || item.title || "").trim().split(/\r\n?|\n/)
    for (const line of quote) lines.push(line.trim() ? "> " + oneLine(line) : ">")
    if (item.author) lines.push(">", "> — " + oneLine(item.author))
    if (item.caption) lines.push("", oneLine(item.caption))
  }
}

function appendFlows(lines, flows, items) {
  if (!flows.length) return
  const titles = new Map(items.map(item => [item.id, item.title]))
  lines.push("", "## UI flows")
  for (const flow of flows) {
    lines.push("", "### " + oneLine(flow.title || flow.slug), "")
    if (flow.app_name) lines.push("**App** " + oneLine(flow.app_name), "")
    if (!flow.steps.length) lines.push("No screens recorded.")
    flow.steps.forEach((step, index) => {
      const screen = oneLine(step.screen_name || titles.get(step.item_id) || step.item_id)
      const details = [oneLine(step.interaction), oneLine(step.caption)].filter(value => value)
      lines.push((index + 1) + ". **" + screen + "**" + (details.length ? " — " + details.join(" · ") : ""))
    })
  }
}

function recipe(board, tokens) {
  const lines = ["# " + oneLine(board.title || board.slug) + " — Design changelog"]
  if (board.description) lines.push("", oneLine(board.description))
  if (board.tags.length) lines.push("", "**Tags** " + board.tags.map(oneLine).join(", "))
  appendPalette(lines, tokens.palette)
  appendTypography(lines, tokens.styles)
  appendSaves(lines, board.items.filter(item => item.kind === "save"))
  appendQuotes(lines, board.items.filter(item => item.kind === "note"))
  appendFlows(lines, board.flows, board.items)
  return lines.join("\n").trimEnd() + "\n"
}
