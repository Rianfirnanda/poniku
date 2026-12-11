<script lang="ts">
  import { tr } from "../../lib/i18n.svelte";
  import { fade, scale } from "svelte/transition";
  import { backOut } from "svelte/easing";
  import Sun from "@lucide/svelte/icons/sun";
  import FlipHorizontal from "@lucide/svelte/icons/flip-horizontal-2";
  import Camera from "@lucide/svelte/icons/camera";
  import CameraOff from "@lucide/svelte/icons/camera-off";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import { invoke, openUrl } from "../../lib/api";
  import { store, showToast, react } from "../state.svelte";
  import { fileName } from "../../lib/format";

  let video: HTMLVideoElement | undefined = $state();
  let status = $state<"starting" | "live" | "denied" | "missing" | "error">("starting");
  let light = $state(false);
  let flip = $state(true);
  let count = $state(0);
  let flash = $state(false);
  let lastPhoto = $state("");

  // Kamera hanya menyala selama halaman ini terlihat dan poni terbuka.
  $effect(() => {
    if (!store.open || !video) return;
    let stream: MediaStream | null = null;
    let cancelled = false;
    status = "starting";
    navigator.mediaDevices
      ?.getUserMedia({ video: { width: { ideal: 1280 }, height: { ideal: 720 }, facingMode: "user" }, audio: false })
      .then((s) => {
        if (cancelled) {
          s.getTracks().forEach((t) => t.stop());
          return;
        }
        stream = s;
        video!.srcObject = s;
        video!.play().catch(() => {});
        status = "live";
      })
      .catch((e: DOMException) => {
        if (cancelled) return;
        status = e?.name === "NotAllowedError" ? "denied" : e?.name === "NotFoundError" || e?.name === "OverconstrainedError" ? "missing" : "error";
      });
    return () => {
      cancelled = true;
      stream?.getTracks().forEach((t) => t.stop());
      if (video) video.srcObject = null;
    };
  });

  async function shoot() {
    if (status !== "live" || count) return;
    for (let i = 3; i > 0; i--) {
      count = i;
      await new Promise((r) => setTimeout(r, 650));
    }
    count = 0;
    if (!video || !video.videoWidth) return;
    flash = true;
    setTimeout(() => (flash = false), 380);
    const c = document.createElement("canvas");
    c.width = video.videoWidth;
    c.height = video.videoHeight;
    const g = c.getContext("2d")!;
    if (flip) {
      g.translate(c.width, 0);
      g.scale(-1, 1);
    }
    g.drawImage(video, 0, 0);
    const data = c.toDataURL("image/png").split(",")[1];
    try {
      const path = await invoke<string>("save_photo", { pngBase64: data });
      lastPhoto = path;
      react("love", 1800);
      showToast({ icon: "check", title: tr("Foto disimpan"), body: tr("Gambar > Cilukba > {file}", { file: fileName(path) }), tone: "green" }, 3600);
    } catch (e) {
      showToast({ icon: "alert", title: tr("Foto gagal disimpan"), body: String(e), tone: "red" }, 4200);
    }
  }
</script>

<div class="mirror">
  <div class="frame" class:light class:live={status === "live"}>
    <!-- svelte-ignore a11y_media_has_caption -->
    <video bind:this={video} class:flip muted playsinline></video>

    {#if status !== "live"}
      <div class="state" in:fade={{ duration: 200 }}>
        {#if status === "starting"}
          <span class="spinner"></span>
          <span>{tr("Menyalakan kamera...")}</span>
        {:else}
          <CameraOff size={22} strokeWidth={1.8} />
          {#if status === "denied"}
            <span>{tr("Windows belum mengizinkan aplikasi memakai kamera.")}</span>
            <button class="pill" onclick={() => openUrl("ms-settings:privacy-webcam").catch(() => {})}>{tr("Buka pengaturan kamera")}</button>
          {:else if status === "missing"}
            <span>{tr("Kamera tidak ditemukan di laptop ini.")}</span>
          {:else}
            <span>{tr("Kamera sedang dipakai aplikasi lain atau tidak bisa dibuka.")}</span>
          {/if}
        {/if}
      </div>
    {/if}

    {#if count}
      {#key count}
        <span class="count" in:scale={{ start: 1.8, duration: 450, easing: backOut }}>{count}</span>
      {/key}
    {/if}
    {#if flash}<span class="flash" out:fade={{ duration: 360 }}></span>{/if}

    <div class="bar">
      <button class="tool" class:on={light} title={tr("Lampu cermin")} aria-pressed={light} onclick={() => (light = !light)}>
        <Sun size={14} strokeWidth={2.3} />
      </button>
      <button class="tool" class:on={!flip} title={tr("Balik gambar")} aria-pressed={!flip} onclick={() => (flip = !flip)}>
        <FlipHorizontal size={14} strokeWidth={2.3} />
      </button>
      <button class="shutter" title={tr("Ambil foto (hitung mundur 3 detik)")} disabled={status !== "live" || !!count} onclick={shoot}>
        <Camera size={15} strokeWidth={2.3} />
      </button>
      <button
        class="tool"
        title={tr("Buka foto terakhir di folder")}
        disabled={!lastPhoto}
        onclick={() => invoke("reveal_path", { path: lastPhoto }).catch(() => {})}
      >
        <FolderOpen size={14} strokeWidth={2.3} />
      </button>
    </div>
  </div>
</div>

<style>
  .mirror {
    padding: 0 16px 2px;
  }
  .frame {
    position: relative;
    height: 206px;
    border-radius: 18px;
    overflow: hidden;
    background: radial-gradient(120% 100% at 50% 0%, rgba(191, 90, 242, 0.22), rgb(var(--ink) / 0.03));
    box-shadow: inset 0 0 0 1px rgb(var(--ink) / 0.08);
    transition: box-shadow 0.4s ease;
  }
  /* Lampu cermin: bingkai putih terang yang ikut menerangi wajah. */
  .frame.light {
    box-shadow:
      inset 0 0 0 7px rgba(255, 250, 240, 0.96),
      inset 0 0 26px 10px rgba(255, 244, 225, 0.75);
  }
  video {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0;
    transition: opacity 0.5s ease, filter 0.4s ease;
  }
  .live video {
    opacity: 1;
  }
  .light video {
    filter: brightness(1.12) contrast(1.03);
  }
  video.flip {
    transform: scaleX(-1);
  }
  .state {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 0 30px;
    text-align: center;
    font-size: 12.5px;
    color: rgb(var(--ink) / 0.7);
  }
  .spinner {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 2.5px solid rgb(var(--ink) / 0.15);
    border-top-color: #bf5af2;
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .pill {
    height: 26px;
    padding: 0 12px;
    border-radius: 13px;
    background: #bf5af2;
    color: #fff;
    font-size: 12px;
    font-weight: 650;
  }
  .count {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 64px;
    font-weight: 800;
    color: #fff;
    text-shadow: 0 4px 24px rgba(0, 0, 0, 0.5);
  }
  .flash {
    position: absolute;
    inset: 0;
    background: #fff;
  }
  .bar {
    position: absolute;
    left: 50%;
    bottom: 10px;
    translate: -50% 0;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px;
    border-radius: 22px;
    background: rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(14px) saturate(1.4);
    box-shadow: inset 0 0 0 0.5px rgba(255, 255, 255, 0.14);
    opacity: 0;
    transform: translateY(6px);
    transition: opacity 0.25s ease, transform 0.4s var(--spring);
  }
  .frame:hover .bar,
  .frame:not(.live) .bar {
    opacity: 1;
    transform: none;
  }
  .tool {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 15px;
    color: rgba(255, 255, 255, 0.85);
    transition: background 0.15s, color 0.15s, transform 0.3s var(--spring);
  }
  .tool:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.14);
  }
  .tool:active:not(:disabled) {
    transform: scale(0.88);
  }
  .tool.on {
    background: #fff;
    color: #000;
  }
  .tool:disabled {
    opacity: 0.35;
  }
  .shutter {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    color: #fff;
    background: linear-gradient(135deg, #bf5af2, #ff375f);
    box-shadow:
      0 0 0 2.5px rgba(255, 255, 255, 0.9),
      0 6px 16px -6px rgba(191, 90, 242, 0.9);
    transition: transform 0.3s var(--spring), filter 0.2s;
  }
  .shutter:hover:not(:disabled) {
    filter: brightness(1.12);
  }
  .shutter:active:not(:disabled) {
    transform: scale(0.9);
  }
  .shutter:disabled {
    opacity: 0.45;
  }
</style>
