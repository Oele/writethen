export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
cat > /c/look/ask.cs <<'C'
using System; using System.Runtime.InteropServices; using System.Text;
class A {
  [StructLayout(LayoutKind.Sequential)] struct P { public uint size; public IntPtr owner, mode, names, dc; public uint flags, flags2, excl, ranges, max; public IntPtr list; public uint min, maxp, copies; public IntPtr inst, templ, call; public uint pages; public IntPtr tabs; public uint start, result; }
  [DllImport("comdlg32.dll", CharSet = CharSet.Unicode)] static extern int PrintDlgExW(ref P p);
  [DllImport("user32.dll")] static extern IntPtr GetDesktopWindow();
  static void Main() { Console.OutputEncoding = Encoding.UTF8;
    foreach (uint f in new uint[] { 0x400, 0x408 }) { var p = new P(); p.size = (uint)Marshal.SizeOf(typeof(P)); p.owner = GetDesktopWindow(); p.flags = f; p.start = 0xffffffff;
      int r = PrintDlgExW(ref p); Console.WriteLine("flags {0:x}: size {1} result {2:x8} mode {3} names {4}", f, p.size, r, p.mode != IntPtr.Zero, p.names != IntPtr.Zero); } } }
C
N=/c/Windows/Microsoft.NET/Framework64/v4.0.30319/csc.exe; $N /nologo /platform:x64 '/out:C:\Users\Public\ask.exe' 'C:\look\ask.cs'
echo "as the runner:"; /c/Users/Public/ask.exe
t <<'H'
run cmd.exe /c "C:\Users\Public\ask.exe > C:\Users\Public\ask.txt"
wait 3
click 190 374
wait 0.3
type 2-3
wait 0.4
shot c1
press front :: Afdrukken
wait 3
type Bereik⏎
wait 3
shot c2
H
echo "as truus:"; cat /c/Users/Public/ask.txt
cp /c/Users/truus/Documents/Bereik*.pdf .

exit 0
