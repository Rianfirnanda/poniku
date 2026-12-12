param([int]$Irisan = 4, [int]$Panjang = 15, [int]$Teratas = 8)
# Ukur beban nyata Cilukba yang sedang berjalan lewat siklus CPU (QueryThreadCycleTime /
# QueryProcessCycleTime). Beda dengan TotalProcessorTime: itu dicuplik per detak jam (15,6 ms)
# sehingga bisa meleset untuk utas yang bangun sebentar-sebentar; siklus dihitung tepat saat
# berpindah utas. Hasilnya persen dari SATU inti, per jenis proses dan per utas Rust.
#
#   powershell -File scripts/perf/ukur-siklus.ps1 -Irisan 4 -Panjang 15
#
# Supaya angkanya bisa dibandingkan: ukur saat laptop tenang (CPU total di bawah ~30%),
# kursor diam, dan versi yang dibandingkan diberi waktu tenang yang sama setelah dijalankan.
# Dalam keadaan laptop penuh angkanya membengkak (dan mode hemat otomatis ikut menyala).
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Diagnostics;
public static class Siklus {
  [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint access, bool inherit, uint tid);
  [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
  [DllImport("kernel32.dll")] static extern bool QueryThreadCycleTime(IntPtr h, out ulong cycles);
  [DllImport("kernel32.dll")] static extern bool QueryProcessCycleTime(IntPtr h, out ulong cycles);
  [DllImport("kernel32.dll")] static extern IntPtr GetCurrentThread();
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
  public static ulong Utas(int tid) { IntPtr h = OpenThread(0x0800, false, (uint)tid); if (h == IntPtr.Zero) return 0; ulong c; bool ok = QueryThreadCycleTime(h, out c); CloseHandle(h); return ok ? c : 0; }
  public static ulong Proses(int pid) { IntPtr h = OpenProcess(0x1000, false, (uint)pid); if (h == IntPtr.Zero) return 0; ulong c; bool ok = QueryProcessCycleTime(h, out c); CloseHandle(h); return ok ? c : 0; }
  // Siklus per detik saat satu utas berputar penuh; dipakai mengubah siklus menjadi persen satu inti.
  public static double Frekuensi() {
    double best = 0;
    // Prioritas tertinggi agar tidak disela proses lain saat laptop sibuk; siklus dihitung per utas.
    var pc = Process.GetCurrentProcess(); var oldClass = pc.PriorityClass; var oldPrio = System.Threading.Thread.CurrentThread.Priority;
    try { pc.PriorityClass = ProcessPriorityClass.High; System.Threading.Thread.CurrentThread.Priority = System.Threading.ThreadPriority.Highest; } catch { }
    for (int i = 0; i < 6; i++) {
      IntPtr h = GetCurrentThread(); ulong c0, c1; QueryThreadCycleTime(h, out c0);
      Stopwatch sw = Stopwatch.StartNew(); while (sw.ElapsedMilliseconds < 350) { }
      QueryThreadCycleTime(h, out c1);
      double f = (c1 - c0) / sw.Elapsed.TotalSeconds; if (f > best) best = f;
    }
    try { pc.PriorityClass = oldClass; System.Threading.Thread.CurrentThread.Priority = oldPrio; } catch { }
    return best;
  }
}
"@
$all = Get-CimInstance Win32_Process
$root = $all | Where-Object { $_.Name -eq 'cilukba.exe' } | Select-Object -First 1
if (-not $root) { Write-Output "Cilukba tidak berjalan"; exit 1 }
$born = @{}; foreach ($p in $all) { $born[[int]$p.ProcessId] = $p.CreationDate }
$ids = New-Object System.Collections.Generic.HashSet[int]
[void]$ids.Add([int]$root.ProcessId)
$changed = $true
while ($changed) {
  $changed = $false
  foreach ($p in $all) {
    $pp = [int]$p.ParentProcessId
    if ($ids.Contains($pp) -and -not $ids.Contains([int]$p.ProcessId) -and $p.CreationDate -ge $born[$pp]) { [void]$ids.Add([int]$p.ProcessId); $changed = $true }
  }
}
$kind = @{}
foreach ($p in $all) { if ($ids.Contains([int]$p.ProcessId)) { $kind[[int]$p.ProcessId] = if ($p.Name -eq 'cilukba.exe') { 'cilukba (Rust)' } elseif ($p.CommandLine -match '--type=([a-z\-]+)') { $matches[1] } else { 'webview-browser' } } }
$rootId = [int]$root.ProcessId
$freq = [Siklus]::Frekuensi()
"cilukba PID $rootId, versi {0}, mulai {1:HH:mm:ss}; 1 inti = {2:N2} GHz (hasil kalibrasi)" -f (Get-Item $root.ExecutablePath).VersionInfo.ProductVersion, $root.CreationDate, ($freq / 1e9)
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Kur4 { [StructLayout(LayoutKind.Sequential)] public struct P { public int X, Y; } [DllImport("user32.dll")] public static extern bool GetCursorPos(out P p); }
"@
function Kursor { $p = New-Object Kur4+P; [void][Kur4]::GetCursorPos([ref]$p); $p }
function Ambil {
  $r = @{ Proses = @{}; Utas = @{} }
  foreach ($id in $ids) { $r.Proses[$id] = [Siklus]::Proses($id) }
  $pr = Get-Process -Id $rootId -ErrorAction SilentlyContinue
  if ($pr) { foreach ($t in $pr.Threads) { $r.Utas[$t.Id] = [Siklus]::Utas($t.Id) } }
  $r
}
$hasil = @()
for ($k = 1; $k -le $Irisan; $k++) {
  $a = Ambil; $t0 = [Diagnostics.Stopwatch]::StartNew(); $c0 = Kursor; $gerak = 0; $prev = $c0
  while ($t0.Elapsed.TotalSeconds -lt $Panjang) {
    Start-Sleep -Milliseconds 500
    $c = Kursor; $gerak += [math]::Abs($c.X - $prev.X) + [math]::Abs($c.Y - $prev.Y); $prev = $c
  }
  $b = Ambil; $dt = $t0.Elapsed.TotalSeconds
  $per = @{}; $tot = 0.0
  foreach ($id in $b.Proses.Keys) { if ($a.Proses.ContainsKey($id) -and $b.Proses[$id] -ge $a.Proses[$id]) { $pct = 100 * ($b.Proses[$id] - $a.Proses[$id]) / ($freq * $dt); $tot += $pct; $n = $kind[$id]; if ($per.ContainsKey($n)) { $per[$n] += $pct } else { $per[$n] = $pct } } }
  $utas = @{}
  foreach ($tid in $b.Utas.Keys) { if ($a.Utas.ContainsKey($tid) -and $a.Utas[$tid] -gt 0 -and $b.Utas[$tid] -ge $a.Utas[$tid]) { $utas[$tid] = 100 * ($b.Utas[$tid] - $a.Utas[$tid]) / ($freq * $dt) } }
  $hasil += [pscustomobject]@{ No = $k; Gerak = $gerak; Total = $tot; Per = $per; Utas = $utas; Detik = $dt }
  "{0,2}  {1,5:N1} dtk  kursor bergerak {2,5} px  CPU {3,5:N2}% dari satu inti  (Rust {4:N2}%)" -f $k, $dt, $gerak, $tot, $per['cilukba (Rust)']
}
"--- rata-rata semua irisan ($($hasil.Count)) ---"
"total seluruh proses Cilukba: {0:N2}% dari satu inti" -f (($hasil | Measure-Object Total -Average).Average)
$jenis = @{}; foreach ($h in $hasil) { foreach ($n in $h.Per.Keys) { $jenis[$n] = [double]$jenis[$n] + $h.Per[$n] } }
$jenis.GetEnumerator() | Sort-Object Value -Descending | ForEach-Object { "      {0,-18} {1,5:N2}%" -f $_.Key, ($_.Value / $hasil.Count) }
"--- utas Rust teratas (rata-rata, % satu inti) ---"
$tt = @{}; foreach ($h in $hasil) { foreach ($t in $h.Utas.Keys) { $tt[$t] = [double]$tt[$t] + $h.Utas[$t] } }
$tt.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First $Teratas | ForEach-Object { "      TID {0,6}  {1,6:N3}%" -f $_.Key, ($_.Value / $hasil.Count) }
"jumlah utas Rust: $($hasil[-1].Utas.Count)"
