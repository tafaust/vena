(() => {
  const canvas = document.querySelector("#ascii")
  if (!canvas) return

  const ctx = canvas.getContext("2d", { alpha: true })
  if (!ctx) return

  const reduced = matchMedia("(prefers-reduced-motion: reduce)")
  const glyphs = " .,:;+-=~|/{}[]venaVENA"
  const cellW = 8
  const cellH = 13
  const pointer = { x: 0.62, y: 0.38, live: 0 }
  const target = { x: 0.62, y: 0.38, live: 0 }

  let cols = 0
  let rows = 0
  let visible = true
  let frame = 0
  let last = 0
  let time = 0

  const hash = (x, y) => {
    const n = Math.sin(x * 127.1 + y * 311.7) * 43758.5453
    return n - Math.floor(n)
  }

  const smooth = t => t * t * (3 - 2 * t)

  const noise = (x, y) => {
    const x0 = Math.floor(x)
    const y0 = Math.floor(y)
    const u = smooth(x - x0)
    const v = smooth(y - y0)
    const a = hash(x0, y0)
    const b = hash(x0 + 1, y0)
    const c = hash(x0, y0 + 1)
    const d = hash(x0 + 1, y0 + 1)
    return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
  }

  const field = (x, y, t) => {
    let value = 0
    let amp = 0.55
    let freq = 1
    for (let i = 0; i < 4; i++) {
      value += amp * noise(x * freq + t, y * freq - t * 0.7)
      amp *= 0.5
      freq *= 2.07
    }
    return value
  }

  const vein = (x, y, t) => {
    const a = Math.abs(Math.sin((x * 1.7 + y * 0.35 + t * 0.18) * Math.PI))
    const b = Math.abs(Math.sin((x * -0.8 + y * 2.1 - t * 0.12) * Math.PI))
    return Math.min(a, b)
  }

  const resize = () => {
    const width = window.innerWidth
    const height = window.innerHeight
    cols = Math.ceil(width / cellW) + 1
    rows = Math.ceil(height / cellH) + 1
    const dpr = Math.min(2, window.devicePixelRatio || 1)
    canvas.width = Math.floor(width * dpr)
    canvas.height = Math.floor(height * dpr)
    canvas.style.width = width + "px"
    canvas.style.height = height + "px"
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.font = "600 11px ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    ctx.textBaseline = "top"
  }

  const paint = () => {
    const t = time * 0.00018
    ctx.clearRect(0, 0, window.innerWidth, window.innerHeight)
    for (let row = 0; row < rows; row++) {
      for (let col = 0; col < cols; col++) {
        let x = col / cols
        let y = row / rows
        if (pointer.live > 0.01) {
          const dx = x - pointer.x
          const dy = y - pointer.y
          const falloff = Math.exp(-18 * (dx * dx + dy * dy)) * pointer.live
          const angle = 1.8 * falloff
          const c = Math.cos(angle)
          const s = Math.sin(angle)
          x = pointer.x + dx * c - dy * s
          y = pointer.y + dx * s + dy * c
        }
        const n = field(x * 3.4, y * 3.4, t)
        const v = vein(x, y, t)
        let density = Math.max(0, (n - 0.18) / 0.82)
        density = density * 0.78 + (1 - Math.min(1, v * 2.6)) * 0.62
        if (density < 0.05) continue
        const ch = glyphs[Math.min(glyphs.length - 1, Math.floor(density * (glyphs.length - 1)))]
        if (ch === " ") continue
        const glow = Math.min(1, density)
        const red = Math.round(70 + glow * 150)
        const green = Math.round(10 + glow * 22)
        const blue = Math.round(16 + glow * 36)
        ctx.fillStyle = "rgba(" + red + "," + green + "," + blue + "," + (0.28 + glow * 0.7) + ")"
        ctx.fillText(ch, col * cellW, row * cellH)
      }
    }
  }

  const tick = now => {
    if (now - last >= 42) {
      time += Math.min(84, now - last || 42)
      last = now
      pointer.x += (target.x - pointer.x) * 0.18
      pointer.y += (target.y - pointer.y) * 0.18
      pointer.live += (target.live - pointer.live) * 0.12
      paint()
    }
    frame = requestAnimationFrame(tick)
  }

  const refresh = () => {
    cancelAnimationFrame(frame)
    if (reduced.matches || !visible || document.hidden) {
      target.live = 0
      pointer.live = 0
      if (reduced.matches) time = 0
      paint()
      return
    }
    last = performance.now()
    frame = requestAnimationFrame(tick)
  }

  window.addEventListener("pointermove", event => {
    if (reduced.matches || event.pointerType === "touch") return
    target.x = event.clientX / window.innerWidth
    target.y = event.clientY / window.innerHeight
    target.live = 1
  })
  window.addEventListener("pointerleave", () => { target.live = 0 })
  window.addEventListener("blur", () => { target.live = 0 })
  window.addEventListener("resize", () => {
    resize()
    paint()
  })
  document.addEventListener("visibilitychange", refresh)
  reduced.addEventListener("change", refresh)
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting
    refresh()
  }).observe(canvas)

  resize()
  refresh()
})()
