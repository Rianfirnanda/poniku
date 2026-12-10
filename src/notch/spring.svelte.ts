// Pegas fisika sederhana: percepatan = -k (x - target) - d v.
// Semua pegas dijalankan oleh satu putaran requestAnimationFrame yang berhenti sendiri saat diam.

const active = new Set<Phys>();
let raf = 0;
let last = 0;

function loop(now: number) {
  const dt = Math.min(0.05, (now - last) / 1000 || 1 / 60);
  last = now;
  for (const s of active) {
    if (s.step(dt)) active.delete(s);
  }
  raf = active.size ? requestAnimationFrame(loop) : 0;
}

function wake(s: Phys) {
  active.add(s);
  if (!raf) {
    last = performance.now();
    raf = requestAnimationFrame(loop);
  }
}

export class Phys {
  x = $state(0);
  v = 0;
  #t = 0;
  k: number;
  d: number;
  eps: number;

  constructor(x: number, k: number, d: number, eps = 0.01) {
    this.x = x;
    this.#t = x;
    this.k = k;
    this.d = d;
    this.eps = eps;
  }

  get target() {
    return this.#t;
  }

  set target(t: number) {
    if (t === this.#t) return;
    this.#t = t;
    wake(this);
  }

  /** Lompat langsung tanpa animasi. */
  snap(t: number) {
    this.#t = t;
    this.x = t;
    this.v = 0;
    active.delete(this);
  }

  /** Satu langkah; true bila sudah diam. */
  step(dt: number) {
    const n = Math.max(1, Math.ceil(dt * 240));
    const h = dt / n;
    let x = this.x;
    let v = this.v;
    for (let i = 0; i < n; i++) {
      const a = -this.k * (x - this.#t) - this.d * v;
      v += a * h;
      x += v * h;
    }
    if (Math.abs(x - this.#t) < this.eps && Math.abs(v) < this.eps * 10) {
      this.x = this.#t;
      this.v = 0;
      return true;
    }
    this.x = x;
    this.v = v;
    return false;
  }
}
