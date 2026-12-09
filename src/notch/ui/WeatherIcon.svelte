<script lang="ts">
  import Sun from "@lucide/svelte/icons/sun";
  import Moon from "@lucide/svelte/icons/moon";
  import CloudSun from "@lucide/svelte/icons/cloud-sun";
  import CloudMoon from "@lucide/svelte/icons/cloud-moon";
  import Cloud from "@lucide/svelte/icons/cloud";
  import CloudFog from "@lucide/svelte/icons/cloud-fog";
  import CloudDrizzle from "@lucide/svelte/icons/cloud-drizzle";
  import CloudRain from "@lucide/svelte/icons/cloud-rain";
  import CloudLightning from "@lucide/svelte/icons/cloud-lightning";
  import CloudSnow from "@lucide/svelte/icons/cloud-snow";
  import CloudHail from "@lucide/svelte/icons/cloud-hail";
  import type { WeatherIcon } from "../../lib/weather";

  let { icon, size = 16 }: { icon: WeatherIcon; size?: number } = $props();
  const map = {
    sun: Sun,
    moon: Moon,
    "cloud-sun": CloudSun,
    "cloud-moon": CloudMoon,
    cloud: Cloud,
    fog: CloudFog,
    drizzle: CloudDrizzle,
    rain: CloudRain,
    storm: CloudLightning,
    snow: CloudSnow,
    sleet: CloudHail,
  };
  const Icon = $derived(map[icon] ?? Cloud);
</script>

<Icon {size} strokeWidth={2} />
