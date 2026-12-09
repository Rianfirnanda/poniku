// Bunyi lonceng lembut dengan Web Audio (tanpa file suara).
let ctx: AudioContext | null = null;

export function chime(kind: "soft" | "done" = "soft") {
  try {
    ctx ??= new AudioContext();
    const now = ctx.currentTime;
    const notes = kind === "done" ? [880, 1174.66, 1567.98] : [659.25, 987.77];
    notes.forEach((f, i) => {
      const o = ctx!.createOscillator();
      const g = ctx!.createGain();
      o.type = "sine";
      o.frequency.value = f;
      const t = now + i * 0.16;
      g.gain.setValueAtTime(0, t);
      g.gain.linearRampToValueAtTime(0.16, t + 0.02);
      g.gain.exponentialRampToValueAtTime(0.0001, t + 1.1);
      o.connect(g).connect(ctx!.destination);
      o.start(t);
      o.stop(t + 1.2);
    });
  } catch {
    /* audio tidak tersedia */
  }
}
