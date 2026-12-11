<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import Check from "@lucide/svelte/icons/check";
  import Bell from "@lucide/svelte/icons/bell";
  import Timer from "@lucide/svelte/icons/timer";
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import ScanText from "@lucide/svelte/icons/scan-text";
  import MoonStar from "@lucide/svelte/icons/moon-star";
  import Coffee from "@lucide/svelte/icons/coffee";
  import Copy from "@lucide/svelte/icons/copy";
  import Info from "@lucide/svelte/icons/info";
  import Download from "@lucide/svelte/icons/download";
  import CalendarClock from "@lucide/svelte/icons/calendar-clock";
  import BatteryLow from "@lucide/svelte/icons/battery-low";
  import PlugZap from "@lucide/svelte/icons/plug-zap";
  import Eye from "@lucide/svelte/icons/eye";
  import Wifi from "@lucide/svelte/icons/wifi";
  import WifiOff from "@lucide/svelte/icons/wifi-off";
  import X from "@lucide/svelte/icons/x";
  import type { ToastData } from "./state.svelte";

  let { t, compact = false, ondismiss }: { t: ToastData; compact?: boolean; ondismiss?: () => void } = $props();

  const icons = {
    check: Check,
    bell: Bell,
    timer: Timer,
    alert: CircleAlert,
    scan: ScanText,
    moon: MoonStar,
    coffee: Coffee,
    copy: Copy,
    info: Info,
    download: Download,
    calendar: CalendarClock,
    battery: BatteryLow,
    plug: PlugZap,
    eye: Eye,
    wifi: Wifi,
    wifioff: WifiOff,
  };
  const Icon = $derived(icons[t.icon] ?? Info);
</script>

<div class="toast" class:compact data-tone={t.tone ?? "accent"}>
  <span class="badge"><Icon size={compact ? 14 : 16} strokeWidth={2.2} /></span>
  <div class="text">
    <div class="title">{tr(t.title)}</div>
    {#if t.body}<div class="body">{t.body}</div>{/if}
  </div>
  {#if ondismiss}
    <button class="icon-btn close" title={tr("Tutup")} onclick={ondismiss}><X size={13} strokeWidth={2.2} /></button>
  {/if}
</div>

<style>
  .toast {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 64px;
    padding: 6px 20px 8px 18px;
  }
  .toast.compact {
    height: auto;
    padding: 8px 8px 8px 10px;
    border-radius: 12px;
    background: var(--fill-3);
    border: 0.5px solid var(--hair);
  }
  .badge {
    --c: var(--accent);
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 20%, transparent);
  }
  .compact .badge {
    width: 26px;
    height: 26px;
  }
  [data-tone="green"] .badge {
    --c: var(--green);
  }
  [data-tone="orange"] .badge {
    --c: var(--orange);
  }
  [data-tone="red"] .badge {
    --c: var(--red);
  }
  .text {
    min-width: 0;
    flex: 1;
  }
  .title {
    font-weight: 600;
    font-size: 13.5px;
    letter-spacing: -0.01em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .body {
    font-size: 12px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .close {
    width: 24px;
    height: 24px;
  }
</style>
