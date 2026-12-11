<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import ClipboardList from "@lucide/svelte/icons/clipboard-list";
  import Inbox from "@lucide/svelte/icons/inbox";
  import ScanText from "@lucide/svelte/icons/scan-text";
  import X from "@lucide/svelte/icons/x";
  import Copy from "@lucide/svelte/icons/copy";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import FileIcon from "@lucide/svelte/icons/file";
  import FileText from "@lucide/svelte/icons/file-text";
  import FileImage from "@lucide/svelte/icons/file-image";
  import FileArchive from "@lucide/svelte/icons/file-archive";
  import FileCode from "@lucide/svelte/icons/file-code";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Smartphone from "@lucide/svelte/icons/smartphone";
  import ShareQr from "./ShareQr.svelte";
  import { hotkeyLabel, invoke, openSettings } from "../../lib/api";
  import { fileExt, fileName } from "../../lib/format";
  import { store, saveShelf, showToast } from "../state.svelte";
  import { cancelOcr, copyWithToast, startOcr } from "../actions";

  type Tab = "clip" | "shelf" | "ocr";
  let tab = $state<Tab>("clip");
  let ocrKeys = $state("");
  /** File yang sedang ditawarkan ke HP lewat kode QR. */
  let sharing = $state<string[] | null>(null);

  onMount(() => {
    hotkeyLabel("ocr").then((k) => (ocrKeys = k));
    const h = (e: Event) => (tab = (e as CustomEvent<Tab>).detail);
    window.addEventListener("cilukba:tools-tab", h);
    if (store.dragging) tab = "shelf";
    return () => window.removeEventListener("cilukba:tools-tab", h);
  });

  const tabs: { id: Tab; label: string; icon: typeof Inbox }[] = [
    { id: "clip", label: "Clipboard", icon: ClipboardList },
    { id: "shelf", label: "Shelf", icon: Inbox },
    { id: "ocr", label: "Teks dari layar", icon: ScanText },
  ];

  function iconFor(path: string) {
    const e = fileExt(path);
    if (["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "heic", "ico"].includes(e)) return FileImage;
    if (["zip", "rar", "7z", "tar", "gz"].includes(e)) return FileArchive;
    if (["txt", "md", "doc", "docx", "pdf", "rtf", "odt", "xls", "xlsx", "csv", "ppt", "pptx"].includes(e)) return FileText;
    if (["js", "ts", "py", "rs", "html", "css", "json", "xml", "java", "c", "cpp", "go", "php"].includes(e)) return FileCode;
    return FileIcon;
  }

  async function openItem(path: string) {
    try {
      await invoke("open_path", { path });
    } catch {
      showToast({ icon: "alert", title: tr("File tidak ditemukan"), body: fileName(path), tone: "orange" });
      removeItem(path);
    }
  }
  async function reveal(path: string) {
    await invoke("reveal_path", { path }).catch(() => removeItem(path));
  }
  function removeItem(path: string) {
    store.shelf = store.shelf.filter((s) => s.path !== path);
    saveShelf();
  }

  // Tahan lalu geser sebuah file untuk menyeretnya ke folder, chat, atau email.
  let press: { path: string; x: number; y: number } | null = null;
  let draggedOut = false;
  function pressFile(e: PointerEvent, path: string) {
    draggedOut = false;
    press = e.button === 0 ? { path, x: e.screenX, y: e.screenY } : null;
  }
  async function movePress(e: PointerEvent) {
    if (!press || !(e.buttons & 1) || Math.hypot(e.screenX - press.x, e.screenY - press.y) < 6) return;
    const { path } = press;
    press = null;
    draggedOut = true;
    store.draggingOut = true;
    try {
      await invoke("drag_file_out", { path });
    } catch {
      store.draggingOut = false;
      showToast({ icon: "alert", title: tr("File tidak ditemukan"), body: fileName(path), tone: "orange" });
      removeItem(path);
    }
  }
  function clickFile(path: string) {
    if (!draggedOut) openItem(path);
    draggedOut = false;
  }
  function clearShelf() {
    store.shelf = [];
    saveShelf();
  }

  function preview(t: string) {
    return t.replace(/\s+/g, " ").trim();
  }
</script>

<svelte:window onpointermove={movePress} onpointerup={() => (press = null)} />

<div class="tools">
  <div class="sub-tabs">
    {#each tabs as t (t.id)}
      <button class:on={tab === t.id} onclick={() => (tab = t.id)}>
        <t.icon size={13} strokeWidth={2.1} />{tr(t.label)}
      </button>
    {/each}
  </div>

  {#if tab === "clip"}
    {#if !store.settings.clipboardHistory}
      <div class="empty">
        <div class="title">{tr("Riwayat clipboard dimatikan")}</div>
        <div class="sub">{tr("Nyalakan di Pengaturan untuk menyimpan teks yang Anda salin selama Cilukba berjalan.")}</div>
        <button class="btn" onclick={() => openSettings("general")}>{tr("Buka Pengaturan")}</button>
      </div>
    {:else if store.clips.length === 0}
      <div class="empty">
        <div class="title">{tr("Riwayat masih kosong")}</div>
        <div class="sub">{tr("Teks yang Anda salin akan muncul di sini. Riwayat hanya disimpan di memori dan hilang saat Cilukba ditutup.")}</div>
      </div>
    {:else}
      <div class="list-head">
        <span class="label">{store.clips.length} {tr("item terakhir")}</span>
        <button class="link small" onclick={() => invoke("clip_clear")}>{tr("Hapus semua")}</button>
      </div>
      <ul class="clips scroll">
        {#each store.clips as c, i (c)}
          <li animate:flip={{ duration: 250 }} in:fade={{ duration: 150 }}>
            <button class="clip" title={tr("Klik untuk menyalin")} onclick={() => copyWithToast(c)}>
              <span class="ctext">{preview(c)}</span>
              <span class="cmeta">{c.length} {tr("karakter")}</span>
            </button>
            <button class="icon-btn" title={tr("Salin")} onclick={() => copyWithToast(c)}><Copy size={13} strokeWidth={2.1} /></button>
            <button class="icon-btn" title={tr("Hapus")} onclick={() => invoke("clip_remove", { index: i })}><X size={13} strokeWidth={2.2} /></button>
          </li>
        {/each}
      </ul>
    {/if}
  {:else if tab === "shelf" && sharing}
    {#key sharing}<ShareQr paths={sharing} onclose={() => (sharing = null)} />{/key}
  {:else if tab === "shelf"}
    <div class="drop" class:active={store.dragging}>
      <Inbox size={18} strokeWidth={2} />
      <span class="drop-text">
        {store.dragging
          ? tr("Lepaskan untuk menyimpan di Shelf")
          : store.shelf.length
            ? tr("Seret file di bawah ke folder atau chat")
            : tr("Seret file ke poni untuk disimpan sementara di sini")}
        {#if !store.shelf.length && !store.dragging}
          <small>{tr("Dari sini file juga bisa dikirim ke HP lewat kode QR.")}</small>
        {/if}
      </span>
    </div>
    {#if store.shelf.length}
      <div class="list-head">
        <span class="label">{store.shelf.length} {tr("file")}</span>
        <span class="head-actions">
          {#if store.shelf.length > 1}
            <button class="send" title={tr("Kirim semua file ke HP lewat kode QR")} onclick={() => (sharing = store.shelf.map((f) => f.path))}>
              <Smartphone size={13} strokeWidth={2.2} />{tr("Kirim semua")}
            </button>
          {/if}
          <button class="link small" onclick={clearShelf}>{tr("Kosongkan")}</button>
        </span>
      </div>
      <ul class="files scroll">
        {#each store.shelf as f (f.path)}
          {@const Icon = iconFor(f.path)}
          <li animate:flip={{ duration: 250 }} in:fade={{ duration: 150 }}>
            <button class="file" title={f.path} onpointerdown={(e) => pressFile(e, f.path)} onclick={() => clickFile(f.path)}>
              <span class="ficon"><Icon size={16} strokeWidth={1.9} /></span>
              <span class="fname">{fileName(f.path)}</span>
            </button>
            <button class="send" title={tr("Kirim ke HP lewat kode QR")} onclick={() => (sharing = [f.path])}>
              <Smartphone size={13} strokeWidth={2.2} />{tr("Kirim ke HP")}
            </button>
            <button class="icon-btn" title={tr("Tampilkan di folder")} onclick={() => reveal(f.path)}><FolderOpen size={13} strokeWidth={2.1} /></button>
            <button class="icon-btn" title={tr("Hapus dari Shelf")} onclick={() => removeItem(f.path)}><X size={13} strokeWidth={2.2} /></button>
          </li>
        {/each}
      </ul>
    {/if}
  {:else}
    <div class="ocr">
      <span class="oicon"><ScanText size={20} strokeWidth={2} /></span>
      <div class="otext">
        <div class="otitle">{tr("Salin teks dari mana saja di layar")}</div>
        <div class="osub">{tr("Pilih area, teksnya langsung tersalin. Dibaca di laptop ini, tanpa internet.")}{#if ocrKeys}{" "}{tr("Pintasan:")} {ocrKeys.replace("Spasi", tr("Spasi"))}{/if}</div>
      </div>
      {#if store.ocrBusy}
        <button class="btn" onclick={cancelOcr}><LoaderCircle size={12} class="spin" /> {tr("Batal")}</button>
      {:else}
        <div class="obtns">
          <button class="btn primary" onclick={() => startOcr()}>{tr("Salin")}</button>
          <button class="btn" onclick={() => startOcr("translate")}>{tr("Terjemahkan")}</button>
        </div>
      {/if}
    </div>
    {#if store.ocrText}
      <div class="ocr-result">
        <div class="list-head">
          <span class="label">{tr("Hasil terakhir")}</span>
          <button class="btn" onclick={() => copyWithToast(store.ocrText)}><Copy size={12} strokeWidth={2.2} /> {tr("Salin")}</button>
        </div>
        <div class="otres scroll">{store.ocrText}</div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .tools {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 0 16px;
  }
  .sub-tabs {
    display: flex;
    gap: 4px;
  }
  .sub-tabs button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 11px;
    border-radius: 13px;
    font-size: 12px;
    font-weight: 550;
    color: var(--text-2);
    transition: all 0.15s;
  }
  .sub-tabs button:hover {
    color: var(--text);
    background: var(--fill-3);
  }
  .sub-tabs button.on {
    color: #fff;
    background: linear-gradient(135deg, #7d7aff, #5e5ce6);
    box-shadow: 0 4px 12px -4px rgba(125, 122, 255, 0.7);
  }
  .list-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 4px;
  }
  .small {
    font-size: 12px;
  }
  ul {
    list-style: none;
  }
  .clips,
  .files {
    max-height: 236px;
    display: flex;
    flex-direction: column;
    gap: 2px;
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
  li .icon-btn {
    width: 26px;
    height: 26px;
    opacity: 0;
  }
  li:hover .icon-btn {
    opacity: 1;
  }
  .head-actions {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  /* Tombol kirim ke HP: berlabel dan berwarna supaya mudah ditemukan. */
  .send {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding: 0 11px 0 9px;
    border-radius: 13px;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    transition:
      background 0.15s,
      transform 0.25s var(--spring);
  }
  .send:hover {
    background: color-mix(in srgb, var(--accent) 28%, transparent);
  }
  .send:active {
    transform: scale(0.94);
  }
  .drop-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: center;
  }
  .drop-text small {
    font-size: 11.5px;
    color: var(--text-3);
  }
  .clip,
  .file {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    padding: 7px 8px;
  }
  .clip {
    flex-direction: column;
    align-items: flex-start;
    gap: 1px;
  }
  .ctext {
    max-width: 100%;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cmeta {
    font-size: 10.5px;
    color: var(--text-3);
  }
  .file {
    cursor: grab;
  }
  .ficon {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: var(--fill-2);
    color: var(--accent);
  }
  .fname {
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .drop {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    height: 64px;
    border-radius: 12px;
    border: 1.5px dashed var(--fill);
    color: var(--text-2);
    font-size: 12.5px;
    transition: all 0.25s var(--spring);
  }
  .drop.active {
    border-color: var(--accent);
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    transform: scale(1.01);
  }
  .ocr {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px;
    border-radius: 14px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
  }
  .oicon {
    flex: none;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: 11px;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent);
  }
  .otext {
    flex: 1;
    min-width: 0;
  }
  .otitle {
    font-weight: 600;
    font-size: 13.5px;
  }
  .osub {
    font-size: 12px;
    color: var(--text-2);
  }
  .obtns {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 5px;
  }
  .ocr-result {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .otres {
    max-height: 150px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--field);
    font-size: 13px;
    line-height: 1.5;
    white-space: pre-wrap;
    user-select: text;
  }
</style>
