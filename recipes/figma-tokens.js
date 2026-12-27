function namedValue(raw) {
  const parts = raw.match(/^([^:]+):\s*(.+)$/)
  return parts ? [parts[1], parts[2]] : ["", raw]
}

function addToken(group, name, type, value) {
  let key = name
  let index = 2
  while (group[key]) {
    key = name + "-" + index
    index++
  }
  group[key] = { value, type }
}

function tokenName(prefix, label, index) {
  const slug = label.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "")
  return prefix + (slug ? "-" + slug : "-" + (index + 1))
}

function pixels(value) {
  return /^(\d+(\.\d+)?|\.\d+)$/.test(value) ? value + "px" : value
}

function lengths(values, type) {
  const group = {}
  values.forEach((raw, index) => {
    const [label, value] = namedValue(raw)
    const parts = value.trim().split(/\s+/).map(pixels)
    if (parts.length <= 4 && parts.every(part => /^(\d+(\.\d+)?|\.\d+)(px|rem)$/.test(part))) {
      addToken(group, tokenName("sample", label, index), type, parts.join(" "))
    }
  })
  return group
}

function recipe(board, tokens) {
  const color = {}
  const typography = {}
  tokens.palette.forEach((swatch, index) => {
    addToken(color, "swatch-" + (index + 1), "color", swatch.hex)
  })
  tokens.styles.colors.forEach((raw, index) => {
    const [label, value] = namedValue(raw)
    if (/^#([0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(value)) {
      addToken(color, tokenName("guide", label, index), "color", value)
    }
  })
  tokens.styles.fonts.forEach((value, index) => {
    addToken(typography, "family-" + (index + 1), "fontFamilies", value)
  })
  tokens.styles.type_scale.forEach((raw, index) => {
    const [label, value] = namedValue(raw)
    const parts = value.match(/^((?:\d+(?:\.\d+)?|\.\d+)(?:px|rem)?)(?:\s*\/\s*((?:\d+(?:\.\d+)?|\.\d+)(?:px|rem|%)?))?(?:,\s*(\d{1,4})(?:,.*)?)?$/)
    if (!parts) return
    addToken(typography, tokenName("size", label, index), "fontSizes", pixels(parts[1]))
    if (parts[2]) addToken(typography, tokenName("line-height", label, index), "lineHeights", pixels(parts[2]))
    if (parts[3]) addToken(typography, tokenName("weight", label, index), "fontWeights", parts[3])
  })
  return JSON.stringify({
    board: {
      color,
      typography,
      borderRadius: lengths(tokens.styles.radii, "borderRadius"),
      spacing: lengths(tokens.styles.spacing, "spacing")
    },
    $themes: [],
    $metadata: { tokenSetOrder: ["board"] }
  }, null, 2) + "\n"
}
