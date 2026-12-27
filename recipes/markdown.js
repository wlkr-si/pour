function oneLine(text) {
  return text.replace(/[\r\n]+/g, " ").trim()
}

function imageLine(item) {
  const extensions = {
    "image/jpeg": "jpg",
    "image/gif": "gif",
    "image/png": "png",
    "image/webp": "webp",
    "image/svg+xml": "svg"
  }
  const hash = item.hash
  if (!/^[0-9a-f]{64}$/.test(hash)) return ""
  const extension = extensions[item.mime]
  const path = extension
    ? "blobs/" + hash.slice(0, 2) + "/" + hash + "." + extension
    : "thumbs/" + hash + "_400.png"
  const title = oneLine(item.title || "Image").replace(/\[/g, "&#91;").replace(/\]/g, "&#93;")
  return "![" + title + "](" + path + ")"
}

function quoteBlock(item) {
  const lines = (item.note || item.title).replace(/\r\n?/g, "\n").trim().split("\n")
  const quote = lines.map(line => line ? "> " + line : ">").join("\n")
  return item.author ? quote + "\n— " + oneLine(item.author) : quote
}

function recipe(board) {
  const sections = new Map()
  const unsectioned = []
  for (const item of board.items) {
    let block = ""
    if (item.kind === "save") block = imageLine(item)
    if (item.kind === "note") block = quoteBlock(item)
    if (!block) continue
    const section = oneLine(item.section || "")
    if (!section) {
      unsectioned.push(block)
      continue
    }
    if (!sections.has(section)) sections.set(section, [])
    sections.get(section).push(block)
  }
  const blocks = ["# " + oneLine(board.title || board.slug), ...unsectioned]
  sections.forEach((items, section) => {
    blocks.push("## " + section)
    for (const item of items) blocks.push(item)
  })
  return blocks.join("\n\n") + "\n"
}
