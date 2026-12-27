function channel(hex, offset) {
  return parseInt(hex.slice(offset, offset + 2), 16)
}

function linearChannel(hex, offset) {
  const value = channel(hex, offset) / 255
  return value <= 0.04045 ? value / 12.92 : Math.pow((value + 0.055) / 1.055, 2.4)
}

function luminance(hex) {
  return 0.2126 * linearChannel(hex, 1) + 0.7152 * linearChannel(hex, 3) + 0.0722 * linearChannel(hex, 5)
}

function contrast(a, b) {
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
}

function accentOn(seed, surface, toward) {
  const background = luminance(surface)
  for (let step = 0; step < 16; step++) {
    const hex = "#" + [1, 3, 5].map(offset => {
      const value = Math.round((channel(seed, offset) * (16 - step) + toward * step) / 16)
      return value.toString(16).padStart(2, "0")
    }).join("")
    if (contrast(luminance(hex), background) >= 4.5) return hex
  }
  return toward === 0 ? "#000000" : "#FFFFFF"
}

function accentInk(hex) {
  const background = luminance(hex)
  const paper = "#F5F4F1"
  const obsidian = "#181817"
  const light = contrast(background, luminance(paper))
  const dark = contrast(background, luminance(obsidian))
  if (Math.max(light, dark) >= 4.5) return light >= dark ? paper : obsidian
  return contrast(background, 1) >= contrast(background, 0) ? "#FFFFFF" : "#000000"
}

function chroma(swatch) {
  return swatch.a * swatch.a + swatch.b * swatch.b
}

function rgbLiteral(hex) {
  return "0x" + hex.slice(1).toUpperCase()
}

function recipe(board, tokens) {
  const swatches = tokens.palette.filter(swatch => /^#[0-9a-f]{6}$/i.test(swatch.hex))
  const dominant = swatches.slice().sort((a, b) => chroma(b) - chroma(a))[0]
  const guide = tokens.styles.colors.map(value => value.replace(/^[^:]+:\s*/, "").trim())
    .find(value => /^#[0-9a-f]{6}$/i.test(value))
  const seed = (dominant && dominant.hex) || guide || "#98904A"
  const lightSurface = "#F7F6F3"
  const darkRaised = "#141415"
  const lightAccent = accentOn(seed, lightSurface, 0)
  const darkAccent = accentOn(seed, darkRaised, 255)
  const roles = [
    ["surface", lightSurface, "#0B0B0C"],
    ["surfaceRaised", "#FDFCFA", darkRaised],
    ["ink", "#161513", "#EDECE8"],
    ["inkSoft", "#625F58", "#9C9A95"],
    ["accent", lightAccent, darkAccent],
    ["accentInk", accentInk(lightAccent), accentInk(darkAccent)],
    ["border", "#E3E0D9", "#232325"]
  ]
  const lines = [
    "import SwiftUI",
    "#if canImport(UIKit)",
    "import UIKit",
    "#elseif canImport(AppKit)",
    "import AppKit",
    "#endif",
    "",
    "enum PourPalette {"
  ]
  for (const [name, light, dark] of roles) {
    lines.push("    static var " + name + ": Color { adaptive(" + rgbLiteral(light) + ", " + rgbLiteral(dark) + ") }")
  }
  if (swatches.length) lines.push("")
  swatches.forEach((swatch, index) => {
    lines.push("    static var swatch" + (index + 1) + ": Color { fixed(" + rgbLiteral(swatch.hex) + ") }")
  })
  lines.push(
    "",
    "    private static func adaptive(_ light: UInt32, _ dark: UInt32) -> Color {",
    "        #if canImport(UIKit)",
    "        return Color(uiColor: UIColor { traits in",
    "            let (red, green, blue) = components(traits.userInterfaceStyle == .dark ? dark : light)",
    "            return UIColor(red: red, green: green, blue: blue, alpha: 1)",
    "        })",
    "        #elseif canImport(AppKit)",
    "        return Color(nsColor: NSColor(name: nil) { appearance in",
    "            let isDark = appearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua",
    "            let (red, green, blue) = components(isDark ? dark : light)",
    "            return NSColor(srgbRed: red, green: green, blue: blue, alpha: 1)",
    "        })",
    "        #endif",
    "    }",
    "",
    "    private static func fixed(_ hex: UInt32) -> Color {",
    "        let (red, green, blue) = components(hex)",
    "        return Color(.sRGB, red: Double(red), green: Double(green), blue: Double(blue))",
    "    }",
    "",
    "    private static func components(_ hex: UInt32) -> (CGFloat, CGFloat, CGFloat) {",
    "        (CGFloat((hex >> 16) & 0xFF) / 255,",
    "         CGFloat((hex >> 8) & 0xFF) / 255,",
    "         CGFloat(hex & 0xFF) / 255)",
    "    }",
    "}"
  )
  return lines.join("\n") + "\n"
}
