function extractStyles(preview) {
  const groups = preview ? ["colors", "fonts"] : ["colors", "fonts", "type_scale", "radii", "shadows", "spacing"]
  const values = Object.fromEntries(groups.map(name => [name, new Map()]))
  const headings = {}
  let body, mono, fallback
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
    const sample = {family:style.fontFamily, size:style.fontSize, weight:Number(style.fontWeight)}
    fallback ||= sample
    if (element.matches("h1,h2,h3,h4,h5,h6,[role=heading]")) {
      const level = element.getAttribute("aria-level") || element.localName.slice(1)
      const name = /^[1-6]$/.test(level) ? "H" + level : "Heading"
      if (!headings[name] || parseFloat(sample.size) > parseFloat(headings[name].size)) headings[name] = sample
    }
    if (element.matches("p,li")) body ||= sample
    if (element.matches("code,pre,kbd,samp") || /monospace|\bmono\b/i.test(style.fontFamily)) mono ||= sample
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
  const scale = Object.entries(headings)
    .sort((a, b) => parseFloat(b[1].size) - parseFloat(a[1].size))
  const display = scale[0]?.[1].family
  body ||= fallback
  if (body) scale.push(["Body", body])
  if (mono) scale.push(["Mono", mono])
  const roles = {display, body:body?.family, mono:mono?.family}
  return {styleguide:styles, roles, typography:scale}
}
