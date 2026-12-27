function recipe(board, tokens) {
  const rows = tokens.palette.map((color, i) => "  --" + board.slug + "-swatch-" + (i + 1) + ": " + color.hex + ";")
  return ":root {\n" + rows.join("\n") + "\n}\n"
}
