import type { AiError, Translation, Turn } from "../../lib/gemini";

/** Status kotak Tanya disimpan di luar komponen agar tidak hilang saat pindah tab. */
class AskState {
  mode = $state<"ask" | "translate">("ask");
  text = $state("");
  turns = $state<Turn[]>([]);
  busy = $state(false);
  error = $state<AiError | null>(null);
  result = $state<Translation | null>(null);
  /** Teks baru diambil dari layar: langsung terjemahkan. */
  autoTranslate = $state(false);
}

export const askState = new AskState();
