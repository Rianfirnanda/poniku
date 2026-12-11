// Rangkuman rekaman: hal penting dan daftar tugas, disimpan sebagai teks biasa
// di samping rekamannya supaya bisa dibaca tanpa Cilukba.

export interface Summary {
  points: string[];
  tasks: string[];
}

/** Rekaman yang teksnya lebih pendek dari ini tidak perlu dirangkum sendiri. */
export const MIN_CHARS = 200;

const lines = (v: unknown) =>
  (Array.isArray(v) ? v : [])
    .map((x) => String(x).replace(/^\s*[-•*]\s*/, "").trim())
    .filter(Boolean)
    .slice(0, 20);

/** Baca jawaban AI yang berupa JSON. Kosong bila jawabannya tidak bisa dipakai. */
export function parseAnswer(raw: string): Summary | null {
  try {
    const m = raw.match(/\{[\s\S]*\}/);
    const j = JSON.parse(m ? m[0] : raw) as { points?: unknown; tasks?: unknown };
    const s = { points: lines(j.points), tasks: lines(j.tasks) };
    return s.points.length || s.tasks.length ? s : null;
  } catch {
    return null;
  }
}

export function toText(s: Summary, english = false) {
  const part = (title: string, items: string[]) => (items.length ? `${title}\n${items.map((i) => `- ${i}`).join("\n")}` : "");
  return [part(english ? "Summary" : "Ringkasan", s.points), part(english ? "Tasks" : "Tugas", s.tasks)].filter(Boolean).join("\n\n") + "\n";
}

/** Kebalikan toText, untuk membuka rangkuman yang sudah tersimpan. */
export function fromText(text: string): Summary {
  const s: Summary = { points: [], tasks: [] };
  let into = s.points;
  for (const line of text.split(/\r?\n/)) {
    if (/^(tugas|tasks)\s*:?\s*$/i.test(line)) into = s.tasks;
    else if (/^(ringkasan|summary)\s*:?\s*$/i.test(line)) into = s.points;
    else if (line.startsWith("- ")) into.push(line.slice(2).trim());
  }
  return s;
}
