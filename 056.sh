export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Get-Process WriteThen | Select -First 1 Id | Out-String'
cat > /c/look/dlg.cs <<'C'
using System; using System.Runtime.InteropServices; using System.Text;
[ComImport, Guid("5852A2C3-6530-11D1-B6A3-0000F8757BF9"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface ICall { [PreserveSig] int InitDone(); [PreserveSig] int SelectionChange(); [PreserveSig] int HandleMessage(IntPtr w, uint m, IntPtr a, IntPtr b, out IntPtr r); }
[ComVisible(true), ClassInterface(ClassInterfaceType.None)] class Call : ICall { public int InitDone() { return 1; } public int SelectionChange() { return 1; } public int HandleMessage(IntPtr w, uint m, IntPtr a, IntPtr b, out IntPtr r) { r = IntPtr.Zero; return 1; } }
class A {
  [StructLayout(LayoutKind.Sequential)] struct P { public uint size; public IntPtr owner, mode, names, dc; public uint flags, flags2, excl, ranges, max; public IntPtr list; public uint min, maxp, copies; public IntPtr inst, templ, call; public uint pages; public IntPtr tabs; public uint start, result; }
  [DllImport("comdlg32.dll", CharSet = CharSet.Unicode)] static extern int PrintDlgExW(ref P p);
  [DllImport("user32.dll")] static extern IntPtr GetDesktopWindow();
  [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
  [DllImport("kernel32.dll")] static extern IntPtr GlobalLock(IntPtr m); [DllImport("kernel32.dll")] static extern bool GlobalUnlock(IntPtr m);
  static string Show(IntPtr g) { if (g == IntPtr.Zero) return "none"; var d = GlobalLock(g); string s = string.Format("fields {0:x} orientation {1} paper {2} {3}x{4}", Marshal.ReadInt32(d, 72), Marshal.ReadInt16(d, 76), Marshal.ReadInt16(d, 78), Marshal.ReadInt16(d, 82), Marshal.ReadInt16(d, 80)); GlobalUnlock(g); return s; }
  [STAThread] static void Main(string[] a) { SetProcessDPIAware(); var log = new System.IO.StreamWriter("C:\\Users\\Public\\dlg.txt", true); log.AutoFlush = true;
    var f = new System.Windows.Forms.Form(); f.Text = "Proef"; f.Show();
    var p = new P(); p.size = (uint)Marshal.SizeOf(typeof(P)); p.owner = f.Handle; p.flags = 0x408; p.start = 0xffffffff; int r = PrintDlgExW(ref p);
    log.WriteLine("{0}: usual {1:x8} {2}", a[0], r, Show(p.mode));
    var d = GlobalLock(p.mode); Marshal.WriteInt32(d, 72, (Marshal.ReadInt32(d, 72) & ~0x1000c) | 3); Marshal.WriteInt16(d, 76, 2); Marshal.WriteInt16(d, 78, 9);
    if (a[0].Contains("name")) { var n = Encoding.Unicode.GetBytes("A4\0"); Marshal.WriteInt32(d, 72, Marshal.ReadInt32(d, 72) | 0x10000); Marshal.Copy(n, 0, (IntPtr)(d.ToInt64() + 102), n.Length); Marshal.WriteInt16(d, 80, 2970); Marshal.WriteInt16(d, 82, 2100); }
    GlobalUnlock(p.mode);
    p.flags = 0x40000 | 4 | 0x800000 | 0x100000; if (a[0].Contains("nopages")) p.flags |= 8;
    var ranges = Marshal.AllocHGlobal(160); Marshal.WriteInt32(ranges, 0, 1); Marshal.WriteInt32(ranges, 4, 5); p.list = ranges; p.ranges = 1; p.max = 20; p.min = 1; p.maxp = 5; p.copies = 1;
    if (a[0].Contains("call")) p.call = Marshal.GetComInterfaceForObject(new Call(), typeof(ICall));
    log.WriteLine("  given " + Show(p.mode)); r = PrintDlgExW(ref p); log.WriteLine("  result {0:x8} action {1} {2}", r, p.result, Show(p.mode)); } }
C
N=/c/Windows/Microsoft.NET/Framework64/v4.0.30319/csc.exe; $N /nologo /target:winexe /platform:x64 /r:System.Windows.Forms.dll '/out:C:\Users\Public\dlg.exe' 'C:\look\dlg.cs'
: > /c/Users/Public/dlg.txt; ps "icacls C:\Users\Public\dlg.txt /grant 'Users:F'" | tail -1
ps '(Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion") | Select CurrentBuild,UBR,ProductName | Format-List | Out-String; (Get-Item C:\Windows\System32\comdlg32.dll).VersionInfo.FileVersion; Get-ChildItem C:\Windows\PrintDialog,C:\Windows\SystemApps\*Print* -ErrorAction Ignore | Select FullName | Format-Table -HideTableHeaders | Out-String -Width 200'
t <<'H'
run C:\Users\Public\dlg.exe plain
wait 4
wins
shot k1
press front :: Afdrukken
wait 1.5
key esc
wait 1
run C:\Users\Public\dlg.exe name
wait 4
shot k2
press front :: Afdrukken
wait 1.5
key esc
wait 1
run C:\Users\Public\dlg.exe call
wait 4
wins
shot k3
press front :: Afdrukken
wait 1.5
key esc
H
cat /c/Users/Public/dlg.txt

exit 0
