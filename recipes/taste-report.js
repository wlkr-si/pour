function cell(value) {
  return (value || "").replace(/[\r\n]+/g, " ").trim()
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/#/g, "&#35;").replace(/\\/g, "&#92;").replace(/\[/g, "&#91;").replace(/\]/g, "&#93;")
    .replace(/\*/g, "&#42;").replace(/_/g, "&#95;").replace(/`/g, "&#96;")
    .replace(/\|/g, "&#124;").replace(/~/g, "&#126;")
}

function saveKind(item) {
  if (item.kind !== "save") return item.kind || "unknown"
  const media = (item.mime || "").split("/")[0]
  if (media === "image" || media === "video" || media === "audio") return media
  return "save"
}

function hostname(url) {
  const match = (url || "").trim().match(/^(?:https?:)?\/\/([^/?#\s]+)/i)
  if (!match) return ""
  const authority = match[1].split("@").pop()
  const host = authority.match(/^(\[[0-9a-f:.]+\]|[^:\s]+)(?::[0-9]+)?$/i)
  return host ? host[1].toLowerCase().replace(/\.$/, "") : ""
}

function count(tally, value) {
  tally.set(value, (tally.get(value) || 0) + 1)
}

function ranked(tally) {
  const entries = []
  tally.forEach((total, label) => entries.push([label, total]))
  return entries.sort((left, right) => right[1] - left[1] || (left[0] < right[0] ? -1 : left[0] > right[0] ? 1 : 0))
}

function summary(entries) {
  return entries.map(entry => cell(entry[0]) + " (" + entry[1] + ")").join(", ") || "—"
}

function paletteSection(palette) {
  if (!palette.length) return ["No palette swatches yet."]
  let light = 0
  let dark = 0
  for (const swatch of palette) {
    if (swatch.l >= 0.5) light += swatch.weight
    else dark += swatch.weight
  }
  const total = light + dark
  const balance = total
    ? (100 * light / total).toFixed(1) + "% light, " + (100 * dark / total).toFixed(1) + "% dark"
    : "—"
  const dominant = palette.slice(0, 5).map(swatch => "`" + swatch.hex + "` (" + (swatch.weight * 100).toFixed(1) + "%)")
  return ["- **Dominant swatches** " + dominant.join(", "), "- **Light and dark balance** " + balance]
}

function recipe(board, tokens) {
  const kinds = new Map()
  const sections = new Map()
  const tags = new Map()
  const hosts = new Map()
  const orientations = { landscape: 0, portrait: 0, square: 0, unknown: 0 }
  for (const item of board.items) {
    count(kinds, saveKind(item))
    count(sections, (item.section || "").trim())
    const itemTags = new Set(item.tags || [])
    itemTags.forEach(tag => count(tags, tag))
    const host = hostname(item.source_url) || hostname(item.url)
    if (host) count(hosts, host)
    if (!(item.width > 0 && item.height > 0)) orientations.unknown++
    else if (item.width > item.height) orientations.landscape++
    else if (item.width < item.height) orientations.portrait++
    else orientations.square++
  }

  const lines = [
    "# " + cell(board.title || board.slug) + " — Taste report",
    "",
    "- **Saves** " + board.items.length + " total",
    "- **By kind** " + summary(ranked(kinds)),
    "- **Flows** " + board.flows.length,
    "- **Sections** " + (sections.size - (sections.has("") ? 1 : 0)),
    "",
    "## Sections",
    "",
    "| Section | Saves |",
    "| --- | ---: |"
  ]
  ranked(sections).forEach(entry => {
    if (entry[0]) lines.push("| " + cell(entry[0]) + " | " + entry[1] + " |")
  })
  if (sections.has("")) lines.push("| Unsectioned | " + sections.get("") + " |")
  if (!sections.size) lines.push("| — | 0 |")
  lines.push(
    "",
    "## Tags and sources",
    "",
    "- **Top tags** " + summary(ranked(tags).slice(0, 5)),
    "- **Top source hostnames** " + summary(ranked(hosts).slice(0, 5)),
    "",
    "## Orientation",
    "",
    "- **Landscape** " + orientations.landscape,
    "- **Portrait** " + orientations.portrait,
    "- **Square** " + orientations.square,
    "- **Dimensions unavailable** " + orientations.unknown,
    "",
    "## Palette",
    "",
    ...paletteSection(tokens.palette)
  )
  return lines.join("\n") + "\n"
}
