<script lang="ts">
  // Panel Kontrol: volume, kecerahan, dan tombol cepat laptop.
  import { onMount } from "svelte";
  import { tr } from "../../lib/i18n.svelte";
  import Volume2 from "@lucide/svelte/icons/volume-2";
  import VolumeX from "@lucide/svelte/icons/volume-x";
  import Sun from "@lucide/svelte/icons/sun";
  import Mic from "@lucide/svelte/icons/mic";
  import MicOff from "@lucide/svelte/icons/mic-off";
  import Wifi from "@lucide/svelte/icons/wifi";
  import WifiOff from "@lucide/svelte/icons/wifi-off";
  import Bluetooth from "@lucide/svelte/icons/bluetooth";
  import BluetoothOff from "@lucide/svelte/icons/bluetooth-off";
  import Coffee from "@lucide/svelte/icons/coffee";
  import AudioLines from "@lucide/svelte/icons/audio-lines";
  import Scissors from "@lucide/svelte/icons/scissors";
  import Lock from "@lucide/svelte/icons/lock";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import { invoke, listen, openUrl } from "../../lib/api";
  import { hotkeyLabel } from "../../lib/api";
  import { store, showToast, type Osd } from "../state.svelte";
  import { rec, toggleRecording } from "../recording.svelte";
  import Slider from "../ui/Slider.svelte";

  interface Controls {
    volume: { value: number; muted: boolean } | null;
    mic: { value: number; muted: boolean } | null;
    brightness: number | null;
    keepAwake: boolean;
    wifi: boolean | null;
    bluetooth: boolean | null;
  }

  let c = $state<Controls | null>(null);
  let busy = $state("");
  let micKeys = $state("");

  async function refresh() {
    const fresh = await invoke<Controls>("controls_state").catch(() => null);
    // Jangan menimpa nilai yang sedang digeser.
    if (fresh && !store.sliding) {
      c = fresh;
      store.micMuted = !!fresh.mic?.muted;
    }
  }

  // Segarkan setiap kali poni dibuka; selagi tertutup tidak perlu memeriksa apa pun.
  $effect(() => {
    if (store.open) refresh();
  });

  onMount(() => {
    refresh();
    hotkeyLabel("mic").then((k) => (micKeys = k));
    const timer = setInterval(() => store.open && refresh(), 2500);
    // Perubahan dari tombol keyboard langsung terlihat.
    const off = listen<Osd>("osd", (e) => {
      if (!c || store.sliding) return;
      const o = e.payload;
      if (o.kind === "volume") c.volume = { value: o.value, muted: o.muted };
      if (o.kind === "brightness") c.brightness = o.value;
      if (o.kind === "mic" && c.mic) c.mic.muted = o.muted;
    });
    return () => {
      clearInterval(timer);
      off.then((f) => f());
      store.sliding = false;
    };
  });

  /** Kirim nilai terbaru paling sering tiap 60 ms selama digeser. */
  function throttled(command: string) {
    let waiting: number | null = null;
    let running = false;
    return async (value: number) => {
      waiting = value;
      if (running) return;
      running = true;
      while (waiting !== null) {
        const v: number = waiting;
        waiting = null;
        await invoke(command, { value: v }).catch(() => {});
        await new Promise((r) => setTimeout(r, 60));
      }
      running = false;
    };
  }
  const sendVolume = throttled("set_volume");
  const sendBrightness = throttled("set_brightness");

  function volume(v: number) {
    if (!c?.volume) return;
    c.volume = { value: v, muted: v > 0 ? false : c.volume.muted };
    sendVolume(v);
  }
  function brightness(v: number) {
    if (!c || c.brightness === null) return;
    c.brightness = v;
    sendBrightness(v);
  }
  async function toggleMute() {
    if (!c?.volume) return;
    const muted = !c.volume.muted;
    c.volume = { ...c.volume, muted };
    await invoke("set_speaker_mute", { muted }).catch(refresh);
  }
  async function toggleMic() {
    if (!c?.mic) return;
    const muted = !c.mic.muted;
    c.mic = { ...c.mic, muted };
    store.micMuted = muted;
    await invoke("set_mic_muted", { muted }).catch(refresh);
  }
  async function toggleRadio(kind: "wifi" | "bluetooth") {
    if (!c || c[kind] === null || busy) return;
    const on = !c[kind];
    busy = kind;
    try {
      await invoke("set_radio", { kind, on });
      c[kind] = on;
    } catch {
      showToast({ icon: "alert", title: tr("Tidak bisa diubah dari poni"), body: tr("Buka Pengaturan Windows."), tone: "orange" });
      openUrl(kind === "wifi" ? "ms-settings:network-wifi" : "ms-settings:bluetooth").catch(() => {});
    }
    busy = "";
  }
  async function toggleAwake() {
    if (!c) return;
    c.keepAwake = !c.keepAwake;
    await invoke("set_keep_awake", { on: c.keepAwake }).catch(() => {});
  }

  /** Tutup poni dulu supaya tidak ikut terpotret. */
  function afterClose(run: () => void) {
    store.pinned = false;
    store.hovered = false;
    store.open = false;
    setTimeout(run, 450);
  }

  async function record() {
    if (!rec.active) await toggleRecording();
    store.panel = "record";
  }

  const muted = $derived(!!c?.volume && (c.volume.muted || c.volume.value === 0));
</script>

<div class="control">
  <div class="sliders">
    <div class="line">
      <button class="side" title={muted ? tr("Bunyikan") : tr("Bisukan")} aria-label={muted ? tr("Bunyikan") : tr("Bisukan")} onclick={toggleMute} disabled={!c?.volume}>
        {#if muted}<VolumeX size={16} strokeWidth={2.2} />{:else}<Volume2 size={16} strokeWidth={2.2} />{/if}
      </button>
      <Slider value={muted ? 0 : (c?.volume?.value ?? 0)} label={tr("Volume")} oninput={volume} disabled={!c?.volume} />
      <span class="num tnum">{c?.volume ? `${muted ? 0 : c.volume.value}%` : ""}</span>
    </div>
    <div class="line">
      <button class="side" title={tr("Pengaturan layar")} aria-label={tr("Pengaturan layar")} onclick={() => openUrl("ms-settings:display").catch(() => {})}>
        <Sun size={16} strokeWidth={2.2} />
      </button>
      <Slider value={c?.brightness ?? 0} label={tr("Kecerahan")} oninput={brightness} color="#ffd60a" disabled={!c || c.brightness === null} />
      <span class="num tnum">{c && c.brightness !== null ? `${c.brightness}%` : ""}</span>
    </div>
  </div>

  <div class="tiles">
    <button class="tile mic" class:on={c?.mic && !c.mic.muted} class:alert={c?.mic?.muted} onclick={toggleMic} disabled={!c?.mic} aria-pressed={!!c?.mic?.muted} title={micKeys}>
      <span class="dot">{#if c?.mic?.muted}<MicOff size={16} strokeWidth={2.3} />{:else}<Mic size={16} strokeWidth={2.3} />{/if}</span>
      <span class="name">{tr("Mikrofon")}</span>
      <span class="state">{!c ? "" : !c.mic ? tr("Tidak ada") : c.mic.muted ? tr("Bisu") : tr("Aktif")}</span>
    </button>
    <button class="tile" class:on={c?.wifi} onclick={() => toggleRadio("wifi")} disabled={!c || c.wifi === null || busy === "wifi"} aria-pressed={!!c?.wifi}>
      <span class="dot">{#if c?.wifi === false}<WifiOff size={16} strokeWidth={2.3} />{:else}<Wifi size={16} strokeWidth={2.3} />{/if}</span>
      <span class="name">Wi-Fi</span>
      <span class="state">{!c ? "" : c.wifi === null ? tr("Tidak ada") : c.wifi ? tr("Nyala") : tr("Mati")}</span>
    </button>
    <button class="tile" class:on={c?.bluetooth} onclick={() => toggleRadio("bluetooth")} disabled={!c || c.bluetooth === null || busy === "bluetooth"} aria-pressed={!!c?.bluetooth}>
      <span class="dot">{#if c?.bluetooth === false}<BluetoothOff size={16} strokeWidth={2.3} />{:else}<Bluetooth size={16} strokeWidth={2.3} />{/if}</span>
      <span class="name">Bluetooth</span>
      <span class="state">{!c ? "" : c.bluetooth === null ? tr("Tidak ada") : c.bluetooth ? tr("Nyala") : tr("Mati")}</span>
    </button>
    <button class="tile awake" class:on={c?.keepAwake} onclick={toggleAwake} disabled={!c} aria-pressed={!!c?.keepAwake}>
      <span class="dot"><Coffee size={16} strokeWidth={2.3} /></span>
      <span class="name">{tr("Tetap menyala")}</span>
      <span class="state">{c?.keepAwake ? tr("Layar tidak tidur") : tr("Mati")}</span>
    </button>
  </div>

  <div class="actions">
    <button onclick={record} class:live={rec.active}>
      <AudioLines size={15} strokeWidth={2.2} /><span>{rec.active ? tr("Sedang merekam") : tr("Rekam suara")}</span>
    </button>
    <button onclick={() => afterClose(() => invoke("take_screenshot").catch(() => {}))}>
      <Scissors size={15} strokeWidth={2.2} /><span>{tr("Tangkap layar")}</span>
    </button>
    <button onclick={() => afterClose(() => invoke("lock_screen").catch(() => {}))}>
      <Lock size={15} strokeWidth={2.2} /><span>{tr("Kunci layar")}</span>
    </button>
    <button onclick={() => openUrl("ms-settings:sound").catch(() => {})}>
      <SlidersHorizontal size={15} strokeWidth={2.2} /><span>{tr("Atur suara")}</span>
    </button>
  </div>
</div>

<style>
  .control {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 4px 16px 2px;
  }
  .sliders {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .side {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    color: var(--text-2);
    background: rgb(var(--ink) / 0.07);
    transition:
      background 0.15s,
      color 0.15s,
      transform 0.2s var(--spring);
  }
  .side:hover {
    color: var(--text);
    background: rgb(var(--ink) / 0.15);
  }
  .side:active {
    transform: scale(0.9);
  }
  .num {
    flex: none;
    width: 36px;
    text-align: right;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }
  .tile {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1px;
    min-width: 0;
    padding: 10px 9px 9px;
    border-radius: 14px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
    text-align: left;
    transition:
      background 0.2s,
      transform 0.25s var(--spring),
      opacity 0.2s;
  }
  .tile:hover {
    background: var(--fill-2);
  }
  .tile:active {
    transform: scale(0.95);
  }
  .tile:disabled {
    opacity: 0.5;
  }
  .dot {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    margin-bottom: 6px;
    border-radius: 50%;
    background: rgb(var(--ink) / 0.12);
    color: var(--text);
    transition: background 0.25s;
  }
  .on .dot {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .awake.on .dot {
    background: var(--orange);
    color: #fff;
  }
  .alert .dot {
    background: var(--red);
    color: #fff;
  }
  .name,
  .state {
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .name {
    font-size: 12px;
    font-weight: 620;
  }
  .state {
    font-size: 11px;
    color: var(--text-2);
    min-height: 16px;
  }
  .actions {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }
  .actions button {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 0;
    height: 46px;
    padding: 0 6px;
    border-radius: 12px;
    background: var(--fill-3);
    font-size: 11.5px;
    font-weight: 550;
    color: var(--text);
    transition:
      background 0.15s,
      transform 0.2s var(--spring);
  }
  .actions button:hover {
    background: var(--fill);
  }
  .actions button:active {
    transform: scale(0.95);
  }
  .actions button.live {
    color: var(--red);
  }
  .actions span {
    max-width: 100%;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .actions :global(svg) {
    flex: none;
  }
</style>
