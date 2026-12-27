function recipe(board, tokens) {
  const colors = tokens.palette.map(({hex}) => {
    const parts = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) + ".0 / 255.0")
    return "        Color(.sRGB, red: " + parts[0] + ", green: " + parts[1] + ", blue: " + parts[2] + "),"
  })
  return "import SwiftUI\n\nenum PourPalette {\n    static let colors: [Color] = [\n" + colors.join("\n") + "\n    ]\n}\n"
}
