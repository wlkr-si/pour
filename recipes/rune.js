function recipe(board, tokens) {
  const colors = tokens.palette.map(c => '        rune::hex("' + c.hex + '").unwrap(),')
  return "pub fn palette() -> [rune::Color; " + colors.length + "] {\n    [\n" + colors.join("\n") + "\n    ]\n}\n"
}
