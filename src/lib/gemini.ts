import { invoke } from "./api";
import { languageLabel } from "./settings";

export interface Turn {
  role: "user" | "model";
  text: string;
}

interface GenResponse {
  candidates?: { content?: { parts?: { text?: string; thought?: boolean }[] }; finishReason?: string }[];
  promptFeedback?: { blockReason?: string };
}

export class AiError extends Error {
  constructor(
    public code: "NO_KEY" | "KEY_INVALID" | "RATE_LIMIT" | "MODEL_NOT_FOUND" | "BLOCKED" | "EMPTY" | "OTHER",
    message: string,
  ) {
    super(message);
  }
}

const MESSAGES: Record<string, string> = {
  NO_KEY: "Kunci Gemini belum diatur.",
  KEY_INVALID: "Kunci Gemini tidak valid. Periksa lagi di Pengaturan.",
  RATE_LIMIT: "Batas pemakaian gratis Gemini sedang penuh. Coba lagi sebentar lagi.",
  MODEL_NOT_FOUND: "Model AI tidak ditemukan.",
  BLOCKED: "Pertanyaan ini ditolak oleh filter keamanan Gemini.",
  EMPTY: "Gemini tidak memberi jawaban. Coba ulangi.",
};

function toError(e: unknown): AiError {
  const s = String(e instanceof Error ? e.message : e);
  for (const code of ["NO_KEY", "KEY_INVALID", "RATE_LIMIT", "MODEL_NOT_FOUND"] as const) {
    if (s.startsWith(code)) return new AiError(code, MESSAGES[code]);
  }
  return new AiError("OTHER", s);
}

let resolvedModel: string | null = null;

/** Pilih model "flash" terbaru yang tersedia untuk kunci ini. */
async function fallbackModel(): Promise<string | null> {
  try {
    const models = await invoke<string[]>("gemini_models");
    const flash = models
      .filter((m) => /^gemini-[\d.]+-flash$/.test(m) || m === "gemini-flash-latest")
      .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }));
    return flash[0] ?? models.find((m) => m.includes("flash")) ?? models[0] ?? null;
  } catch {
    return null;
  }
}

async function generate(model: string, body: unknown): Promise<string> {
  const run = async (m: string) => {
    const r = await invoke<GenResponse>("gemini_generate", { model: m, body });
    if (r.promptFeedback?.blockReason) throw new AiError("BLOCKED", MESSAGES.BLOCKED);
    const parts = r.candidates?.[0]?.content?.parts ?? [];
    const text = parts
      .filter((p) => !p.thought)
      .map((p) => p.text ?? "")
      .join("")
      .trim();
    if (!text) {
      if (r.candidates?.[0]?.finishReason === "SAFETY") throw new AiError("BLOCKED", MESSAGES.BLOCKED);
      throw new AiError("EMPTY", MESSAGES.EMPTY);
    }
    return text;
  };
  try {
    return await run(resolvedModel ?? model);
  } catch (e) {
    const err = e instanceof AiError ? e : toError(e);
    if (err.code === "MODEL_NOT_FOUND") {
      const alt = await fallbackModel();
      if (alt && alt !== (resolvedModel ?? model)) {
        resolvedModel = alt;
        try {
          return await run(alt);
        } catch (e2) {
          throw e2 instanceof AiError ? e2 : toError(e2);
        }
      }
    }
    throw err;
  }
}

export function resetModel() {
  resolvedModel = null;
}

export async function ask(history: Turn[], question: string, model: string, language: string): Promise<string> {
  const now = new Intl.DateTimeFormat("id-ID", { dateStyle: "full", timeStyle: "short" }).format(new Date());
  const body = {
    systemInstruction: {
      parts: [
        {
          text:
            `Kamu adalah asisten singkat di dalam aplikasi Poniku. Jawab dalam ${language} kecuali pengguna memakai bahasa lain. ` +
            `Jawaban harus ringkas, jelas, dan langsung ke inti (umumnya di bawah 120 kata). Boleh memakai daftar poin. ` +
            `Jangan memakai emoji. Waktu sekarang: ${now}.`,
        },
      ],
    },
    contents: [...history.slice(-8), { role: "user", text: question }].map((t) => ({
      role: t.role,
      parts: [{ text: t.text }],
    })),
    generationConfig: { temperature: 0.6, maxOutputTokens: 4096 },
  };
  return generate(model, body);
}

export interface Translation {
  source: string;
  text: string;
}

export async function translate(text: string, target: string, model: string): Promise<Translation> {
  const targetName = languageLabel(target);
  const body = {
    systemInstruction: {
      parts: [
        {
          text:
            "Kamu penerjemah profesional. Deteksi bahasa sumber, lalu terjemahkan dengan natural dan setia pada makna. " +
            `Bahasa tujuan: ${targetName}. Jika teks sudah dalam bahasa ${targetName}, terjemahkan ke bahasa Inggris. ` +
            'Balas HANYA JSON: {"source": "<nama bahasa sumber dalam bahasa Indonesia>", "text": "<hasil terjemahan>"}.',
        },
      ],
    },
    contents: [{ role: "user", parts: [{ text }] }],
    generationConfig: { temperature: 0.2, responseMimeType: "application/json", maxOutputTokens: 8192 },
  };
  const raw = await generate(model, body);
  try {
    const j = JSON.parse(raw.replace(/^```(?:json)?|```$/g, "").trim()) as Partial<Translation>;
    return { source: String(j.source ?? ""), text: String(j.text ?? "").trim() || raw };
  } catch {
    return { source: "", text: raw };
  }
}

export async function testKey(model: string): Promise<string> {
  resetModel();
  return generate(model, {
    contents: [{ role: "user", parts: [{ text: "Balas dengan satu kata: siap" }] }],
    generationConfig: { maxOutputTokens: 512 },
  });
}

export { toError };
