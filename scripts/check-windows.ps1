# Runs the real app on a Windows desktop and checks what it does.
# Usage: scripts/check-windows.ps1 -App path\to\washi.exe -Out folder
# For the Blood version, add: -Data io.github.jerichosiahaya.washi-blood
param([Parameter(Mandatory)][string]$App, [Parameter(Mandatory)][string]$Out, [string]$Data = 'io.github.jerichosiahaya.washi')
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
$App = (Resolve-Path $App).Path
$saved = Join-Path $env:APPDATA "$Data\notes.json"
if (Test-Path $saved) { throw "There is already a saved note at $saved. Move it first." }

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Desk {
  public struct Rect { public int L, T, R, B; }
  public struct Point { public int X, Y; }
  delegate bool Each(IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint p);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr w, out Rect r);
  [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")] static extern IntPtr GetLong(IntPtr w, int i);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr w, uint f);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
  public static List<IntPtr> Notes(uint pid) {
    var found = new List<IntPtr>();
    EnumWindows((w, l) => { uint p; GetWindowThreadProcessId(w, out p);
      if (p == pid && IsWindowVisible(w)) { var r = Box(w); if (r.R - r.L > 200) found.Add(w); } return true; }, IntPtr.Zero);
    return found;
  }
  public static Rect Box(IntPtr w) { Rect r; GetWindowRect(w, out r); return r; }
  public static bool OnTop(IntPtr w) { return (GetLong(w, -20).ToInt64() & 8) != 0; }
  public static IntPtr At(int x, int y) { return GetAncestor(WindowFromPoint(new Point { X = x, Y = y }), 2); }
}
'@

$failed = 0
function Check($name, $ok, $detail = '') {
  if ($ok) { "PASS  $name $detail" } else { $script:failed++; "FAIL  $name $detail" }
}
function Shot($name) {
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $image = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  $g = [System.Drawing.Graphics]::FromImage($image)
  $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $image.Save((Join-Path $Out "$name.png")); $g.Dispose(); $image.Dispose()
}
function Color-At($x, $y) {
  $dot = New-Object System.Drawing.Bitmap 1, 1
  $g = [System.Drawing.Graphics]::FromImage($dot)
  $g.CopyFromScreen($x, $y, 0, 0, $dot.Size)
  $dot.GetPixel(0, 0); $g.Dispose(); $dot.Dispose()
}
function Mouse($flag) { [Desk]::mouse_event($flag, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80 }
function Click($x, $y) { [Desk]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 150; Mouse 2; Mouse 4; Start-Sleep -Milliseconds 400 }
function Open-Washi($count, [string[]]$with = @()) {
  $p = if ($with) { Start-Process $App -ArgumentList $with -PassThru } else { Start-Process $App -PassThru }
  foreach ($i in 1..60) {
    if ($p.HasExited) { throw "Washi closed with code $($p.ExitCode)" }
    if ([Desk]::Notes($p.Id).Count -ge $count) { break }
    Start-Sleep -Milliseconds 500
  }
  Start-Sleep 3
  $p
}
function Family($id) {
  $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId
  $ids = [System.Collections.Generic.List[int]]@($id)
  for ($i = 0; $i -lt $ids.Count; $i++) { $all | Where-Object ParentProcessId -eq $ids[$i] | ForEach-Object { if (-not $ids.Contains([int]$_.ProcessId)) { $ids.Add([int]$_.ProcessId) } } }
  $ids
}
# The same number as the Memory column in Task Manager.
function Measure-Washi($id, $label) {
  Start-Sleep 5
  $ids = Family $id
  $cpu = { ($ids | ForEach-Object { (Get-Process -Id $_ -ErrorAction SilentlyContinue).TotalProcessorTime.TotalSeconds } | Measure-Object -Sum).Sum }
  $before = & $cpu; Start-Sleep 10; $after = & $cpu
  $bytes = (Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object { $ids -contains $_.IDProcess } | Measure-Object WorkingSetPrivate -Sum).Sum
  'INFO  {0}: {1:N0} MB in {2} processes, {3:N2} s of processor time in 10 s idle' -f $label, ($bytes / 1MB), $ids.Count, ($after - $before)
}
function Close-Washi($p) { Family $p.Id | ForEach-Object { Stop-Process -Id $_ -Force -ErrorAction SilentlyContinue }; Start-Sleep 2 }

& {
  $p = Open-Washi 1
  $w = [Desk]::Notes($p.Id)
  Check 'one note opens' ($w.Count -eq 1)
  $w = $w[0]; $b = [Desk]::Box($w)
  Check 'starts unpinned' (-not [Desk]::OnTop($w))

  Click ($b.L + 100) ($b.T + 72); [System.Windows.Forms.SendKeys]::SendWait('Cafe vlog{ENTER}')
  Start-Sleep -Milliseconds 300
  [System.Windows.Forms.SendKeys]::SendWait('Trim the long pause{ENTER}Music softer at the end')
  Start-Sleep 2; Shot '1-typed'
  $note = (Get-Content $saved -Raw | ConvertFrom-Json).notes[0]
  Check 'typing is saved' ($note.title -eq 'Cafe vlog' -and $note.text -eq "Trim the long pause`nMusic softer at the end")

  # Drag it by the tape, 210 left and 120 up.
  [Desk]::SetCursorPos($b.L + 150, $b.T + 28) | Out-Null; Start-Sleep -Milliseconds 200; Mouse 2; Start-Sleep -Milliseconds 300
  foreach ($i in 1..30) { [Desk]::SetCursorPos($b.L + 150 - 7 * $i, $b.T + 28 - 4 * $i) | Out-Null; Start-Sleep -Milliseconds 20 }
  Mouse 4; Start-Sleep 2
  $c = [Desk]::Box($w); Shot '2-dragged'
  Check 'dragging moves it' ([Math]::Abs($c.L - $b.L + 210) -le 12 -and [Math]::Abs($c.T - $b.T + 120) -le 12) "moved $($c.L - $b.L), $($c.T - $b.T)"
  $x = $c.L + 150; $y = $c.T + 160

  $other = New-Object System.Windows.Forms.Form -Property @{ Text = 'Another app'; WindowState = 'Maximized'; BackColor = 'DarkSlateGray' }
  $other.Show(); $other.Activate(); [System.Windows.Forms.Application]::DoEvents(); Start-Sleep 1; [System.Windows.Forms.Application]::DoEvents(); Shot '3-unpinned'
  Check 'unpinned goes under another app' ([Desk]::At($x, $y) -eq $other.Handle)
  $other.Hide(); [System.Windows.Forms.Application]::DoEvents(); Start-Sleep 1

  Click ($c.L + 253) ($c.T + 47); Start-Sleep 2
  Check 'the pin puts it on top' ([Desk]::OnTop($w))
  $other.Show(); $other.Activate(); [System.Windows.Forms.Application]::DoEvents(); Start-Sleep 1; [System.Windows.Forms.Application]::DoEvents(); Shot '4-pinned'
  Check 'pinned stays over another app' ([Desk]::At($x, $y) -eq $w)
  $clear = Color-At ($c.L + 6) ($c.T + 6); $paper = Color-At ($c.L + 150) ($c.T + 233)
  Check 'the margin is see-through' ($clear.R -eq 47 -and $clear.G -eq 79 -and $clear.B -eq 79) "$($clear.R),$($clear.G),$($clear.B)"
  Check 'the paper is drawn' ($paper.R -gt 215 -and $paper.G -gt 150 -and $paper.B -gt 150) "$($paper.R),$($paper.G),$($paper.B)"
  $other.Close(); [System.Windows.Forms.Application]::DoEvents()
  Measure-Washi $p.Id '1 note'

  # Stop it the hard way, as a crash would.
  Close-Washi $p
  $p = Open-Washi 1; $w = [Desk]::Notes($p.Id)[0]; $d = [Desk]::Box($w); Shot '5-reopened'
  Check 'comes back in the same place' ($d.L -eq $c.L -and $d.T -eq $c.T)
  Check 'comes back pinned' ([Desk]::OnTop($w))
  $again = (Get-Content $saved -Raw | ConvertFrom-Json).notes[0]
  Check 'comes back with its words' ($again.title -eq 'Cafe vlog' -and $again.text -eq $note.text)
  $second = Start-Process $App -PassThru; Start-Sleep 4
  Check 'a second start does not open a second note' ($second.HasExited -and [Desk]::Notes($p.Id).Count -eq 1)
  Close-Washi $p

  $p = Open-Washi 8 '--test-notes'; Shot '6-eight-notes'
  Check 'the memory test opens 8 notes' ([Desk]::Notes($p.Id).Count -eq 8)
  Measure-Washi $p.Id '8 notes'
  Close-Washi $p
} | Tee-Object (Join-Path $Out 'result.txt')
if ($failed) { throw "$failed checks failed" }
