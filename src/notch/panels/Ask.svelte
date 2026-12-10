<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import Languages from "@lucide/svelte/icons/languages";
  import Copy from "@lucide/svelte/icons/copy";
  import KeyRound from "@lucide/svelte/icons/key-round";
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import Calculator from "@lucide/svelte/icons/calculator";
  import ArrowRightLeft from "@lucide/svelte/icons/arrow-right-left";
  import ClipboardList from "@lucide/svelte/icons/clipboard-list";
  import X from "@lucide/svelte/icons/x";
  import { hotkeyLabel, invoke, openSettings, openUrl } from "../../lib/api";
  import { evaluate, formatNumber, looksLikeMath, parseCurrency } from "../../lib/calc";
  import { convert, formatMoney } from "../../lib/currency";
  import { ask, translate, AiError, type Turn } from "../../lib/gemini";
  import { renderMarkdown } from "../../lib/markdown";
  import { LANGUAGES, saveSettings } from "../../lib/settings";
  import { store } from "../state.svelte";
  import { copyWithToast } from "../actions";
  import { askState } from "./askState.svelte";

  let input: HTMLTextAreaElement | undefined = $state();
  let thread: HTMLDivElement | undefined = $state();
  let hasKey = $state(true);
  let askKeys = $state("");

  onMount(() => {
    invoke<{ set: boolean }>("api_key_status").then((s) => (hasKey = s.set)).catch(() => {});
    hotkeyLabel("ask").then((k) => (askKeys = k));
    const focus = () => input?.focus();
    window.addEventListener("poniku:focus-ask", focus);
    if (store.keyboard) tick().then(focus);
    return () => window.removeEventListener("poniku:focus-ask", focus);
  });

  // Hitung langsung saat mengetik (Spotlight-style).
  const q = $derived(askState.text.trim());
  const mathResult = $derived(askState.mode === "ask" && looksLikeMath(q) ? evaluate(q.replace(/=\s*$/, "")) : null);
  const currencyQuery = $derived(askState.mode === "ask" ? parseCurrency(q) : null);

  let money = $state<{ key: string; value: string; error?: string } | null>(null);
  let moneyTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const cq = currencyQuery;
    clearTimeout(moneyTimer);
    if (!cq) {
      money = null;
      return;
    }
    const key = `${cq.amount}${cq.from}${cq.to}`;
    moneyTimer = setTimeout(async () => {
      try {
        const v = await convert(cq);
        if (currencyQuery && `${currencyQuery.amount}${currencyQuery.from}${currencyQuery.to}` === key)
          money = { key, value: formatMoney(v, cq.to) };
      } catch (e) {
        money = { key, value: "", error: e instanceof Error ? e.message : "Kurs tidak tersedia" };
      }
    }, 250);
  });

  const quick = $derived(
    currencyQuery
      ? { kind: "money" as const, label: `${formatMoney(currencyQuery.amount, currencyQuery.from)} ke ${currencyQuery.to}`, value: money?.value ?? "", error: money?.error }
      : mathResult !== null
        ? { kind: "math" as const, label: "Hasil hitung", value: formatNumber(mathResult), error: undefined }
        : null,
  );

  function autosize() {
    if (!input) return;
    input.style.height = "auto";
    input.style.height = Math.min(input.scrollHeight, 96) + "px";
  }
  $effect(() => {
    void askState.text;
    tick().then(autosize);
  });

  async function submit() {
    if (askState.busy) return;
    if (quick?.value) {
      copyWithToast(quick.value.replace(/^=\s*/, ""), "Hasil disalin");
      return;
    }
    if (!q) return;
    askState.error = null;
    if (askState.mode === "translate") return doTranslate();

    const question = q;
    askState.text = "";
    askState.turns = [...askState.turns, { role: "user", text: question }];
    askState.busy = true;
    await scrollEnd();
    try {
      const prior: Turn[] = askState.turns.slice(0, -1);
      const answer = await ask(prior, question, store.settings.aiModel, store.settings.aiLanguage);
      askState.turns = [...askState.turns, { role: "model", text: answer }];
      hasKey = true;
    } catch (e) {
      const err = e instanceof AiError ? e : new AiError("OTHER", String(e));
      askState.error = err;
      if (err.code === "NO_KEY") hasKey = false;
      // Kembalikan pertanyaan agar tidak perlu diketik ulang.
      askState.turns = askState.turns.slice(0, -1);
      askState.text = question;
    } finally {
      askState.busy = false;
      await scrollEnd();
    }
  }

  async function doTranslate() {
    askState.busy = true;
    askState.result = null;
    try {
      askState.result = await translate(q, store.settings.translateTarget, store.settings.aiModel);
      hasKey = true;
    } catch (e) {
      const err = e instanceof AiError ? e : new AiError("OTHER", String(e));
      askState.error = err;
      if (err.code === "NO_KEY") hasKey = false;
    } finally {
      askState.busy = false;
    }
  }

  async function scrollEnd() {
    await tick();
    thread?.scrollTo({ top: thread.scrollHeight, behavior: "smooth" });
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) {
      e.preventDefault();
      submit();
    }
  }

  async function paste() {
    const t = await invoke<string | null>("read_clipboard").catch(() => null);
    if (t) {
      askState.text = t;
      input?.focus();
    }
  }

  function setTarget(code: string) {
    store.settings.translateTarget = code;
    saveSettings(store.settings).catch(() => {});
    if (askState.result && q) doTranslate();
  }

  function setMode(mode: "ask" | "translate") {
    askState.mode = mode;
    askState.error = null;
    input?.focus();
  }

  function reset() {
    askState.turns = [];
    askState.result = null;
    askState.error = null;
    askState.text = "";
    input?.focus();
  }

  function onAnswerClick(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest("a[data-url]");
    if (a) {
      e.preventDefault();
      openUrl(a.getAttribute("data-url")!).catch(() => {});
    }
  }

  const lastAnswer = $derived([...askState.turns].reverse().find((t) => t.role === "model")?.text ?? "");
</script>

<div class="ask" class:busy={askState.busy}>
  <div class="row">
    <span class="lead" class:spin={askState.busy}>
      {#if askState.busy}
        <svg viewBox="0 0 20 20" width="18" height="18" aria-hidden="true">
          {#each [0, 1, 2, 3, 4, 5] as k (k)}
            <ellipse cx="10" cy="4.2" rx="1.7" ry="3.2" transform="rotate({k * 60} 10 10)" style:opacity={0.35 + k * 0.13} />
          {/each}
        </svg>
      {:else if askState.mode === "translate"}
        <Languages size={17} strokeWidth={2} />
      {:else}
        <Sparkles size={17} strokeWidth={2} />
      {/if}
    </span>
    <textarea
      bind:this={input}
      bind:value={askState.text}
      rows="1"
      spellcheck="false"
      placeholder={askState.busy
        ? "Sedang berpikir..."
        : askState.mode === "translate"
          ? "Tulis atau tempel teks untuk diterjemahkan"
          : "Tanya, hitung, atau ubah kurs"}
      onkeydown={onKeydown}
    ></textarea>
    {#if askState.mode === "translate"}
      <select class="lang" title="Terjemahkan ke" value={store.settings.translateTarget} onchange={(e) => setTarget(e.currentTarget.value)}>
        {#each LANGUAGES as l (l.code)}<option value={l.code}>{l.label}</option>{/each}
      </select>
      <button class="rbtn" title="Tempel dari clipboard" onclick={paste}><ClipboardList size={15} strokeWidth={2} /></button>
    {:else if askKeys && !q}
      <span class="hint">{askKeys}</span>
    {/if}
    <button
      class="rbtn"
      class:on={askState.mode === "translate"}
      title={askState.mode === "translate" ? "Kembali ke Tanya" : "Terjemahkan"}
      aria-pressed={askState.mode === "translate"}
      onclick={() => setMode(askState.mode === "translate" ? "ask" : "translate")}
    >
      <Languages size={15} strokeWidth={2} />
    </button>
    <button class="rbtn" title="Tutup Tanya" onclick={() => (store.panel = "music")}><X size={15} strokeWidth={2.2} /></button>
  </div>

  {#if quick || askState.error || askState.busy || askState.turns.length || askState.result || (!hasKey && askState.mode === "ask")}
    <div class="sep"></div>
  {/if}

  <div class="body">
    {#if quick}
      <div class="quick" in:fade={{ duration: 150 }}>
        <span class="qicon">
          {#if quick.kind === "money"}<ArrowRightLeft size={14} strokeWidth={2.2} />{:else}<Calculator size={14} strokeWidth={2.2} />{/if}
        </span>
        <div class="qtext">
          <div class="qlabel">{quick.label}</div>
          {#if quick.error}
            <div class="qerr">{quick.error}</div>
          {:else if quick.value}
            <div class="qvalue tnum">{quick.value}</div>
          {:else}
            <div class="qvalue loading">Mengambil kurs...</div>
          {/if}
        </div>
        {#if quick.value}
          <button class="pill" onclick={() => copyWithToast(quick!.value, "Hasil disalin")}><Copy size={12} strokeWidth={2.2} /> Salin</button>
        {/if}
      </div>
    {/if}

    {#if askState.error}
      <div class="alert" in:fade={{ duration: 150 }}>
        <CircleAlert size={15} strokeWidth={2.2} />
        <span>{askState.error.message}</span>
        {#if askState.error.code === "NO_KEY" || askState.error.code === "KEY_INVALID"}
          <button class="pill primary" onclick={() => openSettings("ai")}>Atur kunci</button>
        {/if}
      </div>
    {/if}

    {#if askState.mode === "ask"}
      {#if askState.turns.length || askState.busy}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="thread scroll" bind:this={thread} onclick={onAnswerClick}>
          {#each askState.turns as t, i (i)}
            {#if t.role === "user"}
              <div class="q" in:fly={{ y: 8, duration: 300 }}>{t.text}</div>
            {:else}
              <div class="a md" in:fade={{ duration: 400 }}>{@html renderMarkdown(t.text)}</div>
            {/if}
          {/each}
        </div>
        {#if !askState.busy}
          <div class="foot">
            <span class="src">Gemini · Enter untuk bertanya lanjut</span>
            <div class="foot-actions">
              {#if lastAnswer}
                <button class="pill" onclick={() => copyWithToast(lastAnswer, "Jawaban disalin")}>Salin</button>
              {/if}
              <button class="pill" onclick={reset}>Obrolan baru</button>
            </div>
          </div>
        {/if}
      {:else if !hasKey && !quick}
        <div class="setup">
          <span class="setup-icon"><KeyRound size={17} strokeWidth={2} /></span>
          <div class="setup-text">
            <div class="setup-title">Hubungkan Gemini untuk mulai bertanya</div>
            <div class="setup-sub">Kuncinya gratis dari Google AI Studio. Kalkulator dan kurs tetap bisa dipakai tanpa kunci.</div>
          </div>
          <button class="pill primary" onclick={() => openSettings("ai")}>Atur kunci</button>
        </div>
      {/if}
    {:else if askState.result}
      <div class="result" in:fade={{ duration: 160 }}>
        <div class="rtext scroll">{askState.result.text}</div>
        <div class="foot">
          <span class="src">{askState.result.source ? `Dari ${askState.result.source}` : "Terjemahan"}</span>
          <button class="pill" onclick={() => copyWithToast(askState.result!.text, "Terjemahan disalin")}>Salin</button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .ask {
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 52px;
    padding: 0 12px 0 20px;
  }
  .lead {
    flex: none;
    display: grid;
    place-items: center;
    width: 20px;
    color: #fff;
  }
  .lead svg {
    fill: #fff;
  }
  .lead.spin svg {
    animation: spin 1.1s steps(6) infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  textarea {
    flex: 1;
    min-width: 0;
    resize: none;
    border: 0;
    outline: 0;
    background: transparent;
    padding: 15px 4px;
    font-size: 14.5px;
    line-height: 1.5;
    color: #fff;
    max-height: 96px;
  }
  textarea::placeholder {
    color: rgba(255, 255, 255, 0.4);
  }
  .busy textarea::placeholder {
    animation: breathe 1.6s ease-in-out infinite;
  }
  @keyframes breathe {
    50% {
      color: rgba(255, 255, 255, 0.2);
    }
  }
  .hint {
    flex: none;
    margin-right: 4px;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.3);
    white-space: nowrap;
  }
  .lang {
    flex: none;
    height: 26px;
    max-width: 120px;
    padding: 0 8px;
    border: 0;
    border-radius: 13px;
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
    font-size: 12px;
    outline: none;
  }
  .lang option {
    background: #1c1c1e;
  }
  .rbtn {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 15px;
    color: rgba(255, 255, 255, 0.7);
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.25s var(--spring);
  }
  .rbtn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
  }
  .rbtn:active {
    transform: scale(0.88);
  }
  .rbtn.on {
    background: rgba(255, 255, 255, 0.14);
    color: #fff;
  }

  .sep {
    height: 1px;
    margin: 0 20px;
    background: rgba(255, 255, 255, 0.1);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 0 20px;
  }
  .body:not(:empty) {
    padding-top: 12px;
    padding-bottom: 14px;
  }

  .thread {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: 330px;
    overflow-y: auto;
    padding-right: 2px;
  }
  .q {
    align-self: flex-end;
    max-width: 80%;
    padding: 7px 14px;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
    font-size: 13.5px;
    line-height: 1.4;
    white-space: pre-wrap;
  }
  .a {
    font-size: 13.5px;
    line-height: 1.6;
    color: rgba(255, 255, 255, 0.94);
    user-select: text;
  }
  .a :global(p) {
    margin: 0 0 8px;
  }
  .a :global(p:last-child) {
    margin-bottom: 0;
  }
  .a :global(ul),
  .a :global(ol) {
    margin: 0 0 8px 18px;
  }
  .a :global(code) {
    padding: 1px 5px;
    border-radius: 5px;
    background: rgba(255, 255, 255, 0.1);
    font-size: 12.5px;
  }
  .a :global(pre) {
    margin: 0 0 8px;
    padding: 10px 12px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.07);
    overflow-x: auto;
  }
  .a :global(pre code) {
    padding: 0;
    background: none;
  }
  .a :global(a) {
    color: #64b5ff;
    text-decoration: none;
  }
  .a :global(strong) {
    color: #fff;
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .src {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.38);
  }
  .foot-actions {
    display: flex;
    gap: 6px;
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding: 0 12px;
    border-radius: 13px;
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    transition:
      background 0.15s,
      transform 0.25s var(--spring);
  }
  .pill:hover {
    background: rgba(255, 255, 255, 0.2);
  }
  .pill:active {
    transform: scale(0.94);
  }
  .pill.primary {
    background: var(--accent);
    color: var(--accent-ink);
  }

  .quick {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.07);
  }
  .qicon {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 9px;
    background: var(--accent);
    color: var(--accent-ink);
  }
  .qtext {
    flex: 1;
    min-width: 0;
  }
  .qlabel {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.5);
  }
  .qvalue {
    font-size: 19px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: #fff;
  }
  .qvalue.loading {
    font-size: 13px;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.5);
  }
  .qerr {
    font-size: 12.5px;
    color: var(--orange);
  }

  .alert {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 9px 12px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--red) 16%, transparent);
    color: #ffb4ae;
    font-size: 12.5px;
  }
  .alert span {
    flex: 1;
  }

  .setup {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .setup-icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: rgba(255, 255, 255, 0.08);
    color: #fff;
  }
  .setup-text {
    flex: 1;
    min-width: 0;
  }
  .setup-title {
    font-size: 13px;
    font-weight: 650;
    color: #fff;
  }
  .setup-sub {
    margin-top: 1px;
    font-size: 11.5px;
    line-height: 1.4;
    color: rgba(255, 255, 255, 0.5);
  }

  .result {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .rtext {
    max-height: 260px;
    overflow-y: auto;
    font-size: 14px;
    line-height: 1.6;
    color: #fff;
    white-space: pre-wrap;
    user-select: text;
  }
</style>
