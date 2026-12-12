// Tiruan Tauri untuk memotret tampilan di browser tersembunyi dengan data contoh.
(() => {
  const M = window.__MOCK || { settings: {}, data: {} };
  const D = M.data || {};
  const now = Date.now();
  const d = new Date();
  const today = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  const art =
    "data:image/svg+xml," +
    encodeURIComponent(
      '<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ff7a59"/><stop offset="1" stop-color="#7b2ff7"/></linearGradient></defs><rect width="120" height="120" fill="url(#g)"/><circle cx="84" cy="38" r="18" fill="#ffd27a"/></svg>',
    );
  const lyricLines = ["Angin sore menyapa jendela", "Lampu kota mulai menyala", "Langkah pelan menuju rumah", "Cerita hari ini selesai", "Esok kita mulai lagi", "Di bawah langit yang sama"];
  const lrc = lyricLines.map((t, i) => `[00:${String(i * 3).padStart(2, "0")}.00] ${t}`).join("\n");
  const icsDate = (off, h) => {
    const x = new Date(now + off * 86400000);
    return `${x.getFullYear()}${String(x.getMonth() + 1).padStart(2, "0")}${String(x.getDate()).padStart(2, "0")}T${String(h).padStart(2, "0")}0000`;
  };
  const ics = [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    ...[
      [0, 9, "Rapat koordinasi mingguan tim statistik"],
      [0, 14, "Presentasi laporan"],
      [0, 23, "Telepon keluarga"],
      [1, 10, "Dokter gigi"],
      [4, 8, "Upacara"],
    ].flatMap(([off, h, s], i) => ["BEGIN:VEVENT", `UID:e${i}`, `DTSTART:${icsDate(off, h)}`, `DTEND:${icsDate(off, Math.min(23, h + 1))}`, `SUMMARY:${s}`, "LOCATION:Ruang rapat lantai 2", "END:VEVENT"]),
    "END:VCALENDAR",
  ].join("\r\n");
  const met = () => ({
    properties: {
      timeseries: Array.from({ length: 12 }, (_, i) => ({
        time: new Date(Math.floor(now / 3600000) * 3600000 + i * 3600000).toISOString(),
        data: {
          instant: { details: { air_temperature: 26 + (i % 3) } },
          next_1_hours: { summary: { symbol_code: ["rain", "partlycloudy_night", "cloudy", "clearsky_day", "heavyrainandthunder"][i % 5] }, details: { precipitation_amount: 0.4 } },
        },
      })),
    },
  });
  const files = {
    settings: { language: "id", ...(D.calendar === false ? {} : { icalUrl: "https://contoh.invalid/kalender.ics" }), ...M.settings },
    todos:
      D.todos === false
        ? []
        : [
            { id: "a", text: "Kirim laporan bulanan ke kepala kantor sebelum jam tiga sore", done: false, day: today },
            { id: "b", text: "Beli galon air", done: false, day: today },
            { id: "c", text: "Olahraga 30 menit", done: true, day: today },
            { id: "d", text: "Balas email Pak Budi", done: false, day: today },
          ],
    water: { day: today, count: 3 },
    shortcuts: D.shortcuts ?? null,
    notes:
      D.notes === false
        ? []
        : [
            { id: "n1", text: "Ide pameran:\n- stan interaktif\n- video panduan 2 menit\n- kuis berhadiah", color: "#ffd60a", updated: now },
            { id: "n2", text: "Nomor penting", color: "#ff375f", updated: now },
            { id: "n3", text: "Belanja", color: "#30d158", updated: now },
          ],
    shelf: [
      { path: "C:\\Contoh\\Laporan keuangan triwulan keempat tahun anggaran 2026 final revisi.pdf", added: now },
      { path: "C:\\Contoh\\foto-kegiatan.jpg", added: now },
      { path: "C:\\Contoh\\data.xlsx", added: now },
      { path: "C:\\Contoh\\arsip.zip", added: now },
    ],
  };
  const mediaInfo = {
    present: !D.noMedia,
    key: "m1",
    title: D.title || "Langit Sore",
    artist: D.artist || "Contoh Cilukba",
    album: "",
    app: "Spotify",
    playing: !D.paused,
    positionMs: 4000,
    durationMs: 214000,
    updatedMs: now,
    canNext: true,
    canPrev: true,
    canSeek: true,
  };
  const handlers = {
    demo_mode: () => false,
    load_json: ({ name }) => files[name] ?? null,
    save_json: () => null,
    path_exists: ({ paths }) => paths.map(() => true),
    media_state: () => ({ info: mediaInfo, thumb: D.noMedia ? null : { key: "m1", src: art } }),
    clip_history: () => [
      "Halo, apa kabar? Jangan lupa rapat jam 9.",
      "https://github.com/contoh/repositori-dengan-nama-yang-sangat-panjang-sekali-untuk-uji-tampilan",
      "SELECT nama, nilai FROM peserta WHERE nilai > 80;",
      "0812-3456-7890",
      "Terima kasih atas bantuannya!",
    ],
    battery: () => ({ percent: D.battery ?? 87, charging: D.charging ?? true }),
    sys_stats: () => ({
      cpu: D.cpu ?? 7,
      memUsed: 5.1 * 2 ** 30,
      memTotal: 7.9 * 2 ** 30,
      diskUsed: 149.2 * 2 ** 30,
      diskTotal: 182 * 2 ** 30,
      netDown: 120000 + Math.random() * 60000,
      netUp: 4000 + Math.random() * 2000,
      uptimeS: 3 * 3600 + 24 * 60,
    }),
    fetch_text: ({ url }) => {
      let body = "{}";
      if (url.includes("met.no")) body = JSON.stringify(met());
      else if (url.includes("lrclib")) body = JSON.stringify([{ id: 1, trackName: "Langit Sore", artistName: "Contoh Cilukba", duration: 214, syncedLyrics: lrc, plainLyrics: lyricLines.join("\n") }]);
      else if (url.includes("er-api") || url.includes("frankfurter")) body = JSON.stringify({ result: "success", rates: { USD: 1, IDR: 16250, EUR: 0.92, JPY: 151, SGD: 1.34, MYR: 4.45, SAR: 3.75 } });
      else if (url.includes(".ics")) body = ics;
      else if (url.includes("open-meteo")) body = JSON.stringify({ results: [{ name: "Bengkulu", admin1: "Bengkulu", country: "Indonesia", latitude: -3.79, longitude: 102.26, timezone: "Asia/Jakarta" }] });
      return { status: 200, body };
    },
    hotkey_status: () => [
      { action: "ask", keys: "Ctrl + Alt + Spasi", ok: true },
      { action: "ocr", keys: "Ctrl + Alt + O", ok: true },
      { action: "mic", keys: "Ctrl + Alt + M", ok: true },
      { action: "record", keys: "Ctrl + Alt + R", ok: true },
      { action: "translate", keys: "Ctrl + Alt + T", ok: true },
    ],
    controls_state: () => ({
      volume: { value: 46, muted: false },
      mic: { value: 94, muted: !!D.micMuted },
      brightness: 70,
      keepAwake: false,
      wifi: true,
      bluetooth: false,
    }),
    rec_start: ({ source, transcribe }) => ({ path: "C:\\Contoh\\Music\\Cilukba\\Rekaman.wav", source, transcribe, paused: false, seconds: 0, noKey: !!D.noKey }),
    rec_stop: () => ({ path: "C:\\Contoh\\Music\\Cilukba\\Rekaman.wav", seconds: 74 }),
    rec_status: () => null,
    rec_list: () =>
      D.noRecordings
        ? []
        : [
            { path: "C:\\Contoh\\a.wav", name: "a", seconds: 754, modified: now - 3600000, hasText: true, hasSummary: true },
            { path: "C:\\Contoh\\b.wav", name: "b", seconds: 42, modified: now - 86400000, hasText: false },
            { path: "C:\\Contoh\\c.wav", name: "c", seconds: 3912, modified: now - 4 * 86400000, hasText: true },
          ],
    rec_text: () => "Selamat pagi semuanya.",
    notification_access: () => (D.notifDenied ? "denied" : "allowed"),
    set_notch_position: ({ pos }) => {
      const center = Math.min(1256, Math.max(110, pos * 1366));
      const x = Math.min(606, Math.max(0, center - 380));
      return center - x;
    },
    set_hit_rect: (args) => {
      window.__hit = args;
      return null;
    },
    api_key_status: () => ({ set: D.noKey ? false : true, hint: "AIza…1x2Y" }),
    ai_cli_status: () => [
      { provider: "claude", path: "C:\\Users\\Contoh\\AppData\\Roaming\\npm\\claude.cmd", version: "2.1.337 (Claude Code)" },
      { provider: "codex", path: "C:\\Users\\Contoh\\AppData\\Roaming\\npm\\node_modules\\@openai\\codex\\bin\\codex.exe", version: "codex-cli 0.175.0" },
    ],
    get_autostart: () => true,
    eco_state: () => D.eco ?? false,
    gemini_models: () => ["gemini-flash-latest", "gemini-pro-latest"],
    cursor_pos: () => D.cursor ?? null,
    read_clipboard: () => null,
    ai_cli_ask: () => {
      if (D.cliError) throw D.cliError;
      return D.cliAnswer ?? "Siap";
    },
    ocr_capture: () => "The meeting has been moved to Friday morning.",
    update_check: () => D.update ?? null,
    list_apps: () =>
      ["Google Chrome", "Chrome Remote Desktop", "Kalkulator", "Microsoft Word", "Microsoft Excel", "Spotify", "WhatsApp", "Visual Studio Code"].map((name) => ({ name, target: "app:" + name })),
    shortcut_icon: ({ target }) => {
      const hue = [...target].reduce((a, c) => a + c.charCodeAt(0), 0) % 360;
      return "data:image/svg+xml," + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32" rx="8" fill="hsl(${hue} 70% 55%)"/><circle cx="16" cy="16" r="7" fill="#fff"/></svg>`);
    },
    share_start: ({ paths }) => {
      if (D.shareError) throw D.shareError;
      let cells = "";
      for (let y = 0; y < 29; y++) for (let x = 0; x < 29; x++) if ((x * 7 + y * 13 + x * y) % 3 === 0) cells += `<rect x="${x}" y="${y}" width="1" height="1"/>`;
      return { url: "http://192.168.1.5:5123/abc", count: paths.length, qr: "data:image/svg+xml," + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="-2 -2 33 33" width="150" height="150"><rect x="-2" y="-2" width="33" height="33" fill="#fff"/>${cells}</svg>`) };
    },
    rec_summary: () => "Ringkasan\n- Anggaran kegiatan triwulan depan disetujui sebesar dua puluh juta rupiah\n- Pelatihan petugas diadakan minggu kedua\n- Laporan lapangan dikumpulkan tiap Jumat\n\nTugas\n- Dewi mengirim jadwal pelatihan sebelum Jumat\n- Budi memesan ruang rapat\n",
  };
  let seq = 1;
  const listeners = {};
  // Kirim kejadian dari "Rust" ke tampilan.
  window.__emit = (event, payload) => {
    for (const id of listeners[event] ?? []) window[`_${id}`]({ event, id, payload });
  };
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
    transformCallback(cb) {
      const id = seq++;
      window[`_${id}`] = cb;
      return id;
    },
    unregisterCallback() {},
    convertFileSrc: (p) => p,
    async invoke(cmd, args = {}) {
      if (cmd === "plugin:event|listen") {
        (listeners[args.event] ??= []).push(args.handler);
        return seq++;
      }
      if (cmd.startsWith("plugin:")) return null;
      (window.__calls ??= []).push([cmd, args]);
      if (cmd === "log_js") {
        console.warn("log_js", args.message);
        return null;
      }
      const h = handlers[cmd];
      return h ? h(args) : null;
    },
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
})();
