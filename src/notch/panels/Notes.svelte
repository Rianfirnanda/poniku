<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import { fly, scale } from "svelte/transition";
  import { backOut } from "svelte/easing";
  import { flip } from "svelte/animate";
  import Plus from "@lucide/svelte/icons/plus";
  import Copy from "@lucide/svelte/icons/copy";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import { store, saveNotes, type Note } from "../state.svelte";
  import { copyWithToast } from "../actions";

  const COLORS = ["#ffd60a", "#ff9f0a", "#ff375f", "#bf5af2", "#0a84ff", "#30d158"];
  const MAX = 8;

  let activeId = $state(store.notes[0]?.id ?? "");
  const active = $derived(store.notes.find((n) => n.id === activeId) ?? store.notes[0] ?? null);
  let draft = $state("");

  function label(n: Note) {
    const first = n.text.trim().split(/\n/)[0] ?? "";
    return first.slice(0, 18) || tr("Catatan kosong");
  }

  function add() {
    if (store.notes.length >= MAX) return;
    const used = new Set(store.notes.map((n) => n.color));
    const color = COLORS.find((c) => !used.has(c)) ?? COLORS[store.notes.length % COLORS.length];
    const n: Note = { id: crypto.randomUUID(), text: "", color, updated: Date.now() };
    store.notes = [n, ...store.notes];
    activeId = n.id;
    saveNotes();
    focusSoon();
  }

  function edit(text: string) {
    if (!active) {
      const n: Note = { id: crypto.randomUUID(), text, color: COLORS[0], updated: Date.now() };
      store.notes = [n];
      activeId = n.id;
      draft = "";
    } else {
      active.text = text;
      active.updated = Date.now();
    }
    saveNotes();
  }

  function recolor(c: string) {
    if (!active) return;
    active.color = c;
    saveNotes();
  }

  function remove() {
    if (!active) return;
    const i = store.notes.findIndex((n) => n.id === active.id);
    store.notes = store.notes.filter((n) => n.id !== active.id);
    activeId = store.notes[Math.min(i, store.notes.length - 1)]?.id ?? "";
    saveNotes();
  }

  let area: HTMLTextAreaElement | undefined = $state();
  function focusSoon() {
    setTimeout(() => area?.focus(), 60);
  }

  const words = $derived(active ? (active.text.trim() ? active.text.trim().split(/\s+/).length : 0) : 0);
</script>

<div class="notes">
  <div class="tabs">
    {#each store.notes as n (n.id)}
      <button
        class="tab"
        class:on={active?.id === n.id}
        style:--c={n.color}
        animate:flip={{ duration: 300 }}
        in:scale={{ start: 0.6, duration: 360, easing: backOut }}
        onclick={() => (activeId = n.id)}
      >
        <i></i>{label(n)}
      </button>
    {/each}
    {#if store.notes.length < MAX}
      <button class="add" title={tr("Catatan baru")} onclick={add}><Plus size={14} strokeWidth={2.4} /></button>
    {/if}
  </div>

  {#key active?.id ?? "new"}
    <div class="paper" style:--c={active?.color ?? COLORS[0]} in:fly={{ y: 8, duration: 300 }}>
      <textarea
        bind:this={area}
        value={active?.text ?? draft}
        oninput={(e) => edit(e.currentTarget.value)}
        placeholder={tr("Tulis apa saja. Tersimpan otomatis.")}
        spellcheck="false"
      ></textarea>
      <div class="foot">
        <div class="swatches">
          {#each COLORS as c (c)}
            <button
              class="sw"
              class:on={active?.color === c}
              style:background={c}
              aria-label={tr("Warna catatan")}
              disabled={!active}
              onclick={() => recolor(c)}
            ></button>
          {/each}
        </div>
        <span class="count tnum">{words} {tr("kata")}</span>
        <button class="act" title={tr("Salin")} disabled={!active?.text} onclick={() => active && copyWithToast(active.text, tr("Catatan disalin"))}>
          <Copy size={13} strokeWidth={2.2} />
        </button>
        <button class="act" title={tr("Hapus catatan")} disabled={!active} onclick={remove}><Trash2 size={13} strokeWidth={2.2} /></button>
      </div>
    </div>
  {/key}
</div>

<style>
  .notes {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 16px 2px;
  }
  .tabs {
    display: flex;
    gap: 5px;
    overflow-x: auto;
    scrollbar-width: none;
    padding: 1px 0;
  }
  .tab {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 130px;
    height: 24px;
    padding: 0 10px 0 8px;
    border-radius: 12px;
    font-size: 11.5px;
    font-weight: 600;
    color: rgb(var(--ink) / 0.65);
    background: rgb(var(--ink) / 0.06);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition:
      background 0.2s,
      color 0.2s;
  }
  .tab i {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--c);
  }
  .tab.on {
    color: rgb(var(--ink));
    background: color-mix(in srgb, var(--c) 26%, transparent);
  }
  .add {
    flex: none;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 12px;
    color: rgb(var(--ink));
    background: rgb(var(--ink) / 0.1);
    transition: transform 0.3s var(--spring), background 0.15s;
  }
  .add:hover {
    background: rgb(var(--ink) / 0.18);
    transform: rotate(90deg);
  }
  .paper {
    position: relative;
    border-radius: 14px;
    background:
      linear-gradient(160deg, color-mix(in srgb, var(--c) 22%, transparent), color-mix(in srgb, var(--c) 8%, transparent)),
      rgb(var(--ink) / 0.03);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 30%, transparent);
    transition: background 0.4s;
  }
  .paper::before {
    content: "";
    position: absolute;
    left: 0;
    top: 12px;
    bottom: 12px;
    width: 3px;
    border-radius: 0 3px 3px 0;
    background: var(--c);
  }
  textarea {
    display: block;
    width: 100%;
    height: 96px;
    resize: none;
    border: 0;
    outline: 0;
    background: transparent;
    padding: 10px 14px 4px 16px;
    font-size: 13.5px;
    line-height: 1.55;
    color: rgb(var(--ink));
  }
  textarea::placeholder {
    color: rgb(var(--ink) / 0.38);
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 8px 7px 14px;
  }
  .swatches {
    display: flex;
    gap: 5px;
    flex: 1;
  }
  .sw {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    transition: transform 0.3s var(--spring), box-shadow 0.2s;
  }
  .sw:hover:not(:disabled) {
    transform: scale(1.25);
  }
  .sw.on {
    box-shadow:
      0 0 0 2px var(--surface),
      0 0 0 3.5px rgb(var(--ink) / 0.85);
  }
  .count {
    font-size: 11px;
    color: rgb(var(--ink) / 0.45);
    margin-right: 4px;
  }
  .act {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 8px;
    color: rgb(var(--ink) / 0.7);
    transition: background 0.15s, color 0.15s;
  }
  .act:hover:not(:disabled) {
    background: rgb(var(--ink) / 0.1);
    color: rgb(var(--ink));
  }
  .act:disabled {
    opacity: 0.3;
  }
</style>
