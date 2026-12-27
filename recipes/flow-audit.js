function plainText(value) {
  return (value || "").replace(/[\r\n]+/g, " ").trim()
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
}

function cell(value) {
  return plainText(value).replace(/\|/g, "&#124;") || "—"
}

function recipe(board) {
  const titles = new Map(board.items.map(item => [item.id, item.title]))
  const lines = ["# " + plainText(board.title || board.slug) + " — Flow audit"]
  for (const flow of board.flows) {
    if (flow.steps.length < 2) continue
    lines.push(
      "",
      "## " + plainText(flow.title || flow.slug),
      "",
      "**App** " + (plainText(flow.app_name) || "—"),
      "",
      "| # | Screen | Caption | Interaction |",
      "| --- | --- | --- | --- |"
    )
    flow.steps.forEach((step, index) => {
      const screen = plainText(step.screen_name) ? step.screen_name : titles.get(step.item_id) || step.item_id
      lines.push("| " + (index + 1) + " | " + cell(screen) + " | " + cell(step.caption) + " | " + cell(step.interaction) + " |")
    })
  }
  if (lines.length === 1) lines.push("", "No multi-screen flows.")
  return lines.join("\n") + "\n"
}
