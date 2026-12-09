<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fade } from "svelte/transition";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import Languages from "@lucide/svelte/icons/languages";
  import CornerDownLeft from "@lucide/svelte/icons/corner-down-left";
  import Copy from "@lucide/svelte/icons/copy";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import KeyRound from "@lucide/svelte/icons/key-round";
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import Calculator from "@lucide/svelte/icons/calculator";
  import ArrowRightLeft from "@lucide/svelte/icons/arrow-right-left";
  import ClipboardList from "@lucide/svelte/icons/clipboard-list";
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

<div class="ask">
  <div class="modes">
    <div class="pills" role="tablist">
      <button role="tab" class:on={askState.mode === "ask"} aria-selected={askState.mode === "ask"} onclick={() => setMode("ask")}>
        <Sparkles size={12} strokeWidth={2.2} /> Tanya
      </button>
      <button
        role="tab"
        class:on={askState.mode === "translate"}
        aria-selected={askState.mode === "translate"}
        onclick={() => setMode("translate")}
      >
        <Languages size={12} strokeWidth={2.2} /> Terjemah
      </button>
    </div>
    {#if askState.mode === "translate"}
      <label class="target">
        <span>ke</span>
        <select value={store.settings.translateTarget} onchange={(e) => setTarget(e.currentTarget.value)}>
          {#each LANGUAGES as l (l.code)}<option value={l.code}>{l.label}</option>{/each}
        </select>
      </label>
    {:else}
      {#if askKeys}<span class="hint">{askKeys} dari mana saja</span>{/if}
    {/if}
  </div>

  <div class="box" class:busy={askState.busy}>
    <span class="lead">
      {#if askState.mode === "translate"}<Languages size={16} strokeWidth={2} />{:else}<Sparkles size={16} strokeWidth={2} />{/if}
    </span>
    <textarea
      bind:this={input}
      bind:value={askState.text}
      rows="1"
      spellcheck="false"
      placeholder={askState.mode === "translate" ? "Tulis atau tempel teks untuk diterjemahkan" : "Tanya apa saja, atau ketik 25*4+10 dan 100 usd ke idr"}
      onkeydown={onKeydown}
    ></textarea>
    {#if askState.mode === "translate"}
      <button class="icon-btn" title="Tempel dari clipboard" onclick={paste}><ClipboardList size={15} strokeWidth={2} /></button>
    {/if}
    <span class="enter" class:ready={!!q}><CornerDownLeft size={13} strokeWidth={2.2} /></span>
  </div>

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
          <div class="qvalue loading">Mengambil kurs…</div>
        {/if}
      </div>
      {#if quick.value}
        <button class="btn" onclick={() => copyWithToast(quick!.value, "Hasil disalin")}><Copy size={12} strokeWidth={2.2} /> Salin</button>
      {/if}
    </div>
  {/if}

  {#if askState.error}
    <div class="alert" in:fade={{ duration: 150 }}>
      <CircleAlert size={15} strokeWidth={2.2} />
      <span>{askState.error.message}</span>
      {#if askState.error.code === "NO_KEY" || askState.error.code === "KEY_INVALID"}
        <button class="btn primary" onclick={() => openSettings("ai")}>Atur kunci</button>
      {/if}
    </div>
  {/if}

  {#if askState.mode === "ask"}
    {#if askState.turns.length || askState.busy}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="thread scroll" bind:this={thread} onclick={onAnswerClick}>
        {#each askState.turns as t, i (i)}
          {#if t.role === "user"}
            <div class="q">{t.text}</div>
          {:else}
            <div class="a md">{@html renderMarkdown(t.text)}</div>
          {/if}
        {/each}
        {#if askState.busy}
          <div class="thinking" aria-label="Sedang menjawab"><i></i><i></i><i></i></div>
        {/if}
      </div>
      <div class="foot">
        <span class="src">Jawaban dari Google Gemini</span>
        <div class="foot-actions">
          {#if lastAnswer}
            <button class="btn" onclick={() => copyWithToast(lastAnswer, "Jawaban disalin")}><Copy size={12} strokeWidth={2.2} /> Salin</button>
          {/if}
          <button class="btn" onclick={reset}><RotateCcw size={12} strokeWidth={2.2} /> Baru</button>
        </div>
      </div>
    {:else if !hasKey && !quick}
      <div class="setup">
        <span class="setup-icon"><KeyRound size={18} strokeWidth={2} /></span>
        <div>
          <div class="setup-title">Hubungkan Gemini untuk mulai bertanya</div>
          <div class="setup-sub">Kuncinya gratis dari Google AI Studio dan disimpan terenkripsi di laptop ini. Kalkulator dan kurs tetap bisa dipakai tanpa kunci.</div>
        </div>
        <button class="btn primary" onclick={() => openSettings("ai")}>Atur kunci</button>
      </div>
    {/if}
  {:else if askState.busy}
    <div class="thinking solo"><i></i><i></i><i></i></div>
  {:else if askState.result}
    <div class="result" in:fade={{ duration: 160 }}>
      <div class="rhead">
        <span>{askState.result.source ? `Dari ${askState.result.source}` : "Terjemahan"}</span>
        <button class="btn" onclick={() => copyWithToast(askState.result!.text, "Terjemahan disalin")}><Copy size={12} strokeWidth={2.2} /> Salin</button>
      </div>
      <div class="rtext scroll">{askState.result.text}</div>
    </div>
  {/if}
</div>

<style>
  .ask {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .modes {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .pills {
    display: flex;
    gap: 4px;
  }
  .pills button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 10px;
    border-radius: 12px;
    font-size: 12px;
    font-weight: 550;
    color: var(--text-2);
    transition:
      background 0.15s,
      color 0.15s;
  }
  .pills button:hover {
    color: var(--text);
    background: var(--fill-3);
  }
  .pills button.on {
    color: var(--accent-ink);
    background: var(--accent);
  }
  .hint {
    font-size: 11px;
    color: var(--text-3);
  }
  .target {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--text-2);
  }
  select {
    height: 24px;
    padding: 0 8px;
    border-radius: 6px;
    background: var(--fill);
    border: none;
    outline: none;
    color: var(--text);
    font-size: 12px;
  }
  select option {
    background: #2c2c2e;
  }

  .box {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 9px 10px 9px 12px;
    border-radius: 12px;
    background: var(--field);
    border: 1px solid var(--hair);
    transition:
      border-color 0.15s,
      box-shadow 0.2s;
  }
  .box:focus-within {
    border-color: color-mix(in srgb, var(--accent) 65%, transparent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 24%, transparent);
  }
  .lead {
    display: grid;
    place-items: center;
    height: 22px;
    color: var(--accent);
  }
  .box.busy .lead {
    animation: pulse 1.2s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }
  textarea {
    flex: 1;
    min-height: 22px;
    max-height: 96px;
    resize: none;
    background: transparent;
    border: none;
    outline: none;
    font-size: 14px;
    line-height: 22px;
    color: var(--text);
  }
  textarea::placeholder {
    color: var(--text-3);
  }
  .box .icon-btn {
    width: 24px;
    height: 24px;
    margin-top: -1px;
  }
  .enter {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    color: var(--text-3);
    background: var(--fill-3);
    transition: all 0.2s;
  }
  .enter.ready {
    color: var(--accent-ink);
    background: var(--accent);
  }

  .quick {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--accent) 12%, transparent);
    border: 0.5px solid color-mix(in srgb, var(--accent) 30%, transparent);
  }
  .qicon {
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
    font-size: 11.5px;
    color: var(--text-2);
  }
  .qvalue {
    font-size: 19px;
    font-weight: 650;
    letter-spacing: -0.02em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .qvalue.loading {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-3);
  }
  .qerr {
    font-size: 12.5px;
    color: var(--orange);
  }

  .alert {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 9px 10px 9px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--orange) 12%, transparent);
    color: var(--orange);
    font-size: 12.5px;
  }
  .alert span {
    flex: 1;
    color: var(--text);
  }

  .thread {
    max-height: 290px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 2px 4px 2px 2px;
  }
  .q {
    align-self: flex-end;
    max-width: 80%;
    padding: 6px 11px;
    border-radius: 14px 14px 4px 14px;
    background: var(--accent);
    color: var(--accent-ink);
    font-size: 13px;
    white-space: pre-wrap;
  }
  .a {
    font-size: 13.5px;
    line-height: 1.55;
    color: var(--text);
    user-select: text;
  }
  .md :global(p) {
    margin: 0 0 6px;
  }
  .md :global(p.h) {
    font-weight: 650;
    margin-top: 4px;
  }
  .md :global(ul),
  .md :global(ol) {
    margin: 0 0 6px 18px;
  }
  .md :global(li) {
    margin: 2px 0;
  }
  .md :global(code) {
    font-family: "Cascadia Code", Consolas, monospace;
    font-size: 12px;
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--fill-2);
  }
  .md :global(pre) {
    margin: 4px 0 8px;
    padding: 9px 11px;
    border-radius: 9px;
    background: var(--field);
    overflow-x: auto;
  }
  .md :global(pre code) {
    padding: 0;
    background: none;
  }
  .md :global(a) {
    color: var(--accent);
    text-decoration: none;
  }

  .thinking {
    display: flex;
    gap: 5px;
    padding: 6px 2px;
  }
  .thinking.solo {
    justify-content: center;
    padding: 14px;
  }
  .thinking i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--text-2);
    animation: dot 1.2s ease-in-out infinite;
  }
  .thinking i:nth-child(2) {
    animation-delay: 0.15s;
  }
  .thinking i:nth-child(3) {
    animation-delay: 0.3s;
  }
  @keyframes dot {
    0%,
    80%,
    100% {
      opacity: 0.25;
      transform: translateY(0);
    }
    40% {
      opacity: 1;
      transform: translateY(-3px);
    }
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .src {
    font-size: 11px;
    color: var(--text-3);
  }
  .foot-actions {
    display: flex;
    gap: 6px;
  }

  .setup {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    border-radius: 12px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
  }
  .setup-icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent);
  }
  .setup-title {
    font-weight: 600;
    font-size: 13px;
  }
  .setup-sub {
    font-size: 12px;
    color: var(--text-2);
    margin-top: 1px;
  }

  .result {
    padding: 12px;
    border-radius: 12px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
  }
  .rhead {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11.5px;
    color: var(--text-2);
    margin-bottom: 6px;
  }
  .rtext {
    max-height: 220px;
    font-size: 14px;
    line-height: 1.55;
    white-space: pre-wrap;
    user-select: text;
  }
</style>
