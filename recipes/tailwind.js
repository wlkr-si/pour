function recipe(board, tokens) {
  const rows = tokens.palette.map((color, i) => "  --color-" + board.slug + "-" + (i + 1) + ": " + color.hex + ";")
  for (const [key, values] of [["radius", tokens.styles.radii], ["spacing", tokens.styles.spacing], ["text", tokens.styles.type_scale]]) {
    values.filter(v => /^\d+(\.\d+)?(px|rem|em)$/.test(v)).forEach((value, i) => {
      rows.push("  --" + key + "-" + board.slug + "-" + (i + 1) + ": " + value + ";")
    })
  }
  return "@theme {\n" + rows.join("\n") + "\n}\n"
}
