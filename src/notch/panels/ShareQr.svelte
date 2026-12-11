<script lang="ts">
  // Kode QR untuk mengambil file dari HP. Selama tampil, poni ditahan terbuka.
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { tr } from "../../lib/i18n.svelte";
  import Check from "@lucide/svelte/icons/check";
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import { invoke, listen } from "../../lib/api";
  import { fileName } from "../../lib/format";
  import { store } from "../state.svelte";

  let { paths, onclose }: { paths: string[]; onclose: () => void } = $props();

  let info = $state<{ url: string; qr: string; count: number } | null>(null);
  let error = $state("");
  let sent = $state<string[]>([]);

  function message(code: string) {
    if (code === "NO_NETWORK") return tr("Laptop belum tersambung ke Wi-Fi.");
    if (code === "FOLDER") return tr("Folder belum bisa dikirim. Pilih filenya.");
    if (code === "NOT_FOUND") return tr("File tidak ditemukan");
    return code;
  }

  onMount(() => {
    const pinned = store.pinned;
    store.pinned = true;
    const offs: (() => void)[] = [];
    let alive = true;
    (async () => {
      offs.push(
        await listen<string>("share-sent", (e) => (sent = [...sent.filter((n) => n !== e.payload), e.payload])),
        await listen("share-ended", () => onclose()),
      );
      try {
        const r = await invoke<{ url: string; qr: string; count: number }>("share_start", { paths });
        if (alive) info = r;
      } catch (e) {
        error = message(String(e));
      }
    })();
    return () => {
      alive = false;
      offs.forEach((f) => f());
      store.pinned = pinned;
      invoke("share_stop").catch(() => {});
    };
  });

  // Ditutup dengan Esc: berhenti membagikan.
  $effect(() => {
    if (!store.open) untrack(onclose);
  });

  const title = $derived(paths.length === 1 ? fileName(paths[0]) : tr("{n} file", { n: info?.count ?? paths.length }));
</script>

<div class="share" in:fade={{ duration: 180 }}>
  <div class="code">
    {#if info}
      <img src={info.qr} alt={tr("Kode QR untuk mengunduh")} width="150" height="150" />
    {:else if !error}
      <LoaderCircle size={22} class="spin" />
    {/if}
  </div>
  <div class="text">
    <div class="name" title={title}>{title}</div>
    {#if error}
      <p class="error">{error}</p>
    {:else}
      <p>{tr("Pindai dengan kamera HP. HP dan laptop harus di Wi-Fi yang sama.")}</p>
      <p class="small">{tr("Bila Windows bertanya soal firewall, pilih Allow.")}</p>
    {/if}
    {#if sent.length}
      <p class="ok" in:fade={{ duration: 150 }}><Check size={13} strokeWidth={3} />{sent.length === 1 ? tr("Terkirim ke HP") : tr("{n} file terkirim", { n: sent.length })}</p>
    {/if}
    <button class="btn" class:primary={sent.length > 0} onclick={onclose}>{tr("Selesai")}</button>
  </div>
</div>

<style>
  .share {
    display: flex;
    gap: 14px;
    padding: 12px;
    border-radius: 16px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
  }
  .code {
    flex: none;
    display: grid;
    place-items: center;
    width: 164px;
    height: 164px;
    border-radius: 12px;
    background: #fff;
    color: #333;
  }
  .code img {
    display: block;
    image-rendering: pixelated;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }
  .name {
    max-width: 100%;
    font-size: 13.5px;
    font-weight: 650;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  p {
    font-size: 12.5px;
    line-height: 1.45;
    color: var(--text-2);
  }
  .small {
    font-size: 11px;
    color: var(--text-3);
  }
  .error {
    color: var(--orange);
  }
  .ok {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-weight: 650;
    color: var(--green);
  }
  .btn {
    margin-top: auto;
    align-self: flex-end;
  }
</style>
