<script lang="ts">
  import Play from "@lucide/svelte/icons/play";
  import Pause from "@lucide/svelte/icons/pause";
  import SkipBack from "@lucide/svelte/icons/skip-back";
  import SkipForward from "@lucide/svelte/icons/skip-forward";
  import MusicIcon from "@lucide/svelte/icons/music";
  import { invoke } from "../../lib/api";
  import { activeLine, cleanTrack } from "../../lib/lyrics";
  import { mmss } from "../../lib/format";
  import { store, retryLyrics } from "../state.svelte";

  const m = $derived(store.media);
  const shown = $derived(m ? cleanTrack(m.title, m.artist) : { title: "", artist: "" });
  const pos = $derived(store.positionMs);
  const dur = $derived(m?.durationMs ?? 0);
  const pct = $derived(dur > 0 ? Math.min(100, (pos / dur) * 100) : 0);

  const synced = $derived(store.lyricsStatus === "ok" && store.lyrics && store.lyricsKey === m?.key ? store.lyrics.synced : []);
  const plain = $derived(store.lyricsStatus === "ok" && store.lyrics && !synced.length ? store.lyrics.plain : []);
  const idx = $derived(synced.length ? activeLine(synced, pos + 250) : -1);

  const LINE = 26;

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
    <span class="empty-icon"><MusicIcon size={22} strokeWidth={1.8} /></span>
    <div class="title">Tidak ada yang diputar</div>
    <div class="sub">Putar lagu di Spotify, YouTube, atau pemutar lain. Judul, kontrol, dan liriknya akan muncul di sini.</div>
  </div>
{:else}
  <div class="player">
    <div class="art" class:playing={m.playing}>
      {#if store.thumb}
        <img src={store.thumb} alt="Sampul {m.title}" />
      {:else}
        <MusicIcon size={30} strokeWidth={1.6} />
      {/if}
    </div>

    <div class="info">
      <div class="p-title" title={m.title}>{shown.title}</div>
      <div class="p-sub" title="{shown.artist} · {m.app}">
        {shown.artist || "Artis tidak diketahui"}<span class="sep">·</span><span class="app">{m.app}</span>
      </div>

      {#if dur > 0}
        <div class="timeline">
          <span class="t tnum">{mmss(shownPos)}</span>
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="bar"
            class:seekable={m.canSeek}
            class:dragging
            bind:this={bar}
            onpointerdown={down}
            onpointermove={move}
            onpointerup={up}
          >
            <div class="fill" style:width="{shownPct}%"></div>
            <div class="knob" style:left="{shownPct}%"></div>
          </div>
          <span class="t tnum">{mmss(dur)}</span>
        </div>
      {/if}

      <div class="controls">
        <button class="ctl" disabled={!m.canPrev} title="Sebelumnya" onclick={() => cmd("prev")}>
          <SkipBack size={18} fill="currentColor" strokeWidth={1.5} />
        </button>
        <button class="ctl main" title={m.playing ? "Jeda" : "Putar"} onclick={() => cmd("toggle")}>
          {#if m.playing}
            <Pause size={20} fill="currentColor" strokeWidth={1.5} />
          {:else}
            <Play size={20} fill="currentColor" strokeWidth={1.5} style="margin-left:2px" />
          {/if}
        </button>
        <button class="ctl" disabled={!m.canNext} title="Berikutnya" onclick={() => cmd("next")}>
          <SkipForward size={18} fill="currentColor" strokeWidth={1.5} />
        </button>
      </div>
    </div>
  </div>

  <div class="lyrics">
    {#if synced.length}
      <div class="viewport">
        <div class="lines" style:transform="translateY({(1 - Math.max(0, idx)) * LINE}px)">
          {#each synced as l, i (i)}
            <div class="line" class:active={i === idx} class:past={i < idx}>{l.text || " "}</div>
          {/each}
        </div>
      </div>
    {:else if plain.length}
      <div class="plain scroll">
        {#each plain as l, i (i)}<div>{l}</div>{/each}
      </div>
    {:else if store.lyricsStatus === "loading"}
      <div class="note">Mencari lirik…</div>
    {:else if store.lyrics?.instrumental}
      <div class="note">Instrumental</div>
    {:else if store.lyricsStatus === "none"}
      <div class="note">Lirik tidak ditemukan. <button class="link" onclick={retryLyrics}>Coba lagi</button></div>
    {/if}
  </div>
{/if}

<style>
  .empty-icon {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 14px;
    background: var(--fill-2);
    color: var(--text-2);
    margin-bottom: 4px;
  }

  .player {
    display: flex;
    gap: 16px;
    align-items: center;
    padding: 2px 4px 0;
  }
  .art {
    flex: none;
    width: 92px;
    height: 92px;
    border-radius: 14px;
    overflow: hidden;
    display: grid;
    place-items: center;
    background: var(--fill-2);
    color: var(--text-3);
    box-shadow: 0 8px 22px -8px rgba(0, 0, 0, 0.6);
    transform: scale(0.94);
    transition: transform 0.5s var(--spring);
  }
  .art.playing {
    transform: none;
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .info {
    flex: 1;
    min-width: 0;
  }
  .p-title {
    font-size: 15.5px;
    font-weight: 650;
    letter-spacing: -0.015em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .p-sub {
    margin-top: 1px;
    font-size: 12.5px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sep {
    margin: 0 6px;
    color: var(--text-3);
  }
  .app {
    color: var(--text-3);
  }

  .timeline {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-top: 10px;
  }
  .t {
    font-size: 10.5px;
    color: var(--text-3);
    min-width: 30px;
  }
  .t:last-child {
    text-align: right;
  }
  .bar {
    position: relative;
    flex: 1;
    height: 4px;
    border-radius: 4px;
    background: var(--fill);
    transition: height 0.2s var(--spring);
  }
  .bar.seekable {
    cursor: pointer;
  }
  .bar.seekable::before {
    content: "";
    position: absolute;
    inset: -8px 0;
  }
  .bar.seekable:hover,
  .bar.dragging {
    height: 6px;
  }
  .fill {
    position: absolute;
    inset: 0 auto 0 0;
    border-radius: inherit;
    background: var(--text);
    opacity: 0.9;
  }
  :global(.notch-root[data-theme="artwork"]) .fill {
    background: var(--accent);
  }
  .knob {
    position: absolute;
    top: 50%;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.4);
    transform: translate(-50%, -50%) scale(0);
    transition: transform 0.2s var(--spring);
  }
  .bar.seekable:hover .knob,
  .bar.dragging .knob {
    transform: translate(-50%, -50%) scale(1);
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
    margin-left: -8px;
  }
  .ctl {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    color: var(--text);
    transition:
      background 0.15s,
      transform 0.25s var(--spring),
      opacity 0.15s;
  }
  .ctl:hover {
    background: var(--fill-2);
  }
  .ctl:active {
    transform: scale(0.88);
  }
  .ctl:disabled {
    opacity: 0.3;
  }
  .ctl.main {
    width: 40px;
    height: 40px;
  }

  .lyrics {
    margin-top: 14px;
    border-top: 0.5px solid var(--hair);
    padding-top: 10px;
  }
  .viewport {
    position: relative;
    height: 78px;
    overflow: hidden;
    mask-image: linear-gradient(to bottom, transparent 0, #000 26%, #000 74%, transparent 100%);
  }
  .lines {
    transition: transform 0.55s var(--spring);
  }
  .line {
    height: 26px;
    line-height: 26px;
    text-align: center;
    font-size: 13px;
    font-weight: 500;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    padding: 0 20px;
    transform: scale(0.94);
    transition:
      color 0.35s ease,
      transform 0.45s var(--spring);
  }
  .line.active {
    color: var(--text);
    font-weight: 650;
    transform: scale(1.06);
  }
  .plain {
    max-height: 96px;
    text-align: center;
    color: var(--text-2);
    font-size: 12.5px;
    line-height: 1.7;
  }
  .note {
    text-align: center;
    color: var(--text-3);
    font-size: 12px;
    padding: 4px 0;
  }
</style>
