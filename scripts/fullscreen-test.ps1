# Takes the screen in Direct3D 9 exclusive full screen (or opens a plain window, as a control), does the
# Enye gesture with injected keys and reports whether the bar appeared and which key-downs reached the window.
# It needs a running Enye whose settings match the mode under test (trigger "space" or "hold"), and Windows
# PowerShell in a single-threaded apartment:
#   powershell -NoProfile -STA -File scripts\fullscreen-test.ps1 -Mode space            (control: the bar appears)
#   powershell -NoProfile -STA -File scripts\fullscreen-test.ps1 -Mode space -Exclusive (the bar must not appear)
# notification_state 3 is what Windows reports for a Direct3D program in exclusive full screen.
# The display changes mode for a few seconds. The keys are only sent if the test window has the focus.
param([string]$Mode = 'space', [switch]$Exclusive)
Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing -TypeDefinition @'
using System; using System.Collections.Generic; using System.Diagnostics; using System.Runtime.InteropServices; using System.Threading; using System.Windows.Forms;
public static class FsTest {
  [DllImport("d3d9.dll")] static extern IntPtr Direct3DCreate9(uint sdk);
  [DllImport("shell32.dll")] static extern int SHQueryUserNotificationState(out int state);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string cls, string title);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] inputs, int size);
  [StructLayout(LayoutKind.Sequential)] struct KEYBDINPUT { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit, Size = 40)] struct INPUT { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KEYBDINPUT ki; }
  [StructLayout(LayoutKind.Sequential)] struct D3DDISPLAYMODE { public uint Width, Height, RefreshRate, Format; }
  [StructLayout(LayoutKind.Sequential)] struct D3DPP { public uint BackBufferWidth, BackBufferHeight, BackBufferFormat, BackBufferCount, MultiSampleType, MultiSampleQuality, SwapEffect; public IntPtr hDeviceWindow; public int Windowed, EnableAutoDepthStencil; public uint AutoDepthStencilFormat, Flags, FullScreen_RefreshRateInHz, PresentationInterval; }
  delegate int GetAdapterDisplayModeD(IntPtr self, uint adapter, out D3DDISPLAYMODE mode);
  delegate int CreateDeviceD(IntPtr self, uint adapter, uint type, IntPtr focus, uint flags, ref D3DPP pp, out IntPtr device);
  delegate int ClearD(IntPtr self, uint count, IntPtr rects, uint flags, uint color, float z, uint stencil);
  delegate int PresentD(IntPtr self, IntPtr a, IntPtr b, IntPtr c, IntPtr d);
  delegate uint ReleaseD(IntPtr self);
  static T Fn<T>(IntPtr obj, int index) { IntPtr fn = Marshal.ReadIntPtr(Marshal.ReadIntPtr(obj), index * IntPtr.Size); return (T)(object)Marshal.GetDelegateForFunctionPointer(fn, typeof(T)); }
  static void Key(ushort vk, bool down) { var i = new INPUT[1]; i[0].type = 1; i[0].ki.vk = vk; i[0].ki.flags = down ? 0u : 2u; SendInput(1, i, 40); }
  static int firstSeen = -1, lastSeen = -1, atRelease = -1; static Stopwatch gesture;
  static bool BarVisible() { IntPtr bar = FindWindowW("EnyeBar", null); return bar != IntPtr.Zero && IsWindowVisible(bar); }
  static void Render(IntPtr dev, int ms) {
    var clock = Stopwatch.StartNew();
    while (clock.ElapsedMilliseconds < ms) {
      if (gesture != null) { bool v = BarVisible(); if (v && firstSeen < 0) firstSeen = (int)gesture.ElapsedMilliseconds; if (v) lastSeen = (int)gesture.ElapsedMilliseconds; }
      if (dev != IntPtr.Zero) { Fn<ClearD>(dev, 43)(dev, 0, IntPtr.Zero, 1, 0xFF203040, 1f, 0); Fn<PresentD>(dev, 17)(dev, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero); }
      Application.DoEvents(); Thread.Sleep(4);
    }
  }
  public static string Run(bool exclusive, string mode) {
    var form = new Form { FormBorderStyle = FormBorderStyle.None, TopMost = true, KeyPreview = true, Text = "Enye full-screen test", StartPosition = FormStartPosition.Manual, Left = 200, Top = 200, Width = 640, Height = 360 };
    var downs = new List<int>();
    form.KeyDown += (s, e) => downs.Add(e.KeyValue);
    form.Show(); Application.DoEvents();
    Key(0xE8, false); SetForegroundWindow(form.Handle); form.Activate(); Render(IntPtr.Zero, 300);
    IntPtr d3d = IntPtr.Zero, dev = IntPtr.Zero; int hr = 0; string screen = "window";
    if (exclusive) {
      d3d = Direct3DCreate9(32);
      D3DDISPLAYMODE current; Fn<GetAdapterDisplayModeD>(d3d, 8)(d3d, 0, out current);
      var pp = new D3DPP { BackBufferWidth = current.Width, BackBufferHeight = current.Height, BackBufferFormat = current.Format, BackBufferCount = 1, SwapEffect = 1, hDeviceWindow = form.Handle, Windowed = 0, FullScreen_RefreshRateInHz = current.RefreshRate, PresentationInterval = 1 };
      hr = Fn<CreateDeviceD>(d3d, 16)(d3d, 0, 1, form.Handle, 0x20, ref pp, out dev);
      screen = current.Width + "x" + current.Height + "@" + current.RefreshRate;
    }
    Render(dev, 1500);
    int state; SHQueryUserNotificationState(out state);
    bool foreground = GetForegroundWindow() == form.Handle;
    bool bar = false;
    if (foreground && (!exclusive || dev != IntPtr.Zero)) {
      downs.Clear(); firstSeen = -1; lastSeen = -1; gesture = Stopwatch.StartNew();
      if (mode == "space") { Key(0x4E, true); Render(dev, 80); Key(0x20, true); Render(dev, 800); Key(0x20, false); Key(0x4E, false); }
      else { Key(0x41, true); for (int i = 0; i < 30; i++) { Render(dev, 33); Key(0x41, true); } Key(0x41, false); }
      bar = firstSeen >= 0; int released = (int)gesture.ElapsedMilliseconds; gesture = null; atRelease = released;
      Render(dev, 300);
    }
    string keys = string.Join(",", downs.ConvertAll(k => k == 0x20 ? "Space" : k == 8 ? "Backspace" : k == 0xE7 ? "inserted-character" : ((char)k).ToString()).ToArray());
    if (dev != IntPtr.Zero) Fn<ReleaseD>(dev, 2)(dev);
    if (d3d != IntPtr.Zero) Fn<ReleaseD>(d3d, 2)(d3d);
    form.Close(); Application.DoEvents();
    return string.Format("mode={0} screen={1} device=0x{2:X8} notification_state={3} foreground={4} bar_appeared={5} (seen from {8} to {9} ms, keys released at {10} ms) key_downs_received={6} [{7}]", mode, exclusive ? "EXCLUSIVE " + screen : screen, hr, state, foreground, bar, downs.Count, keys.Length > 40 ? keys.Substring(0, 40) + "…" : keys, firstSeen, lastSeen, atRelease);
  }
}
'@
[FsTest]::Run($Exclusive.IsPresent, $Mode)
