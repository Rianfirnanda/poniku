<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import { onMount, tick, untrack } from "svelte";
  import { fade, fly } from "svelte/transition";
  import Square from "@lucide/svelte/icons/square";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import Languages from "@lucide/svelte/icons/languages";
  import Copy from "@lucide/svelte/icons/copy";
  import KeyRound from "@lucide/svelte/icons/key-round";
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import Calculator from "@lucide/svelte/icons/calculator";
  import ArrowRightLeft from "@lucide/svelte/icons/arrow-right-left";
  import ClipboardList from "@lucide/svelte/icons/clipboard-list";
  import X from "@lucide/svelte/icons/x";
  import Bell from "@lucide/svelte/icons/bell";
  import ScanText from "@lucide/svelte/icons/scan-text";
  import { asksReminder, parseReminder } from "../../lib/remind";
  import { whenLabel } from "../../lib/format";
  import { hotkeyLabel, invoke, openSettings, openUrl } from "../../lib/api";
  import { evaluate, formatNumber, looksLikeMath, parseCurrency } from "../../lib/calc";
  import { convert, formatMoney } from "../../lib/currency";
  import { ask, translate, cancelCli, loginCli, AiError, PROVIDER_LABEL, type Turn } from "../../lib/gemini";
  import { renderMarkdown } from "../../lib/markdown";
  import { LANGUAGES, saveSettings } from "../../lib/settings";
  import { store, react, addTodo, showToast } from "../state.svelte";
  import { copyWithToast, startOcr } from "../actions";
  import { askState } from "./askState.svelte";

  let input: HTMLTextAreaElement | undefined = $state();
  let thread: HTMLDivElement | undefined = $state();
  let keySet = $state(true);
  let cancelled = false;
  function stop() {
    cancelled = true;
    cancelCli();
  }
  // Kunci hanya dibutuhkan untuk Gemini; Claude Code dan Codex memakai langganan di laptop.
  const hasKey = $derived(store.settings.aiProvider !== "gemini" || keySet);
  const providerName = $derived(PROVIDER_LABEL[store.settings.aiProvider]);
  let askKeys = $state("");

  onMount(() => {
    invoke<{ set: boolean }>("api_key_status").then((s) => (keySet = s.set)).catch(() => {});
    hotkeyLabel("ask").then((k) => (askKeys = k));
    const focus = () => input?.focus();
    window.addEventListener("cilukba:focus-ask", focus);
    if (store.keyboard) tick().then(focus);
    return () => window.removeEventListener("cilukba:focus-ask", focus);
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
        money = { key, value: "", error: e instanceof Error ? e.message : tr("Kurs tidak tersedia") };
      }
    }, 250);
  });

  // "ingatkan jam 3 kirim laporan" dipasang langsung, tanpa bertanya ke AI.
  const reminder = $derived(askState.mode === "ask" && asksReminder(q) ? parseReminder(q) : null);

  function setReminder() {
    const todo = addTodo(q);
    if (!todo?.at) return;
    askState.text = "";
    showToast({ icon: "bell", title: tr("Pengingat dipasang"), body: `${whenLabel(todo.at)} · ${todo.text}`, tone: "green" }, 2600);
  }

  const quick = $derived(
    reminder
      ? { kind: "remind" as const, label: tr("Diingatkan {when}", { when: whenLabel(reminder.at) }), value: reminder.text || tr("Pengingat"), error: undefined }
      : currencyQuery
      ? { kind: "money" as const, label: tr("{a} ke {b}", { a: formatMoney(currencyQuery.amount, currencyQuery.from), b: currencyQuery.to }), value: money?.value ?? "", error: money?.error }
      : mathResult !== null
        ? { kind: "math" as const, label: tr("Hasil hitung"), value: formatNumber(mathResult), error: undefined }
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
    if (quick?.kind === "remind") return setReminder();
    if (quick?.value) {
      copyWithToast(quick.value.replace(/^=\s*/, ""), tr("Hasil disalin"));
      return;
    }
    if (!q) return;
    askState.error = null;
    if (askState.mode === "translate") return doTranslate();

    const question = q;
    askState.text = "";
    askState.turns = [...askState.turns, { role: "user", text: question }];
    askState.busy = true;
    cancelled = false;
    await scrollEnd();
    try {
      const prior: Turn[] = askState.turns.slice(0, -1);
      const answer = await ask(prior, question, store.settings);
      askState.turns = [...askState.turns, { role: "model", text: answer }];
      react("happy", 1200);
      if (store.settings.aiProvider === "gemini") keySet = true;
    } catch (e) {
      const err = e instanceof AiError ? e : new AiError("OTHER", String(e));
      if (!cancelled) {
        askState.error = err;
        react("confused", 2600);
      }
      if (err.code === "NO_KEY") keySet = false;
      // Kembalikan pertanyaan agar tidak perlu diketik ulang.
      askState.turns = askState.turns.slice(0, -1);
      askState.text = question;
    } finally {
      askState.busy = false;
      await scrollEnd();
    }
  }

  $effect(() => {
    if (!askState.autoTranslate || askState.busy) return;
    askState.autoTranslate = false;
    untrack(submit);
  });

  async function doTranslate() {
    askState.busy = true;
    cancelled = false;
    askState.result = null;
    try {
      askState.result = await translate(q, store.settings.translateTarget, store.settings);
      if (store.settings.aiProvider === "gemini") keySet = true;
    } catch (e) {
      const err = e instanceof AiError ? e : new AiError("OTHER", String(e));
      if (!cancelled) {
        askState.error = err;
        react("confused", 2600);
      }
      if (err.code === "NO_KEY") keySet = false;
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
        ? tr("{name} sedang berpikir...", { name: providerName })
        : askState.mode === "translate"
          ? tr("Tulis atau tempel teks untuk diterjemahkan")
          : tr("Tanya, hitung, atau ubah kurs")}
      onkeydown={onKeydown}
    ></textarea>
    {#if askState.mode === "translate"}
      <select class="lang" title={tr("Terjemahkan ke")} value={store.settings.translateTarget} onchange={(e) => setTarget(e.currentTarget.value)}>
        {#each LANGUAGES as l (l.code)}<option value={l.code}>{tr(l.label)}</option>{/each}
      </select>
      <button class="rbtn" title={tr("Terjemahkan teks di layar")} onclick={() => startOcr("translate")}><ScanText size={15} strokeWidth={2} /></button>
      <button class="rbtn" title={tr("Tempel dari clipboard")} onclick={paste}><ClipboardList size={15} strokeWidth={2} /></button>
    {:else if askKeys && !q}
      <span class="hint">{askKeys.replace("Spasi", tr("Spasi"))}</span>
    {/if}
    {#if askState.busy && store.settings.aiProvider !== "gemini"}
      <button class="rbtn" title={tr("Hentikan jawaban")} onclick={stop}><Square size={12} strokeWidth={2.4} fill="currentColor" /></button>
    {/if}
    <button
      class="rbtn"
      class:on={askState.mode === "translate"}
      title={askState.mode === "translate" ? tr("Kembali ke Tanya") : tr("Terjemahkan")}
      aria-pressed={askState.mode === "translate"}
      onclick={() => setMode(askState.mode === "translate" ? "ask" : "translate")}
    >
      <Languages size={15} strokeWidth={2} />
    </button>
    <button class="rbtn" title={tr("Tutup Tanya")} onclick={() => (store.panel = "music")}><X size={15} strokeWidth={2.2} /></button>
  </div>

  {#if quick || askState.error || askState.busy || askState.turns.length || askState.result || (!hasKey && askState.mode === "ask")}
    <div class="sep"></div>
  {/if}

  <div class="body">
    {#if quick}
      <div class="quick" in:fade={{ duration: 150 }}>
        <span class="qicon">
          {#if quick.kind === "remind"}<Bell size={14} strokeWidth={2.2} />{:else if quick.kind === "money"}<ArrowRightLeft size={14} strokeWidth={2.2} />{:else}<Calculator size={14} strokeWidth={2.2} />{/if}
        </span>
        <div class="qtext">
          <div class="qlabel">{quick.label}</div>
          {#if quick.error}
            <div class="qerr">{quick.error}</div>
          {:else if quick.value}
            <div class="qvalue tnum">{quick.value}</div>
          {:else}
            <div class="qvalue loading">{tr("Mengambil kurs...")}</div>
          {/if}
        </div>
        {#if quick.kind === "remind"}
          <button class="pill primary" onclick={setReminder}>{tr("Pasang pengingat")}</button>
        {:else if quick.value}
          <button class="pill" onclick={() => copyWithToast(quick!.value, tr("Hasil disalin"))}><Copy size={12} strokeWidth={2.2} /> {tr("Salin")}</button>
        {/if}
      </div>
    {/if}

    {#if askState.error}
      <div class="alert" in:fade={{ duration: 150 }}>
        <CircleAlert size={15} strokeWidth={2.2} />
        <span>{askState.error.message}</span>
        {#if askState.error.code === "NO_KEY" || askState.error.code === "KEY_INVALID"}
          <button class="pill primary" onclick={() => openSettings("ai")}>{tr("Atur kunci")}</button>
        {:else if askState.error.code === "CLI_AUTH" && store.settings.aiProvider !== "gemini"}
          <button class="pill primary" onclick={() => loginCli(store.settings.aiProvider as "claude" | "codex").catch(() => openSettings("ai"))}>{tr("Masuk ulang")}</button>
        {:else if askState.error.code === "CLI_MISSING" || store.settings.aiProvider !== "gemini"}
          <button class="pill primary" onclick={() => openSettings("ai")}>{tr("Pengaturan AI")}</button>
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
            <span class="src">{providerName} {tr("· Enter untuk bertanya lanjut")}</span>
            <div class="foot-actions">
              {#if lastAnswer}
                <button class="pill" onclick={() => copyWithToast(lastAnswer, tr("Jawaban disalin"))}>{tr("Salin")}</button>
              {/if}
              <button class="pill" onclick={reset}>{tr("Obrolan baru")}</button>
            </div>
          </div>
        {/if}
      {:else if !hasKey && !quick}
        <div class="setup">
          <span class="setup-icon"><KeyRound size={17} strokeWidth={2} /></span>
          <div class="setup-text">
            <div class="setup-title">{tr("Hubungkan Gemini untuk mulai bertanya")}</div>
            <div class="setup-sub">{tr("Kuncinya gratis dari Google AI Studio. Kalkulator dan kurs tetap bisa dipakai tanpa kunci.")}</div>
          </div>
          <button class="pill primary" onclick={() => openSettings("ai")}>{tr("Atur kunci")}</button>
        </div>
      {/if}
    {:else if askState.result}
      <div class="result" in:fade={{ duration: 160 }}>
        <div class="rtext scroll">{askState.result.text}</div>
        <div class="foot">
          <span class="src">{askState.result.source ? tr("Dari {lang}", { lang: tr(askState.result.source) }) : tr("Terjemahan")}</span>
          <button class="pill" onclick={() => copyWithToast(askState.result!.text, tr("Terjemahan disalin"))}>{tr("Salin")}</button>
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
    color: rgb(var(--ink));
  }
  .lead svg {
    fill: rgb(var(--ink));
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
    color: rgb(var(--ink));
    max-height: 96px;
  }
  textarea::placeholder {
    color: rgb(var(--ink) / 0.4);
  }
  .busy textarea::placeholder {
    animation: breathe 1.6s ease-in-out infinite;
  }
  @keyframes breathe {
    50% {
      color: rgb(var(--ink) / 0.2);
    }
  }
  .hint {
    flex: none;
    margin-right: 4px;
    font-size: 11px;
    color: rgb(var(--ink) / 0.3);
    white-space: nowrap;
  }
  .lang {
    flex: none;
    height: 26px;
    max-width: 120px;
    padding: 0 8px;
    border: 0;
    border-radius: 13px;
    background: rgb(var(--ink) / 0.1);
    color: rgb(var(--ink));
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
    color: rgb(var(--ink) / 0.7);
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.25s var(--spring);
  }
  .rbtn:hover {
    background: rgb(var(--ink) / 0.1);
    color: rgb(var(--ink));
  }
  .rbtn:active {
    transform: scale(0.88);
  }
  .rbtn.on {
    background: rgb(var(--ink) / 0.14);
    color: rgb(var(--ink));
  }

  .sep {
    height: 1px;
    margin: 0 20px;
    background: rgb(var(--ink) / 0.1);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 0 20px;
  }
  /* :empty tidak berlaku karena ada spasi templat; cek elemen anak saja. */
  .body:has(> *) {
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
    background: rgb(var(--ink) / 0.12);
    color: rgb(var(--ink));
    font-size: 13.5px;
    line-height: 1.4;
    white-space: pre-wrap;
  }
  .a {
    font-size: 13.5px;
    line-height: 1.6;
    color: rgb(var(--ink) / 0.94);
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
    background: rgb(var(--ink) / 0.1);
    font-size: 12.5px;
  }
  .a :global(pre) {
    margin: 0 0 8px;
    padding: 10px 12px;
    border-radius: 10px;
    background: rgb(var(--ink) / 0.07);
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
    color: rgb(var(--ink));
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .src {
    font-size: 11px;
    color: rgb(var(--ink) / 0.38);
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
    background: rgb(var(--ink) / 0.12);
    color: rgb(var(--ink));
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    transition:
      background 0.15s,
      transform 0.25s var(--spring);
  }
  .pill:hover {
    background: rgb(var(--ink) / 0.2);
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
    background: rgb(var(--ink) / 0.07);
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
    color: rgb(var(--ink) / 0.5);
  }
  .qvalue {
    font-size: 19px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: rgb(var(--ink));
  }
  .qvalue.loading {
    font-size: 13px;
    font-weight: 500;
    color: rgb(var(--ink) / 0.5);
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
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .alert :global(svg) {
    flex: none;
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
    background: rgb(var(--ink) / 0.08);
    color: rgb(var(--ink));
  }
  .setup-text {
    flex: 1;
    min-width: 0;
  }
  .setup-title {
    font-size: 13px;
    font-weight: 650;
    color: rgb(var(--ink));
  }
  .setup-sub {
    margin-top: 1px;
    font-size: 11.5px;
    line-height: 1.4;
    color: rgb(var(--ink) / 0.5);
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
    color: rgb(var(--ink));
    white-space: pre-wrap;
    user-select: text;
  }
</style>
