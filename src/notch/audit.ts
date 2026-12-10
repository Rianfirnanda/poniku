/**
 * Pemeriksa tata letak untuk peragaan (hanya versi pengembangan):
 * mencari isi yang terpotong tepi poni, teks yang meluap, dan tombol yang saling menimpa.
 */
export function auditLayout(tag: string): string[] {
  const out: string[] = [];
  const notch = document.querySelector<HTMLElement>(".notch");
  const full = document.querySelector<HTMLElement>(".layer.full.show");
  if (!notch || !full) return [`${tag}: panel tidak terbuka`];
  const nr = notch.getBoundingClientRect();
  const name = (el: Element) => {
    const c = typeof el.className === "string" ? el.className : (el.getAttribute("class") ?? "");
    const t = (el.textContent ?? "").trim().slice(0, 24);
    return `${el.tagName.toLowerCase()}.${c.split(" ").filter((x) => !x.startsWith("svelte-")).join(".")} "${t}"`;
  };
  const visible = (el: Element) => {
    const s = getComputedStyle(el);
    return s.visibility !== "hidden" && s.display !== "none" && Number(s.opacity) > 0.05;
  };
  const inScroller = (el: Element) => !!el.parentElement?.closest(".scroll, .lines, [data-scroll]");

  for (const el of full.querySelectorAll<HTMLElement>("*")) {
    if (!visible(el) || el.closest("svg") && el.tagName !== "svg") continue;
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) continue;
    if (inScroller(el)) continue;
    const over = Math.max(nr.left - r.left, r.right - nr.right, r.bottom - nr.bottom);
    if (over > 1.5) out.push(`${tag}: terpotong ${over.toFixed(1)}px ${name(el)}`);
    const s = getComputedStyle(el);
    if (
      el.children.length === 0 &&
      el.scrollWidth > el.clientWidth + 1 &&
      s.textOverflow !== "ellipsis" &&
      s.overflowX !== "auto" &&
      s.overflowX !== "scroll" &&
      el.tagName !== "INPUT" &&
      el.tagName !== "TEXTAREA"
    ) {
      out.push(`${tag}: teks meluap ${el.scrollWidth}>${el.clientWidth} ${name(el)}`);
    }
  }

  // Tombol panah halaman tidak boleh menimpa tombol lain.
  const navs = [...full.querySelectorAll<HTMLElement>(".nav")].map((n) => n.getBoundingClientRect());
  for (const b of full.querySelectorAll<HTMLElement>(".page button, .page input, .page a, .page textarea")) {
    if (!visible(b)) continue;
    const r = b.getBoundingClientRect();
    for (const n of navs) {
      if (r.left < n.right - 1 && r.right > n.left + 1 && r.top < n.bottom - 1 && r.bottom > n.top + 1) {
        out.push(`${tag}: panah menimpa ${name(b)}`);
      }
    }
  }
  return [...new Set(out)].slice(0, 30);
}
