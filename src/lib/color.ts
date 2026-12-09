// Ambil warna dominan dari sampul album untuk gaya "Warna sampul".

export interface Palette {
  primary: string;
  secondary: string;
}

function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  r /= 255;
  g /= 255;
  b /= 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  if (max === min) return [0, 0, l];
  const d = max - min;
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
  let h = 0;
  if (max === r) h = (g - b) / d + (g < b ? 6 : 0);
  else if (max === g) h = (b - r) / d + 2;
  else h = (r - g) / d + 4;
  return [h * 60, s, l];
}

const hsl = (h: number, s: number, l: number) =>
  `hsl(${Math.round(((h % 360) + 360) % 360)} ${Math.round(s * 100)}% ${Math.round(l * 100)}%)`;

export function extractPalette(src: string): Promise<Palette | null> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => {
      try {
        const N = 32;
        const c = document.createElement("canvas");
        c.width = N;
        c.height = N;
        const ctx = c.getContext("2d", { willReadFrequently: true });
        if (!ctx) return resolve(null);
        ctx.drawImage(img, 0, 0, N, N);
        const data = ctx.getImageData(0, 0, N, N).data;
        const buckets = new Map<number, { w: number; h: number; s: number; l: number }>();
        for (let i = 0; i < data.length; i += 4) {
          const [h, s, l] = rgbToHsl(data[i], data[i + 1], data[i + 2]);
          if (l < 0.08 || l > 0.95) continue;
          const k = Math.floor(h / 24);
          const w = 0.15 + s * (1 - Math.abs(l - 0.5) * 1.4);
          const b = buckets.get(k) ?? { w: 0, h: 0, s: 0, l: 0 };
          b.w += w;
          b.h += h * w;
          b.s += s * w;
          b.l += l * w;
          buckets.set(k, b);
        }
        const sorted = [...buckets.values()].sort((a, b) => b.w - a.w);
        if (!sorted.length) return resolve(null);
        const pick = (b: { w: number; h: number; s: number; l: number }) => ({
          h: b.h / b.w,
          s: Math.min(0.9, Math.max(0.45, b.s / b.w + 0.15)),
          l: Math.min(0.66, Math.max(0.52, b.l / b.w)),
        });
        const a = pick(sorted[0]);
        const second = sorted.find((b) => Math.abs(b.h / b.w - a.h) > 30);
        const b = second ? pick(second) : { ...a, h: a.h + 40 };
        resolve({ primary: hsl(a.h, a.s, a.l), secondary: hsl(b.h, b.s, b.l) });
      } catch {
        resolve(null);
      }
    };
    img.onerror = () => resolve(null);
    img.src = src;
  });
}
