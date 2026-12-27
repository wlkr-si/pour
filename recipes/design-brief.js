function literal(value) {
  return (value || "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/#/g, "&#35;").replace(/\\/g, "&#92;").replace(/\[/g, "&#91;").replace(/\]/g, "&#93;")
    .replace(/\*/g, "&#42;").replace(/_/g, "&#95;").replace(/`/g, "&#96;")
    .replace(/\|/g, "&#124;").replace(/~/g, "&#126;")
}

function oneLine(value) {
  return literal(value).replace(/[\r\n]+/g, " ").trim()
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

function paletteSection(swatches) {
  if (!swatches.length) return ["No palette swatches yet."]
  const paper = luminance("#F5F4F1")
  const obsidian = luminance("#181817")
  const lines = [
    "| Swatch | Share | On Paper `#F5F4F1` | On Obsidian `#181817` |",
    "| --- | ---: | ---: | ---: |"
  ]
  for (const swatch of swatches) {
    const light = luminance(swatch.hex)
    lines.push("| `" + swatch.hex + "` | " + (swatch.weight * 100).toFixed(1) + "% | " +
      contrast(light, paper) + " | " + contrast(light, obsidian) + " |")
  }
  return lines
}

function styleSection(styles, specimens) {
  const lines = ["**Specimens** " + specimens.map(item => oneLine(item.title || item.id)).join(", "), ""]
  const groups = [
    ["Font families", styles.fonts],
    ["Type scale", styles.type_scale],
    ["Colors", styles.colors],
    ["Radii", styles.radii],
    ["Spacing", styles.spacing],
    ["Shadows", styles.shadows]
  ]
  for (const [label, values] of groups) {
    if (values && values.length) lines.push("- **" + label + "** " + values.map(oneLine).join(", "))
  }
  return lines
}

function flowSection(flows, titles) {
  if (!flows.length) return ["No UI flows yet."]
  const lines = []
  for (const flow of flows) {
    lines.push("### " + oneLine(flow.title || flow.slug), "")
    if (flow.app_name) lines.push("**App** " + oneLine(flow.app_name), "")
    if (!flow.steps.length) {
      lines.push("No screens yet.", "")
      continue
    }
    lines.push("| # | Screen | Interaction | Caption |", "| --- | --- | --- | --- |")
    flow.steps.forEach((step, index) => {
      const screen = oneLine(step.screen_name) || oneLine(titles.get(step.item_id) || step.item_id)
      lines.push("| " + (index + 1) + " | " + (screen || "—") + " | " +
        (oneLine(step.interaction) || "—") + " | " + (oneLine(step.caption) || "—") + " |")
    })
    lines.push("")
  }
  return lines
}

function referenceSection(items) {
  if (!items.length) return ["No references yet."]
  const sections = new Map()
  for (const item of items) {
    const section = (item.section || "").trim()
    if (!sections.has(section)) sections.set(section, [])
    sections.get(section).push(item)
  }
  const lines = []
  sections.forEach((references, section) => {
    lines.push("### " + (oneLine(section) || "Unsectioned"), "")
    for (const item of references) {
      if (item.kind === "note") {
        const quote = (item.note || item.title || "").trim().split(/\r\n?|\n/)
        for (const line of quote) lines.push(line.trim() ? "> " + oneLine(line) : ">")
        if (item.author) lines.push(">", "> — " + oneLine(item.author))
      } else {
        const label = oneLine(item.title || item.id) || "Untitled"
        const source = oneLine(item.source_url || item.url)
        lines.push("- **" + label + "**" + (source ? " · " + source : ""))
      }
      const rationale = oneLine(item.caption)
      if (rationale && item.kind === "note") lines.push("", "**Rationale** " + rationale)
      if (rationale && item.kind !== "note") lines.push("  - **Rationale** " + rationale)
      lines.push("")
    }
  })
  return lines
}

function recipe(board, tokens) {
  const lines = [
    "# " + oneLine(board.title || board.slug) + " — Design brief",
    "",
    "- **Board** `" + board.slug + "`",
    "- **Tags** " + (board.tags.map(oneLine).join(", ") || "—")
  ]
  const description = oneLine(board.description)
  if (description) lines.push("", description)
  lines.push("", "## Dominant palette", "", ...paletteSection(tokens.palette))
  const specimens = board.items.filter(item => item.kind === "styleguide")
  if (specimens.length) lines.push("", "## Typography and style guide", "", ...styleSection(tokens.styles, specimens))
  const titles = new Map(board.items.map(item => [item.id, item.title]))
  lines.push("", "## UI flows", "", ...flowSection(board.flows, titles))
  lines.push("", "## Curated references", "", ...referenceSection(board.items))
  return lines.join("\n").trimEnd() + "\n"
}
