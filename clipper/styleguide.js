function extractStyles(preview) {
  const groups = preview ? ["colors", "fonts"] : ["colors", "fonts", "type_scale", "radii", "shadows", "spacing"]
  const values = Object.fromEntries(groups.map(name => [name, new Map()]))
  const roles = {display:"", body:"", mono:""}
  let largestHeading = 0
  function count(group, value) {
    if (!value || value === "none" || value === "normal" || value === "0px") return
    const map = values[group]
    map.set(value, (map.get(value) || 0) + 1)
  }
  const context = document.createElement("canvas").getContext("2d")
  function color(value) {
    if (value === "rgba(0, 0, 0, 0)") return
    context.fillStyle = value
    if (/^#[0-9a-f]{6}$/i.test(context.fillStyle)) count("colors", context.fillStyle)
  }
  const walker = document.createTreeWalker(document.body || document.documentElement, NodeFilter.SHOW_ELEMENT)
  let element = walker.currentNode
  const limit = preview ? 2000 : 15000
  for (let index = 0; element && index < limit; index++, element = walker.nextNode()) {
    const rect = element.getBoundingClientRect()
    if (!rect.width || !rect.height || rect.bottom <= 0 || rect.top >= innerHeight || rect.right <= 0 || rect.left >= innerWidth) continue
    const style = getComputedStyle(element)
    if (style.visibility !== "visible" || style.opacity === "0" || style.display === "none") continue
    count("fonts", style.fontFamily)
    color(style.color)
    color(style.backgroundColor)
    if (preview) continue
    if (element.matches("h1,h2,h3,h4,h5,h6,[role=heading]") && parseFloat(style.fontSize) > largestHeading) {
      roles.display = style.fontFamily
      largestHeading = parseFloat(style.fontSize)
    }
    if (!roles.body && element.matches("p,li,article")) roles.body = style.fontFamily
    if (!roles.mono && (element.matches("code,pre,kbd,samp") || /monospace|\bmono\b/i.test(style.fontFamily))) roles.mono = style.fontFamily
    count("type_scale", style.fontSize)
    count("radii", style.borderRadius)
    count("shadows", style.boxShadow)
    for (const key of ["paddingTop", "paddingRight", "paddingBottom", "paddingLeft", "marginTop", "marginRight", "marginBottom", "marginLeft", "rowGap", "columnGap"]) {
      if (parseFloat(style[key]) > 0) count("spacing", style[key])
    }
  }
  const styles = Object.fromEntries(Object.entries(values).map(([name, counts]) => [
    name, [...counts].sort((a,b) => b[1] - a[1]).slice(0, preview ? (name === "colors" ? 6 : 1) : 32).map(([value]) => value)
  ]))
  if (preview) return styles
  roles.body ||= styles.fonts[0] || ""
  return {styleguide:styles, roles}
}
