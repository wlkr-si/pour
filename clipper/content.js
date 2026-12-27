(() => {
  if (globalThis.pourCaptureReady) return
  globalThis.pourCaptureReady = true

  let closePicker, stitch
  const frame = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))

  function clampedRect(left, top, right, bottom) {
    const x = Math.max(0, left)
    const y = Math.max(0, top)
    const width = Math.min(innerWidth, right) - x
    const height = Math.min(innerHeight, bottom) - y
    return width > 0 && height > 0 ? {x, y, width, height} : null
  }

  function viewportState() {
    return {width:innerWidth, height:innerHeight, dpr:devicePixelRatio, scrollX, scrollY}
  }

  function pick(fontData, id) {
    closePicker?.()
    if (stitch) throw new Error("Wait for the full-page capture to finish.")

    const host = document.createElement("div")
    host.popover = "manual"
    host.setAttribute("aria-label", "Pour capture picker")
    const hostStyles = {
      all:"initial", position:"fixed", inset:"0", margin:"0", border:"0", padding:"0",
      width:"auto", height:"auto", overflow:"visible", "z-index":"2147483647",
      background:"transparent", cursor:"crosshair", "touch-action":"none", "user-select":"none"
    }
    for (const [key, value] of Object.entries(hostStyles)) host.style.setProperty(key, value, "important")

    const shadow = host.attachShadow({mode:"closed"})
    const sheet = new CSSStyleSheet()
    sheet.replaceSync(`
      :host::backdrop { background: transparent; pointer-events: none }
      div, span { box-sizing: border-box; position: absolute; pointer-events: none }
      div { border: 1.5px solid #8B8543 }
      span {
        background: #F7F6F3;
        border: 1px solid #8B8543;
        color: #0B0B0C;
        padding: 2px 6px;
        white-space: nowrap;
        font: 400 12px/16px "Pour Picker Mono", ui-monospace, monospace;
      }
      @media (prefers-color-scheme: dark) {
        span { background: #0B0B0C; color: #F7F6F3 }
      }
    `)
    shadow.adoptedStyleSheets = [sheet]
    const box = document.createElement("div")
    const badge = document.createElement("span")
    box.hidden = badge.hidden = true
    shadow.append(box, badge)

    const mono = new FontFace("Pour Picker Mono", Uint8Array.from(atob(fontData), char => char.charCodeAt(0)))
    document.fonts.add(mono)
    document.documentElement.append(host)
    if (host.showPopover) host.showPopover()

    const listeners = new AbortController()
    const options = {capture:true, signal:listeners.signal}
    let last, origin, pointerId, dragging = false, finishing = false

    function draw(rect) {
      box.hidden = badge.hidden = !rect
      if (!rect) return
      const {x, y, width, height} = rect
      Object.assign(box.style, {left:x + "px", top:y + "px", width:width + "px", height:height + "px"})
      badge.textContent = Math.max(1, Math.round(width)) + "×" + Math.max(1, Math.round(height))
      badge.style.left = Math.max(0, Math.min(x, innerWidth - badge.offsetWidth)) + "px"
      badge.style.top = (y >= 26 ? y - 26 : Math.min(y + 4, Math.max(0, innerHeight - 22))) + "px"
    }

    function hover(x, y) {
      host.style.setProperty("pointer-events", "none", "important")
      const element = document.elementFromPoint(x, y)
      host.style.removeProperty("pointer-events")
      const rect = element?.getBoundingClientRect()
      return rect && clampedRect(rect.left, rect.top, rect.right, rect.bottom)
    }

    function selection(x, y) {
      if (origin && Math.hypot(x - origin.x, y - origin.y) >= 4) dragging = true
      if (!dragging) return hover(x, y)
      return clampedRect(Math.min(x, origin.x), Math.min(y, origin.y), Math.max(x, origin.x), Math.max(y, origin.y))
    }

    function teardown() {
      listeners.abort()
      host.remove()
      document.fonts.delete(mono)
      if (closePicker === teardown) closePicker = undefined
    }

    function finish(rect) {
      if (finishing) return
      finishing = true
      host.style.setProperty("visibility", "hidden", "important")
      const viewport = viewportState()
      if (!rect) teardown()
      const ready = rect ? frame().then(teardown) : Promise.resolve()
      ready.then(() => chrome.runtime.sendMessage({type:"picker-result", id, rect, viewport})).catch(teardown)
    }

    function block(event) {
      event.preventDefault()
      event.stopImmediatePropagation()
    }

    host.addEventListener("pointermove", event => {
      if (finishing || !event.isPrimary) return
      event.stopPropagation()
      const {clientX:x, clientY:y} = event
      last = {x, y}
      draw(selection(x, y))
    }, options)
    host.addEventListener("pointerdown", event => {
      if (event.button !== 0 || !event.isPrimary || finishing) return
      block(event)
      origin = {x:event.clientX, y:event.clientY}
      pointerId = event.pointerId
      host.setPointerCapture(pointerId)
      draw(hover(origin.x, origin.y))
    }, options)
    host.addEventListener("pointerup", event => {
      if (event.pointerId !== pointerId) return
      block(event)
      finish(selection(event.clientX, event.clientY))
    }, options)
    host.addEventListener("pointercancel", () => finish(null), options)
    for (const event of ["click", "auxclick", "contextmenu", "dragstart"]) host.addEventListener(event, block, options)
    window.addEventListener("keydown", event => {
      if (event.key !== "Escape") return
      block(event)
      finish(null)
    }, options)
    window.addEventListener("scroll", () => {
      if (!finishing && last && !origin) draw(hover(last.x, last.y))
    }, options)
    window.addEventListener("pagehide", teardown, options)
    closePicker = teardown
  }

  function restoreStyle(element, name) {
    const value = element.style.getPropertyValue(name)
    const priority = element.style.getPropertyPriority(name)
    return () => {
      if (value) element.style.setProperty(name, value, priority)
      else element.style.removeProperty(name)
    }
  }

  function stopStitch() {
    if (!stitch) return
    const {x, y, restore, timer} = stitch
    stitch = undefined
    clearTimeout(timer)
    window.removeEventListener("pagehide", stopStitch)
    for (const undo of restore.reverse()) undo()
    window.scrollTo({left:x, top:y, behavior:"instant"})
  }

  async function scrollSlice(top) {
    window.scrollTo({left:0, top, behavior:"instant"})
    await frame()
    const root = document.scrollingElement
    const {clientWidth:width, clientHeight:height, scrollHeight:pageHeight} = root
    return {top:scrollY, width, height, pageHeight, viewportWidth:innerWidth, viewportHeight:innerHeight, dpr:devicePixelRatio}
  }

  async function beginStitch() {
    if (stitch) throw new Error("A full-page capture is already running.")
    closePicker?.()
    const root = document.scrollingElement
    const restore = ["scroll-snap-type", "overflow-anchor"].map(name => restoreStyle(root, name))
    stitch = {x:scrollX, y:scrollY, restore, timer:setTimeout(stopStitch, 15000)}
    window.addEventListener("pagehide", stopStitch, {once:true})
    root.style.setProperty("scroll-snap-type", "none", "important")
    root.style.setProperty("overflow-anchor", "none", "important")
    const first = await scrollSlice(0)
    const stationary = []
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT)
    for (let element = walker.nextNode(); element; element = walker.nextNode()) {
      if (!element.style) continue
      const {position} = getComputedStyle(element)
      if (position !== "fixed" && position !== "sticky") continue
      if (position === "sticky") {
        const {top, bottom} = element.getBoundingClientRect()
        if (top >= first.height || bottom <= 0) continue
      }
      stationary.push(element)
    }
    if (!stitch) throw new Error("Full-page capture expired.")
    stitch.stationary = stationary
    return first
  }

  async function nextSlice(top) {
    if (!stitch) throw new Error("Full-page capture expired.")
    for (const element of stitch.stationary) {
      stitch.restore.push(restoreStyle(element, "transition-property"), restoreStyle(element, "opacity"))
      element.style.setProperty("transition-property", "none", "important")
      element.style.setProperty("opacity", "0", "important")
    }
    stitch.stationary.length = 0
    return scrollSlice(top)
  }

  chrome.runtime.onMessage.addListener((message, sender, respond) => {
    if (sender.id !== chrome.runtime.id || sender.tab) return false
    const action = {
      "picker-open":() => pick(message.font, message.id),
      "picker-close":() => closePicker?.(),
      "picker-viewport":viewportState,
      "stitch-start":beginStitch,
      "stitch-next":() => nextSlice(message.top),
      "stitch-stop":stopStitch
    }[message.type]
    if (!action) return false
    Promise.resolve().then(action).then(result => respond({result}), error => respond({error:error.message}))
    return true
  })
})()
