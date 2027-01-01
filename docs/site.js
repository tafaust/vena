(() => {
  const logo = document.querySelector("#brand-logo");
  const dock = document.querySelector(".logo-dock");
  const space = document.querySelector(".hero-logo-space");
  if (logo && dock && space) {
    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    let start = null;

    const clamp = (n, a, b) => Math.min(b, Math.max(a, n));
    const mix = (a, b, t) => a + (b - a) * t;
    const ease = (t) => t * t * (3 - 2 * t);

    const measure = () => {
      logo.classList.remove("is-flying");
      logo.style.cssText = "";
      const box = space.getBoundingClientRect();
      start = {
        pageTop: box.top + scrollY,
        left: box.left,
        height: box.height,
        width: box.width,
      };
    };

    const place = () => {
      if (!start) measure();
      const dest = dock.getBoundingClientRect();
      const travel = Math.max(96, start.pageTop - dest.top - 8);
      const raw = reduced.matches
        ? scrollY > 8
          ? 1
          : 0
        : clamp(scrollY / travel, 0, 1);
      const t = ease(raw);
      if (t <= 0) {
        logo.classList.remove("is-flying");
        logo.style.cssText = "";
        return;
      }
      const fromTop = start.pageTop - scrollY;
      logo.classList.add("is-flying");
      logo.style.top = mix(fromTop, dest.top, t) + "px";
      logo.style.left = mix(start.left, dest.left, t) + "px";
      logo.style.height = mix(start.height, dest.height, t) + "px";
      logo.style.width = mix(start.width, dest.width, t) + "px";
    };

    measure();
    place();
    addEventListener("scroll", place, { passive: true });
    addEventListener("resize", () => {
      measure();
      place();
    });
    reduced.addEventListener("change", place);
  }

  for (const button of document.querySelectorAll("[data-copy]")) {
    button.addEventListener("click", async () => {
      const text = button.getAttribute("data-copy") || "";
      const previous = button.textContent;
      try {
        await navigator.clipboard.writeText(text);
        button.textContent = "copied";
      } catch {
        const area = document.createElement("textarea");
        area.value = text;
        area.setAttribute("readonly", "");
        area.style.position = "fixed";
        area.style.left = "-9999px";
        document.body.append(area);
        area.select();
        button.textContent = document.execCommand("copy") ? "copied" : "select";
        area.remove();
      }
      setTimeout(() => {
        button.textContent = previous;
      }, 1200);
    });
  }

  const links = [...document.querySelectorAll(".guide aside a[href^='#']")];
  if (!links.length) return;
  const sections = links
    .map((link) => document.querySelector(link.getAttribute("href")))
    .filter(Boolean);
  const mark = () => {
    let current = sections[0];
    for (const section of sections) {
      if (section.getBoundingClientRect().top < 120) current = section;
    }
    for (const link of links) {
      const on = current && link.getAttribute("href") === "#" + current.id;
      if (on) link.setAttribute("aria-current", "page");
      else link.removeAttribute("aria-current");
    }
  };
  mark();
  addEventListener("scroll", mark, { passive: true });
})();
