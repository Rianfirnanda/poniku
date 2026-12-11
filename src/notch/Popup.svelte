<script lang="ts">
  // Popup besar: notifikasi Windows, unduhan selesai, dan pengingat rapat.
  import { tr } from "../lib/i18n.svelte";
  import Bell from "@lucide/svelte/icons/bell";
  import Download from "@lucide/svelte/icons/download";
  import CalendarClock from "@lucide/svelte/icons/calendar-clock";
  import X from "@lucide/svelte/icons/x";
  import type { PopupAction, ToastData } from "./state.svelte";

  let { t, ondismiss, onaction }: { t: ToastData; ondismiss: () => void; onaction: (a: PopupAction) => void } = $props();

  const Icon = $derived(t.icon === "download" ? Download : t.icon === "calendar" ? CalendarClock : Bell);
</script>

<div class="popup" role="status" data-kind={t.icon}>
  <span class="badge">
    {#if t.image}<img src={t.image} alt="" />{:else}<Icon size={19} strokeWidth={2.1} />{/if}
  </span>
  <div class="content">
    <div class="app">{t.app}</div>
    <div class="title">{t.title}</div>
    {#if t.body}<div class="body">{t.body}</div>{/if}
    {#if t.actions?.length}
      <div class="actions">
        {#each t.actions as a (a.label)}
          <button class="btn" class:primary={a.primary} onclick={() => onaction(a)}>{a.label}</button>
        {/each}
      </div>
    {/if}
  </div>
  <button class="icon-btn close" title={tr("Tutup")} aria-label={tr("Tutup")} onclick={ondismiss}><X size={14} strokeWidth={2.2} /></button>
</div>

<style>
  .popup {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 12px 12px 14px 18px;
  }
  .badge {
    --c: var(--accent);
    flex: none;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    margin-top: 2px;
    border-radius: 11px;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 20%, transparent);
    overflow: hidden;
  }
  [data-kind="download"] .badge {
    --c: var(--green);
  }
  [data-kind="calendar"] .badge {
    --c: var(--red);
  }
  img {
    width: 28px;
    height: 28px;
    object-fit: contain;
  }
  .content {
    flex: 1;
    min-width: 0;
  }
  .app {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.01em;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title {
    font-size: 13.5px;
    font-weight: 620;
    letter-spacing: -0.01em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .body {
    font-size: 12.5px;
    line-height: 1.4;
    color: var(--text-2);
    white-space: pre-line;
    overflow: hidden;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow-wrap: anywhere;
  }
  .actions {
    display: flex;
    gap: 6px;
    margin-top: 8px;
  }
  .close {
    flex: none;
    width: 26px;
    height: 26px;
  }
</style>
