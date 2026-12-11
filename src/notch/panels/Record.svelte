<script lang="ts">
  // Perekam suara dengan teks langsung.
  import { onMount, untrack } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { tr, locale } from "../../lib/i18n.svelte";
  import Mic from "@lucide/svelte/icons/mic";
  import MonitorSpeaker from "@lucide/svelte/icons/monitor-speaker";
  import Users from "@lucide/svelte/icons/users";
  import Pause from "@lucide/svelte/icons/pause";
  import Play from "@lucide/svelte/icons/play";
  import Square from "@lucide/svelte/icons/square";
  import Copy from "@lucide/svelte/icons/copy";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import FileText from "@lucide/svelte/icons/file-text";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import ListPlus from "@lucide/svelte/icons/list-plus";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import X from "@lucide/svelte/icons/x";
  import { summary, openSummary, closeSummary, addTasks } from "../summary.svelte";
  import { toText } from "../../lib/summary";
  import { hotkeyLabel, invoke, openSettings } from "../../lib/api";
  import { saveSettings, type Settings } from "../../lib/settings";
  import { mmss } from "../../lib/format";
  import { store } from "../state.svelte";
  import { rec, startRecording, stopRecording, togglePause } from "../recording.svelte";
  import { copyWithToast } from "../actions";

  interface RecFile {
    path: string;
    name: string;
    seconds: number;
    modified: number;
    hasText: boolean;
    hasSummary: boolean;
  }

  const sources = [
    { id: "mic", label: "Mikrofon", icon: Mic },
    { id: "system", label: "Suara laptop", icon: MonitorSpeaker },
    { id: "both", label: "Keduanya", icon: Users },
  ] as const;

  let files = $state<RecFile[]>([]);
  let keys = $state("");
  let bars = $state<number[]>(Array(26).fill(0));
  let thread: HTMLDivElement | undefined = $state();

  onMount(() => {
    hotkeyLabel("record").then((k) => (keys = k));
  });

  $effect(() => {
    void rec.saved;
    invoke<RecFile[]>("rec_list")
      .then((list) => (files = list ?? []))
      .catch(() => {});
  });

  // Gelombang suara berjalan dari kanan ke kiri.
  $effect(() => {
    void rec.seconds;
    const level = rec.level;
    // Dibaca tanpa dipantau, kalau tidak efek ini memicu dirinya sendiri.
    bars = [...untrack(() => bars).slice(1), level];
  });

  // Teks baru selalu terlihat.
  $effect(() => {
    void rec.lines.length;
    void rec.writing;
    if (thread) queueMicrotask(() => thread && (thread.scrollTop = thread.scrollHeight));
  });

  function save(patch: Partial<Settings>) {
    store.settings = { ...store.settings, ...patch };
    saveSettings($state.snapshot(store.settings) as Settings).catch(() => {});
  }

  const when = (ms: number) =>
    new Intl.DateTimeFormat(locale(), { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", hour12: false }).format(new Date(ms));

  async function copyFile(path: string) {
    const text = await invoke<string>("rec_text", { path }).catch(() => "");
    if (text.trim()) copyWithToast(text.trim());
  }

  const sourceName = $derived(
    store.settings.recSource === "mic" ? tr("Mikrofon") : store.settings.recSource === "system" ? tr("Suara laptop") : tr("Mikrofon dan suara laptop"),
  );
  const needKey = $derived(rec.noKey || rec.problem === tr("Teks otomatis butuh kunci Gemini.") || rec.problem === tr("Kunci Gemini tidak berlaku."));
</script>

<div class="rec">
  {#if rec.active}
    <div class="live" in:fly={{ y: 8, duration: 260 }}>
      <div class="clock">
        <span class="time tnum"><i class:paused={rec.paused}></i>{mmss(rec.seconds * 1000)}</span>
        <span class="src">{rec.paused ? tr("Dijeda") : sourceName}</span>
      </div>
      <div class="wave" aria-hidden="true">
        {#each bars as b, i (i)}
          <span style:height="{Math.max(3, Math.round(b * 34))}px"></span>
        {/each}
      </div>
      <button class="round" onclick={togglePause} title={rec.paused ? tr("Lanjutkan") : tr("Jeda")} aria-label={rec.paused ? tr("Lanjutkan") : tr("Jeda")}>
        {#if rec.paused}<Play size={15} strokeWidth={2.4} />{:else}<Pause size={15} strokeWidth={2.4} />{/if}
      </button>
      <button class="round stop" onclick={stopRecording} title={tr("Selesai")} aria-label={tr("Selesai")}>
        <Square size={13} strokeWidth={0} fill="currentColor" />
      </button>
    </div>
  {:else}
    <div class="setup">
      <button class="start" onclick={startRecording} disabled={rec.starting} title={keys} aria-label={tr("Mulai rekam")}>
        <span></span>
      </button>
      <div class="options">
        <div class="segmented" role="radiogroup" aria-label={tr("Sumber suara")}>
          {#each sources as s (s.id)}
            <button role="radio" aria-checked={store.settings.recSource === s.id} class:on={store.settings.recSource === s.id} onclick={() => save({ recSource: s.id })}>
              <s.icon size={13} strokeWidth={2.2} /><span>{tr(s.label)}</span>
            </button>
          {/each}
        </div>
        <button class="toggle" role="switch" aria-checked={store.settings.recTranscribe} onclick={() => save({ recTranscribe: !store.settings.recTranscribe })}>
          <span class="knob" class:on={store.settings.recTranscribe}></span>
          <span>{tr("Ubah jadi teks langsung")}</span>
          {#if keys}<kbd>{keys}</kbd>{/if}
        </button>
      </div>
    </div>
  {/if}

  {#if rec.problem || (rec.noKey && rec.active)}
    <div class="problem" transition:fade={{ duration: 150 }}>
      <span>{rec.problem || tr("Teks otomatis butuh kunci Gemini.")}</span>
      {#if needKey}<button class="btn" onclick={() => openSettings("ai")}>{tr("Buka Pengaturan")}</button>{/if}
    </div>
  {/if}

  {#if !rec.active && (summary.busy || summary.data || summary.error)}
    <div class="summary" in:fly={{ y: 6, duration: 220 }}>
      <div class="head">
        <span class="label"><Sparkles size={12} strokeWidth={2.4} />{tr("Rangkuman")}</span>
        {#if !summary.busy}
          <button class="icon-btn" title={tr("Tutup")} aria-label={tr("Tutup")} onclick={closeSummary}><X size={13} strokeWidth={2.2} /></button>
        {/if}
      </div>
      {#if summary.busy}
        <p class="wait"><LoaderCircle size={13} class="spin" />{tr("AI sedang merangkum...")}</p>
      {:else if summary.error}
        <p class="wait">{summary.error}</p>
      {:else if summary.data}
        <div class="body scroll">
          <ul>
            {#each summary.data.points as p, i (i)}<li>{p}</li>{/each}
          </ul>
          {#if summary.data.tasks.length}
            <div class="sub">{tr("Tugas")}</div>
            <ul class="tasks">
              {#each summary.data.tasks as t, i (i)}<li>{t}</li>{/each}
            </ul>
          {/if}
        </div>
        <div class="actions">
          <button class="btn" onclick={() => copyWithToast(toText(summary.data!, store.settings.language === "en"))}><Copy size={12} strokeWidth={2.2} /> {tr("Salin")}</button>
          {#if summary.data.tasks.length}
            <button class="btn primary" disabled={summary.added} onclick={addTasks}>
              <ListPlus size={13} strokeWidth={2.2} /> {summary.added ? tr("Sudah ditambahkan") : tr("Tambah ke tugas")}
            </button>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  {#if (rec.active && rec.withText) || (!rec.active && rec.lines.length && !summary.data && !summary.busy)}
    <div class="result">
      {#if !rec.active}
        <div class="head">
          <span class="label">{tr("Teks rekaman terakhir")}</span>
          <button class="btn" onclick={() => copyWithToast(rec.lines.join("\n"))}><Copy size={12} strokeWidth={2.2} /> {tr("Salin")}</button>
        </div>
      {/if}
      <div class="thread scroll" bind:this={thread}>
        {#each rec.lines as line, i (i)}
          <p in:fly={{ y: 6, duration: 220 }}>{line}</p>
        {/each}
        {#if rec.writing}
          <p class="hint">{tr("Menulis...")}</p>
        {:else if rec.active && !rec.lines.length}
          <p class="hint">{tr("Silakan bicara. Teks muncul setiap Anda berhenti sejenak.")}</p>
        {/if}
      </div>
    </div>
  {/if}

  {#if !rec.active}
    <div class="head">
      <span class="label">{files.length ? tr("Rekaman tersimpan") : ""}</span>
      <button class="link small" onclick={() => invoke("rec_folder").catch(() => {})}>{tr("Buka folder")}</button>
    </div>
    {#if files.length}
      <ul class="files scroll">
        {#each files as f (f.path)}
          <li>
            <button class="file" title={tr("Putar")} onclick={() => invoke("open_path", { path: f.path }).catch(() => rec.saved++)}>
              <span class="play"><Play size={11} strokeWidth={2.6} fill="currentColor" /></span>
              <span class="fname">{when(f.modified)}</span>
              <span class="len tnum">{mmss(f.seconds * 1000)}</span>
              {#if f.hasText}<span class="tag"><FileText size={11} strokeWidth={2.2} />{tr("teks")}</span>{/if}
            </button>
            {#if f.hasText}
              <button class="icon-btn" title={f.hasSummary ? tr("Lihat rangkuman") : tr("Rangkum")} aria-label={f.hasSummary ? tr("Lihat rangkuman") : tr("Rangkum")} onclick={() => openSummary(f.path, f.hasSummary)}>
                <Sparkles size={13} strokeWidth={2.1} />
              </button>
              <button class="icon-btn" title={tr("Salin teks")} aria-label={tr("Salin teks")} onclick={() => copyFile(f.path)}><Copy size={13} strokeWidth={2.1} /></button>
            {/if}
            <button class="icon-btn" title={tr("Tampilkan di folder")} aria-label={tr("Tampilkan di folder")} onclick={() => invoke("reveal_path", { path: f.path }).catch(() => rec.saved++)}>
              <FolderOpen size={13} strokeWidth={2.1} />
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="none">{tr("Rekaman tersimpan di folder Cilukba di dalam Musik.")}</p>
    {/if}
  {/if}
</div>

<style>
  .rec {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 4px 16px 2px;
  }
  .setup,
  .live {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 12px 14px;
    border-radius: 16px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
  }
  .start {
    flex: none;
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    border-radius: 50%;
    border: 2.5px solid rgb(var(--ink) / 0.35);
    transition:
      border-color 0.2s,
      transform 0.25s var(--spring);
  }
  .start span {
    width: 42px;
    height: 42px;
    border-radius: 50%;
    background: var(--red);
    box-shadow: 0 6px 18px -6px var(--red);
    transition: transform 0.25s var(--spring);
  }
  .start:hover {
    border-color: var(--red);
  }
  .start:hover span {
    transform: scale(1.06);
  }
  .start:active {
    transform: scale(0.93);
  }
  .start:disabled {
    opacity: 0.5;
  }
  .options {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 9px;
  }
  .segmented {
    display: grid;
    grid-template-columns: repeat(3, auto);
    gap: 2px;
    padding: 2px;
    border-radius: 10px;
    background: rgb(var(--ink) / 0.07);
  }
  .segmented button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 27px;
    border-radius: 8px;
    font-size: 12px;
    font-weight: 550;
    color: var(--text-2);
    white-space: nowrap;
    transition:
      background 0.2s,
      color 0.2s;
  }
  .segmented button:hover {
    color: var(--text);
  }
  .segmented button.on {
    color: var(--text);
    background: rgb(var(--ink) / 0.16);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.18);
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    color: var(--text);
    text-align: left;
  }
  .knob {
    position: relative;
    flex: none;
    width: 30px;
    height: 18px;
    border-radius: 9px;
    background: var(--fill);
    transition: background 0.2s;
  }
  .knob::after {
    content: "";
    position: absolute;
    left: 2px;
    top: 2px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.3);
    transition: transform 0.3s var(--spring);
  }
  .knob.on {
    background: var(--green);
  }
  .knob.on::after {
    transform: translateX(12px);
  }
  kbd {
    margin-left: auto;
    font: inherit;
    font-size: 11px;
    color: var(--text-3);
    white-space: nowrap;
  }
  .clock {
    flex: none;
    display: flex;
    flex-direction: column;
    min-width: 92px;
  }
  .time {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 22px;
    font-weight: 650;
    letter-spacing: -0.02em;
  }
  .time i {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--red);
    animation: blink 1.2s ease-in-out infinite;
  }
  .time i.paused {
    background: var(--text-3);
    animation: none;
  }
  @keyframes blink {
    50% {
      opacity: 0.25;
    }
  }
  .src {
    font-size: 11px;
    color: var(--text-2);
    white-space: nowrap;
  }
  .wave {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 3px;
    height: 36px;
    overflow: hidden;
  }
  .wave span {
    flex: none;
    width: 3px;
    border-radius: 2px;
    background: var(--red);
    transition: height 0.1s linear;
  }
  .round {
    flex: none;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: rgb(var(--ink) / 0.12);
    transition:
      background 0.15s,
      transform 0.25s var(--spring);
  }
  .round:hover {
    background: rgb(var(--ink) / 0.22);
  }
  .round:active {
    transform: scale(0.9);
  }
  .round.stop {
    background: var(--red);
    color: #fff;
  }
  .problem {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--orange) 16%, transparent);
    font-size: 12px;
  }
  .problem span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .summary {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px 10px;
    border-radius: 14px;
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    border: 0.5px solid color-mix(in srgb, var(--accent) 30%, transparent);
  }
  .summary .label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .summary .head .icon-btn {
    width: 22px;
    height: 22px;
  }
  .summary .body {
    max-height: 132px;
    padding: 0 4px;
    font-size: 12.5px;
    line-height: 1.45;
    user-select: text;
  }
  .summary ul {
    list-style: disc;
    padding-left: 16px;
  }
  .summary li {
    display: list-item;
    padding: 0;
  }
  .summary li:hover {
    background: none;
  }
  .summary .sub {
    margin: 6px 0 2px;
    font-size: 11.5px;
    font-weight: 700;
    color: var(--accent);
  }
  .wait {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 2px 4px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }
  .result {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 4px;
  }
  .thread {
    max-height: 150px;
    min-height: 54px;
    padding: 9px 12px;
    border-radius: 12px;
    background: var(--field);
    user-select: text;
  }
  .thread p {
    font-size: 13px;
    line-height: 1.5;
    overflow-wrap: anywhere;
  }
  .thread p + p {
    margin-top: 4px;
  }
  .thread .hint {
    color: var(--text-3);
  }
  .small {
    font-size: 12px;
  }
  .files {
    list-style: none;
    max-height: 108px;
    margin-top: -4px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 2px;
    padding-right: 4px;
    border-radius: 9px;
    transition: background 0.15s;
  }
  li:hover {
    background: var(--fill-3);
  }
  .file {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 34px;
    padding: 0 6px;
    text-align: left;
    font-size: 12.5px;
  }
  .play {
    flex: none;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: var(--fill-2);
  }
  .fname {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .len {
    color: var(--text-2);
    font-size: 12px;
  }
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 1px 6px;
    border-radius: 6px;
    background: var(--fill-2);
    font-size: 10.5px;
    color: var(--text-2);
  }
  li .icon-btn {
    width: 26px;
    height: 26px;
  }
  .none {
    margin-top: -4px;
    padding: 0 4px 4px;
    font-size: 12px;
    color: var(--text-3);
  }
</style>
