<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import MusicIcon from "@lucide/svelte/icons/music";
  import MessageSquareQuote from "@lucide/svelte/icons/message-square-quote";
  import { invoke } from "../../lib/api";
  import { activeLine, cleanTrack } from "../../lib/lyrics";
  import { mmss } from "../../lib/format";
  import { store, retryLyrics } from "../state.svelte";

  const m = $derived(store.media);
  const shown = $derived(m ? cleanTrack(m.title, m.artist) : { title: "", artist: "" });
  const pos = $derived(store.positionMs);
  const dur = $derived(m?.durationMs ?? 0);
  const pct = $derived(dur > 0 ? Math.min(100, (pos / dur) * 100) : 0);

  const synced = $derived(store.hasLyrics && store.lyrics ? store.lyrics.synced : []);
  const plain = $derived(store.hasLyrics && store.lyrics && !synced.length ? store.lyrics.plain : []);
  const idx = $derived(synced.length ? activeLine(synced, pos + 250) : -1);
  const side = $derived(store.lyricsSide && store.hasLyrics);

  const LINE = 27;

  async function cmd(action: "toggle" | "next" | "prev") {
    if (!m) return;
    if (action === "toggle" && store.media) {
      // Perbarui tampilan seketika; status asli menyusul dari Windows.
      const p = store.positionMs;
      store.media = { ...store.media, playing: !store.media.playing, positionMs: p, updatedMs: Date.now() };
    }
    await invoke("media_cmd", { action }).catch(() => {});
  }

  let dragging = $state(false);
  let dragPct = $state(0);
  let bar: HTMLDivElement | undefined = $state();

  function pctFrom(e: PointerEvent) {
    if (!bar) return 0;
    const r = bar.getBoundingClientRect();
    return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
  }
  function down(e: PointerEvent) {
    if (!m?.canSeek || dur <= 0) return;
    dragging = true;
    dragPct = pctFrom(e);
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (dragging) dragPct = pctFrom(e);
  }
  async function up(e: PointerEvent) {
    if (!dragging || !store.media) return;
    dragging = false;
    const target = Math.round(pctFrom(e) * dur);
    store.media = { ...store.media, positionMs: target, updatedMs: Date.now() };
    await invoke("media_cmd", { action: "seek", positionMs: target }).catch(() => {});
  }

  const shownPct = $derived(dragging ? dragPct * 100 : pct);
  const shownPos = $derived(dragging ? dragPct * dur : pos);
</script>

{#if !m || !m.present}
  <div class="empty">
    <span class="eicon"><MusicIcon size={20} strokeWidth={1.9} /></span>
    <div>
      <div class="etitle">{tr("Tidak ada yang diputar")}</div>
      <div class="esub">{tr("Putar lagu di Spotify, YouTube, atau pemutar lain.")}</div>
    </div>
  </div>
{:else}
  <div class="music" class:side>
    <div class="player">
      <div class="top">
        <div class="art" class:playing={m.playing}>
          {#if store.thumb}
            <img src={store.thumb} alt={tr("Sampul {title}", { title: m.title })} />
          {:else}
            <MusicIcon size={24} strokeWidth={1.7} />
          {/if}
        </div>
        <div class="meta">
          <div class="title" title={m.title}>{shown.title}</div>
          <div class="artist" title="{shown.artist} · {m.app}">{shown.artist || m.app}</div>
        </div>
      </div>

      <div class="timeline">
        <span class="t tnum">{dur > 0 ? mmss(shownPos) : ""}</span>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="bar"
          class:seekable={m.canSeek && dur > 0}
          class:dragging
          bind:this={bar}
          onpointerdown={down}
          onpointermove={move}
          onpointerup={up}
        >
          <div class="fill" style:width="{shownPct}%"></div>
        </div>
        <span class="t tnum r">{dur > 0 ? "-" + mmss(Math.max(0, dur - shownPos)) : ""}</span>
      </div>

      <div class="controls">
        <button
          class="lyr-btn"
          class:on={side}
          disabled={!store.hasLyrics}
          title={store.hasLyrics ? (side ? tr("Sembunyikan lirik") : tr("Tampilkan lirik")) : tr("Lirik belum tersedia")}
          onclick={() => (store.lyricsSide = !store.lyricsSide)}
        >
          <MessageSquareQuote size={16} strokeWidth={2} />
        </button>
        <div class="main-ctl">
          <button class="ctl" disabled={!m.canPrev} title={tr("Sebelumnya")} onclick={() => cmd("prev")}>
            <svg viewBox="0 0 24 24" width="17" height="17"><path d="M11 6 3 12l8 6zM21 6l-8 6 8 6z" /></svg>
          </button>
          <button class="ctl big" title={m.playing ? tr("Jeda") : tr("Putar")} onclick={() => cmd("toggle")}>
            {#if m.playing}
              <svg viewBox="0 0 24 24" width="19" height="19"><path d="M7 5h3.6v14H7zM13.4 5H17v14h-3.6z" /></svg>
            {:else}
              <svg viewBox="0 0 24 24" width="19" height="19"><path d="M8 5.2v13.6L19 12z" /></svg>
            {/if}
          </button>
          <button class="ctl" disabled={!m.canNext} title={tr("Berikutnya")} onclick={() => cmd("next")}>
            <svg viewBox="0 0 24 24" width="17" height="17"><path d="m13 6 8 6-8 6zM3 6l8 6-8 6z" /></svg>
          </button>
        </div>
        <span class="app" title={m.app}>{m.app}</span>
      </div>
    </div>

    {#if side}
      <span class="divider"></span>
      <div class="lyrics">
        {#if synced.length}
          <div class="viewport">
            <ol class="lines" style:transform="translateY({(1 - Math.max(0, idx)) * LINE}px)">
              {#each synced as l, i (i)}
                <li class:on={i === idx} class:near={Math.abs(i - idx) === 1}>{l.text || "· · ·"}</li>
              {/each}
            </ol>
          </div>
        {:else if plain.length}
          <div class="plain scroll">
            {#each plain as l, i (i)}<div>{l}</div>{/each}
          </div>
        {/if}
      </div>
    {/if}
  </div>

  {#if !store.hasLyrics && store.lyricsStatus === "none"}
    <div class="note">{tr("Lirik tidak ditemukan.")} <button class="link" onclick={retryLyrics}>{tr("Coba lagi")}</button></div>
  {/if}
{/if}

<style>
  .empty {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 26px 16px;
  }
  .eicon {
    flex: none;
    display: grid;
    place-items: center;
    width: 50px;
    height: 50px;
    border-radius: 13px;
    background: rgb(var(--ink) / 0.07);
    color: rgb(var(--ink) / 0.55);
  }
  .etitle {
    font-size: 14px;
    font-weight: 650;
    color: rgb(var(--ink));
  }
  .esub {
    margin-top: 2px;
    font-size: 12px;
    color: rgb(var(--ink) / 0.5);
  }

  .music {
    display: flex;
    align-items: stretch;
    padding: 2px 16px 2px;
  }
  .player {
    flex: 1;
    min-width: 0;
  }
  .side .player {
    flex: none;
    width: 236px;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 13px;
  }
  .art {
    flex: none;
    width: 62px;
    height: 62px;
    border-radius: 12px;
    overflow: hidden;
    display: grid;
    place-items: center;
    background: rgb(var(--ink) / 0.08);
    color: rgb(var(--ink) / 0.45);
    transform: scale(0.94);
    transition: transform 0.6s var(--spring);
    box-shadow: 0 6px 20px -8px color-mix(in srgb, var(--art-1) 60%, transparent);
  }
  .art.playing {
    transform: none;
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .meta {
    min-width: 0;
  }
  .title {
    font-size: 15px;
    font-weight: 650;
    letter-spacing: -0.015em;
    color: rgb(var(--ink));
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .artist {
    margin-top: 1px;
    font-size: 11.5px;
    color: rgb(var(--ink) / 0.5);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .timeline {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 10px;
  }
  .t {
    flex: none;
    width: 38px;
    font-size: 11.5px;
    color: rgb(var(--ink));
  }
  .t.r {
    text-align: right;
  }
  .bar {
    position: relative;
    flex: 1;
    height: 4px;
    border-radius: 2px;
    background: rgb(var(--ink) / 0.2);
    transition: height 0.2s var(--spring);
  }
  .bar.seekable:hover,
  .bar.dragging {
    height: 7px;
  }
  .bar::before {
    content: "";
    position: absolute;
    inset: -7px 0;
  }
  .fill {
    height: 100%;
    border-radius: inherit;
    background: rgb(var(--ink));
  }

  .controls {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    margin-top: 6px;
  }
  .lyr-btn {
    justify-self: start;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    color: rgb(var(--ink) / 0.72);
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.25s var(--spring);
  }
  .lyr-btn:hover:not(:disabled) {
    background: rgb(var(--ink) / 0.09);
    color: rgb(var(--ink));
  }
  .lyr-btn.on {
    color: var(--accent);
  }
  .lyr-btn:disabled {
    opacity: 0.3;
  }
  .main-ctl {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .ctl {
    display: grid;
    place-items: center;
    width: 34px;
    height: 32px;
    border-radius: 10px;
    color: rgb(var(--ink));
    fill: currentColor;
    transition:
      background 0.15s,
      transform 0.3s var(--spring);
  }
  .ctl svg {
    fill: currentColor;
  }
  .ctl:hover:not(:disabled) {
    background: rgb(var(--ink) / 0.1);
  }
  .ctl:active:not(:disabled) {
    transform: scale(0.86);
  }
  .ctl:disabled {
    opacity: 0.3;
  }
  .app {
    justify-self: end;
    max-width: 100%;
    font-size: 10.5px;
    color: rgb(var(--ink) / 0.32);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .side .app {
    display: none;
  }

  .divider {
    flex: none;
    width: 1px;
    margin: 2px 18px 4px;
    background: rgb(var(--ink) / 0.12);
  }
  .lyrics {
    flex: 1;
    min-width: 0;
  }
  .viewport {
    height: 128px;
    overflow: hidden;
    mask-image: linear-gradient(to bottom, transparent 0, #000 22%, #000 70%, transparent 100%);
  }
  .lines {
    list-style: none;
    transition: transform 0.6s var(--spring);
  }
  .lines li {
    /* Baris aktif diperbesar 4%; sisakan ruang agar ujungnya tidak terpotong. */
    width: 96%;
    min-height: 27px;
    padding: 3px 0;
    font-size: 14px;
    font-weight: 700;
    line-height: 1.5;
    letter-spacing: -0.01em;
    color: rgb(var(--ink) / 0.24);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transform-origin: left center;
    transition:
      color 0.4s ease,
      transform 0.5s var(--spring);
  }
  .lines li.near {
    color: rgb(var(--ink) / 0.42);
  }
  .lines li.on {
    color: rgb(var(--ink));
    transform: scale(1.04);
  }
  .plain {
    max-height: 128px;
    overflow: auto;
    font-size: 13px;
    line-height: 1.6;
    color: rgb(var(--ink) / 0.75);
  }

  .note {
    padding: 4px 18px 0;
    font-size: 11.5px;
    color: rgb(var(--ink) / 0.45);
  }
  .link {
    color: var(--accent);
    font-weight: 600;
  }
</style>
