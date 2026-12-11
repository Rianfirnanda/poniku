<script module lang="ts">
  // Ikon dan daftar aplikasi disimpan di luar komponen supaya tidak dibaca ulang tiap halaman dibuka.
  const icons = new Map<string, string | null>();
  let apps: { name: string; target: string }[] | null = null;
</script>

<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import { tick } from "svelte";
  import { flip } from "svelte/animate";
  import { fade, scale } from "svelte/transition";
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import Globe from "@lucide/svelte/icons/globe";
  import AppWindow from "@lucide/svelte/icons/app-window";
  import FileIcon from "@lucide/svelte/icons/file";
  import Search from "@lucide/svelte/icons/search";
  import { invoke } from "../../lib/api";
  import { asUrl, kindOf, searchApps, siteName, withShortcuts, MAX_SHORTCUTS, type Shortcut } from "../../lib/shortcuts";
  import { store, saveShortcuts, showToast } from "../state.svelte";

  let adding = $state(false);
  let query = $state("");
  let input: HTMLInputElement | undefined = $state();
  let installed = $state(apps ?? []);
  let loaded = $state<Record<string, string | null>>(Object.fromEntries(icons));

  const url = $derived(asUrl(query));
  const matches = $derived(searchApps(installed, query, url ? 3 : 4));
  const full = $derived(store.shortcuts.length >= MAX_SHORTCUTS);

  function icon(target: string) {
    if (kindOf(target) === "web" || icons.has(target)) return;
    icons.set(target, null);
    invoke<string | null>("shortcut_icon", { target })
      .then((src) => {
        icons.set(target, src);
        loaded = { ...loaded, [target]: src };
      })
      .catch(() => {});
  }
  $effect(() => {
    for (const s of store.shortcuts) icon(s.target);
  });
  $effect(() => {
    for (const m of matches) icon(m.target);
  });

  async function startAdding() {
    adding = true;
    query = "";
    await tick();
    invoke("focus_notch").catch(() => {});
    input?.focus();
    apps ??= await invoke<{ name: string; target: string }[]>("list_apps").catch(() => null);
    installed = apps ?? [];
  }

  function stopAdding() {
    adding = false;
    query = "";
    input?.blur();
  }

  function add(name: string, target: string) {
    store.shortcuts = withShortcuts(store.shortcuts, [{ name, target }]);
    saveShortcuts();
    stopAdding();
  }

  function submit(e: SubmitEvent) {
    e.preventDefault();
    if (url) add(siteName(url), url);
    else if (matches[0]) add(matches[0].name, matches[0].target);
  }

  function remove(id: string) {
    store.shortcuts = store.shortcuts.filter((s) => s.id !== id);
    saveShortcuts();
  }

  async function open(s: Shortcut) {
    try {
      await invoke("launch_shortcut", { target: s.target });
      store.pinned = false;
    } catch {
      showToast({ icon: "alert", title: tr("Tidak bisa dibuka"), body: s.name, tone: "orange" });
    }
  }

  const fallback = (target: string) => (kindOf(target) === "web" ? Globe : kindOf(target) === "app" ? AppWindow : FileIcon);
</script>

{#snippet picture(target: string, size: number)}
  {#if loaded[target]}
    <img src={loaded[target]} alt="" width={size} height={size} />
  {:else}
    {@const Icon = fallback(target)}
    <Icon size={Math.round(size * 0.75)} strokeWidth={1.9} />
  {/if}
{/snippet}

<div class="launch">
  {#if adding}
    <form class="find" onsubmit={submit} in:fade={{ duration: 150 }}>
      <Search size={14} strokeWidth={2.2} />
      <input bind:this={input} bind:value={query} placeholder={tr("Nama aplikasi, atau alamat situs")} spellcheck="false" maxlength="500" />
      <button type="button" class="icon-btn" title={tr("Batal")} onclick={stopAdding}><X size={13} strokeWidth={2.2} /></button>
    </form>
    <ul class="results">
      {#if url}
        <li>
          <button onclick={() => add(siteName(url), url)}>
            <span class="ri web"><Globe size={15} strokeWidth={2} /></span>
            <span class="rn">{tr("Tambah situs {name}", { name: siteName(url) })}</span>
          </button>
        </li>
      {/if}
      {#each matches as m (m.target)}
        <li>
          <button onclick={() => add(m.name, m.target)}>
            <span class="ri">{@render picture(m.target, 20)}</span>
            <span class="rn">{m.name}</span>
          </button>
        </li>
      {/each}
      {#if !url && !matches.length}
        <li class="hint">
          {query.trim()
            ? tr("Tidak ketemu. Untuk situs, ketik alamatnya, misalnya youtube.com.")
            : tr("Ketik untuk mencari. File atau folder bisa langsung diseret ke halaman ini.")}
        </li>
      {/if}
    </ul>
  {:else}
    <div class="grid" class:dropping={store.dragging}>
      {#each store.shortcuts as s (s.id)}
        <div class="cell" animate:flip={{ duration: 250 }} in:scale={{ start: 0.8, duration: 200 }}>
          <button class="tile" title={s.name} onclick={() => open(s)}>
            <span class="pic" class:web={kindOf(s.target) === "web"}>{@render picture(s.target, 30)}</span>
            <span class="name">{s.name}</span>
          </button>
          <button class="remove" title={tr("Hapus")} aria-label={tr("Hapus")} onclick={() => remove(s.id)}><X size={10} strokeWidth={3} /></button>
        </div>
      {/each}
      {#if !full}
        <div class="cell">
          <button class="tile" onclick={startAdding}>
            <span class="pic plus"><Plus size={20} strokeWidth={2.2} /></span>
            <span class="name">{tr("Tambah baru")}</span>
          </button>
        </div>
      {/if}
    </div>
    {#if !store.shortcuts.length || store.dragging}
      <div class="note">{store.dragging ? tr("Lepaskan untuk membuat tombol") : tr("Taruh aplikasi, folder, dan situs favorit di sini.")}</div>
    {/if}
  {/if}
</div>

<style>
  .launch {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 16px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 4px;
    border-radius: 14px;
    border: 1.5px dashed transparent;
    transition: border-color 0.2s;
  }
  .grid.dropping {
    border-color: var(--accent);
  }
  .cell {
    position: relative;
    min-width: 0;
  }
  .tile {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    padding: 8px 2px 6px;
    border-radius: 14px;
    transition:
      background 0.15s,
      transform 0.25s var(--spring);
  }
  .tile:hover {
    background: var(--fill-3);
  }
  .tile:active {
    transform: scale(0.92);
  }
  .pic {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 13px;
    background: var(--fill-2);
    color: var(--text-2);
  }
  .pic.web {
    color: #64b5ff;
    background: color-mix(in srgb, #0a84ff 18%, transparent);
  }
  .pic.plus {
    background: none;
    border: 1.5px dashed var(--fill);
  }
  .name {
    max-width: 100%;
    font-size: 11px;
    font-weight: 550;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .remove {
    position: absolute;
    top: 3px;
    right: 8px;
    display: grid;
    place-items: center;
    width: 17px;
    height: 17px;
    border-radius: 50%;
    background: var(--red);
    color: #fff;
    opacity: 0;
    transition: opacity 0.15s;
  }
  .cell:hover .remove,
  .remove:focus-visible {
    opacity: 1;
  }
  .note {
    padding: 0 4px 2px;
    font-size: 12px;
    color: var(--text-2);
    text-align: center;
  }
  .find {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 4px 0 12px;
    border-radius: 16px;
    background: rgb(var(--ink) / 0.08);
    color: var(--text-3);
  }
  .find:focus-within {
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 28%, transparent);
    color: var(--accent);
  }
  .find input {
    flex: 1;
    min-width: 0;
    background: none;
    border: none;
    outline: none;
    font-size: 13px;
    color: var(--text);
  }
  .results {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-height: 140px;
  }
  .results button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 8px;
    border-radius: 9px;
    text-align: left;
  }
  .results button:hover,
  .results li:first-child button {
    background: var(--fill-3);
  }
  .ri {
    flex: none;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    color: var(--text-2);
  }
  .ri.web {
    color: #64b5ff;
  }
  .rn {
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .hint {
    padding: 14px 8px;
    font-size: 12px;
    line-height: 1.45;
    color: var(--text-2);
    text-align: center;
  }
</style>
