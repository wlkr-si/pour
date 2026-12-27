function recipe(board, tokens) {
  const swatches = tokens.palette.map(color => color.hex)
  if (!swatches.length) {
    for (const color of tokens.styles.colors) {
      const match = color.match(/#[0-9a-f]{6}$/i)
      if (match) swatches.push(match[0])
    }
  }
  const rows = [
    "import 'package:flutter/material.dart';",
    "",
    "class PourTheme {",
    "  const PourTheme._();",
    ""
  ]
  swatches.forEach((hex, index) => {
    rows.push("  static const swatch" + (index + 1) + " = Color(0xFF" + hex.slice(1).toUpperCase() + ");")
  })
  rows.push("  static const palette = <Color>[" + swatches.map((_, index) => "swatch" + (index + 1)).join(", ") + "];")
  rows.push(
    "",
    "  static ColorScheme colorScheme({Brightness brightness = Brightness.light}) {",
    "    return ColorScheme.fromSeed(",
    "      seedColor: " + (swatches.length ? "swatch1" : "Colors.blue") + ",",
    "      brightness: brightness,",
    "    );",
    "  }",
    "",
    "  static ThemeData themeData({Brightness brightness = Brightness.light}) {",
    "    return ThemeData(",
    "      colorScheme: colorScheme(brightness: brightness),"
  )
  if (tokens.styles.fonts.length) {
    const raw = tokens.styles.fonts[0]
    const quoted = raw.match(/^"([^"]+)"|^'([^']+)'/)
    const family = quoted ? quoted[1] || quoted[2] : raw.split(",")[0].trim()
    if (family) rows.push("      fontFamily: " + JSON.stringify(family).replace(/\$/g, "\\$") + ",")
  }
  rows.push("      useMaterial3: true,", "    );", "  }", "}")
  return rows.join("\n") + "\n"
}
