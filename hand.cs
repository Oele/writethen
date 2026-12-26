// Hands and eyes for a look at a program on Windows: real keys and the real mouse, pictures of the screen, and what
// stands on it as UI Automation tells it. Each line of the input is one thing to do.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Automation;

static class Hand {
    [StructLayout(LayoutKind.Sequential)] struct MouseInput { public int dx, dy; public int data; public uint flags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] struct KeyInput { public ushort vk, scan; public uint flags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Explicit)] struct Either { [FieldOffset(0)] public MouseInput mi; [FieldOffset(0)] public KeyInput ki; }
    [StructLayout(LayoutKind.Sequential)] struct Input { public uint type; public Either u; }
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int L, T, R, B; }
    [StructLayout(LayoutKind.Sequential)] struct Point2 { public int X, Y; }
    delegate bool Each(IntPtr window, IntPtr what);
    [DllImport("user32.dll", SetLastError = true)] static extern uint SendInput(uint n, Input[] all, int size);
    [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr how);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] static extern bool GetCursorPos(out Point2 at);
    [DllImport("user32.dll")] static extern int GetSystemMetrics(int which);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr what);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Each each, IntPtr what);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int most);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int most);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect at);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr window, int how);
    [DllImport("user32.dll")] static extern bool MoveWindow(IntPtr window, int x, int y, int w, int h, bool draw);
    [DllImport("user32.dll")] static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr window);
    [DllImport("user32.dll")] static extern uint GetDpiForSystem();
    [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint what, uint n, IntPtr to, uint how);
    [DllImport("user32.dll")] static extern bool AttachThreadInput(uint one, uint other, bool on);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr window);
    static void ToFront(IntPtr window) {
        SystemParametersInfo(0x2001, 0, IntPtr.Zero, 0);
        if (IsIconic(window)) ShowWindow(window, 9);
        uint id, front = GetWindowThreadProcessId(GetForegroundWindow(), out id), own = GetCurrentThreadId();
        AttachThreadInput(own, front, true); SetForegroundWindow(window); AttachThreadInput(own, front, false);
        Pause(0.3);
        if (GetForegroundWindow() != window) Console.WriteLine("HAND: not in front");
    }
    [DllImport("user32.dll")] static extern int MapVirtualKey(int code, int how);
    [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr window, int which, out int value, int size);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettings(ref DevMode mode, int how);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettings(string device, int n, ref DevMode mode);
    [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint flags, ref uint paths, byte[] path, ref uint modes, byte[] mode, IntPtr top);
    [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(byte[] what);
    [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(byte[] what);
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct DevMode {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string device;
        public ushort spec, driver, size, extra; public uint fields;
        public int x, y; public uint orientation, output; public short color, duplex, yres, tt, collate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string form;
        public ushort logpixels; public uint bpp, width, height, flags, frequency;
        public uint a, b, c, d, e, f, g, h;
    }

    static void Pause(double seconds) { Thread.Sleep((int)(seconds * 1000)); }
    static void Send(params Input[] all) { if (SendInput((uint)all.Length, all, Marshal.SizeOf(typeof(Input))) != all.Length) Console.WriteLine("HAND: keys or mouse refused " + Marshal.GetLastWin32Error()); }
    static Input Mouse(uint flags, int data = 0) { var one = new Input { type = 0 }; one.u.mi = new MouseInput { flags = flags, data = data }; return one; }
    static readonly HashSet<int> Far = new HashSet<int> { 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2D, 0x2E, 0x5B, 0x5C, 0x5D, 0xA5, 0x2C, 0x90 };
    static Input Key(int vk, bool up) {
        var one = new Input { type = 1 };
        one.u.ki = new KeyInput { vk = (ushort)vk, scan = (ushort)MapVirtualKey(vk, 0), flags = (up ? 2u : 0) | (Far.Contains(vk) ? 1u : 0) };
        return one;
    }

    // Hands
    static void Move(int x, int y) {
        Point2 from; GetCursorPos(out from);
        for (int n = 1; n <= 10; n++) { SetCursorPos(from.X + (x - from.X) * n / 10, from.Y + (y - from.Y) * n / 10); Send(Mouse(1)); Pause(0.012); }
        SetCursorPos(x, y);
    }
    static void Click(int x, int y, int times = 1, bool right = false) {
        Move(x, y); Pause(0.08);
        for (int n = 0; n < times; n++) { Send(Mouse(right ? 8u : 2u)); Pause(0.04); Send(Mouse(right ? 16u : 4u)); Pause(0.06); }
    }
    static readonly Dictionary<string, int> Codes = new Dictionary<string, int> {
        {"enter",13},{"tab",9},{"esc",27},{"back",8},{"space",32},{"left",37},{"up",38},{"right",39},{"down",40},{"home",36},{"end",35},{"pgup",33},{"pgdn",34},{"del",46},{"ins",45},
        {"ctrl",17},{"shift",16},{"alt",18},{"altgr",0xA5},{"win",0x5B},{"menu",0x5D},{"prtsc",0x2C},
        {";",0xBA},{"=",0xBB},{",",0xBC},{"-",0xBD},{".",0xBE},{"/",0xBF},{"`",0xC0},{"[",0xDB},{"\\",0xDC},{"]",0xDD},{"'",0xDE},{"num+",0x6B},{"num-",0x6D},{"num0",0x60} };
    static int Code(string name) {
        int code;
        if (Codes.TryGetValue(name, out code)) return code;
        if (name.Length == 1) return char.ToUpperInvariant(name[0]);
        int f; if (name[0] == 'f' && int.TryParse(name.Substring(1), out f)) return 0x6F + f;
        throw new Exception("no key " + name);
    }
    static void Press(string words) {
        var codes = (words.EndsWith("++") ? words.Substring(0, words.Length - 2).Split('+').Concat(new[] { "=" }) : words.Split('+')).Select(Code).ToArray();
        foreach (int code in codes) { Send(Key(code, false)); Pause(0.015); }
        foreach (int code in codes.Reverse()) { Send(Key(code, true)); Pause(0.01); }
    }
    // A keyboard as sold in the Netherlands: US International, where ' " ` ~ ^ wait for the next letter.
    const string Bare = "abcdefghijklmnopqrstuvwxyz0123456789 ;=,-./`[\\]'";
    const string Up = "!1@2#3$4%5^6&7*8(9)0:;+=<,_->.?/~`{[|\\}]\"'";
    static readonly Dictionary<char, string> Dead = new Dictionary<char, string> {
        {'é',"' e"},{'É',"' E"},{'á',"' a"},{'ó',"' o"},{'í',"' i"},{'ú',"' u"},{'ç',"' c"},{'ë',"\" e"},{'Ë',"\" E"},{'ï',"\" i"},{'ö',"\" o"},{'ü',"\" u"},{'ä',"\" a"},
        {'è',"` e"},{'à',"` a"},{'ê',"^ e"},{'î',"^ i"},{'ñ',"~ n"} };
    static void Sign(char c, double gap) {
        if (c >= 'A' && c <= 'Z') Press("shift+" + char.ToLowerInvariant(c));
        else if (c == ' ') Press("space");
        else if (c == '€') Press("altgr+5");
        else if (Bare.IndexOf(c) >= 0) Press(c.ToString());
        else {
            int at = -1; for (int n = 0; n < Up.Length; n += 2) if (Up[n] == c) at = n;
            if (at < 0) { Console.WriteLine("HAND: cannot type " + c); return; }
            string below = Up[at + 1].ToString();
            Send(Key(16, false)); Pause(0.01); Send(Key(Code(below), false)); Pause(0.015); Send(Key(Code(below), true)); Send(Key(16, true));
        }
        Pause(gap);
    }
    static void Type(string words, double gap) {
        for (int n = 0; n < words.Length; n++) {
            char c = words[n]; string two;
            if (c == '\u23CE') { Press("enter"); Pause(gap); }
            else if (c == '\u21E5') { Press("tab"); Pause(gap); }
            else if (Dead.TryGetValue(c, out two)) { Sign(two[0], gap); Sign(two[2], gap); }
            else {
                Sign(c, gap);
                char next = n + 1 < words.Length ? words[n + 1] : 'x';
                if ("'\"`~^".IndexOf(c) >= 0 && ("aeiouyncAEIOUYNC '\"`~^".IndexOf(next) >= 0 || n + 1 == words.Length)) Sign(' ', gap);
            }
        }
    }

    // Eyes
    static string Words(IntPtr window) { var text = new StringBuilder(500); GetWindowText(window, text, 500); return text.ToString(); }
    static string Class(IntPtr window) { var text = new StringBuilder(200); GetClassName(window, text, 200); return text.ToString(); }
    static string Who(IntPtr window) { uint id; GetWindowThreadProcessId(window, out id); try { return Process.GetProcessById((int)id).ProcessName + " " + id; } catch { return "? " + id; } }
    static Rect Place(IntPtr window) { Rect at; GetWindowRect(window, out at); return at; }
    static List<IntPtr> All() {
        var all = new List<IntPtr>();
        EnumWindows((window, _) => { int hidden = 0; DwmGetWindowAttribute(window, 14, out hidden, 4); var at = Place(window); if (IsWindowVisible(window) && hidden == 0 && at.R > at.L && at.B > at.T) all.Add(window); return true; }, IntPtr.Zero);
        return all;
    }
    static string Told(IntPtr window) {
        var at = Place(window); uint id; uint thread = GetWindowThreadProcessId(window, out id);
        return String.Format("“{0}” [{1}] {2} @{3},{4} {5}x{6} dpi {7} keys {8:X}{9}", Words(window), Class(window), Who(window), at.L, at.T, at.R - at.L, at.B - at.T, GetDpiForWindow(window), (long)GetKeyboardLayout(thread) & 0xFFFFFFFF, window == GetForegroundWindow() ? " FRONT" : "");
    }
    static IntPtr Find(string part) {
        if (part == "front") return GetForegroundWindow();
        foreach (var window in All()) if (Words(window).IndexOf(part, StringComparison.OrdinalIgnoreCase) >= 0 || Class(window) == part) return window;
        return IntPtr.Zero;
    }
    static void Shot(string name, Rect? part = null) {
        var at = part ?? new Rect { L = 0, T = 0, R = GetSystemMetrics(0), B = GetSystemMetrics(1) };
        using (var picture = new Bitmap(at.R - at.L, at.B - at.T))
        using (var into = Graphics.FromImage(picture)) {
            try { into.CopyFromScreen(at.L, at.T, 0, 0, picture.Size, CopyPixelOperation.SourceCopy); } catch (Exception wrong) { Console.WriteLine("HAND: no picture " + wrong.Message); return; }
            picture.Save(Path.Combine(Environment.GetEnvironmentVariable("OUT") ?? ".", name + ".png"), ImageFormat.Png);
        }
    }
    static string Say(AutomationElement one) {
        try {
            var it = one.Current; var at = it.BoundingRectangle; string value = "";
            object pattern;
            if (one.TryGetCurrentPattern(ValuePattern.Pattern, out pattern)) value = " value=“" + Short(((ValuePattern)pattern).Current.Value) + "”";
            if (one.TryGetCurrentPattern(TogglePattern.Pattern, out pattern)) value += " " + ((TogglePattern)pattern).Current.ToggleState;
            if (one.TryGetCurrentPattern(SelectionItemPattern.Pattern, out pattern) && ((SelectionItemPattern)pattern).Current.IsSelected) value += " chosen";
            string box = at.IsEmpty ? "nowhere" : String.Format("@{0},{1} {2}x{3}", (int)at.X, (int)at.Y, (int)at.Width, (int)at.Height);
            return it.ControlType.ProgrammaticName.Replace("ControlType.", "") + " “" + Short(it.Name) + "”" + value + (it.AutomationId != "" ? " id=" + it.AutomationId : "") + (it.HelpText != "" ? " help=“" + it.HelpText + "”" : "") + " " + box + (it.IsEnabled ? "" : " off") + (it.HasKeyboardFocus ? " FOCUS" : "") + (it.IsOffscreen ? " hidden" : "");
        } catch (Exception wrong) { return "(gone: " + wrong.GetType().Name + ")"; }
    }
    static string Short(string words) { words = (words ?? "").Replace("\r", "").Replace("\n", "⏎"); return words.Length > 300 ? words.Substring(0, 300) + "…" : words; }
    static void Tree(AutomationElement one, int depth, int most) {
        Console.WriteLine(new string(' ', depth * 2) + Say(one));
        if (depth >= most) return;
        try { for (var child = TreeWalker.ControlViewWalker.GetFirstChild(one); child != null; child = TreeWalker.ControlViewWalker.GetNextSibling(child)) Tree(child, depth + 1, most); } catch (Exception wrong) { Console.WriteLine("(" + wrong.GetType().Name + ")"); }
    }
    static AutomationElement Named(AutomationElement top, string wanted, int depth) {
        if (depth > 28) return null;
        try {
            for (var child = TreeWalker.ControlViewWalker.GetFirstChild(top); child != null; child = TreeWalker.ControlViewWalker.GetNextSibling(child)) {
                var it = child.Current; string name = it.Name ?? "";
                bool same = wanted.EndsWith("*") ? name.StartsWith(wanted.TrimEnd('*'), StringComparison.OrdinalIgnoreCase) : name.Equals(wanted, StringComparison.OrdinalIgnoreCase);
                if ((same || it.AutomationId == wanted) && !it.BoundingRectangle.IsEmpty && !it.IsOffscreen && it.BoundingRectangle.Width > 1) return child;
                var found = Named(child, wanted, depth + 1);
                if (found != null) return found;
            }
        } catch (ElementNotAvailableException) { }
        return null;
    }
    static AutomationElement Seek(string words) {
        // WINDOW :: NAME, or NAME in the window in front
        string window = "front", name = words; int cut = words.IndexOf(" :: ");
        if (cut >= 0) { window = words.Substring(0, cut); name = words.Substring(cut + 4); }
        for (int n = 0; n < 12; n++) {
            var top = window == "screen" ? AutomationElement.RootElement : Find(window) == IntPtr.Zero ? null : AutomationElement.FromHandle(Find(window));
            var found = top == null ? null : Named(top, name, 0);
            if (found != null) return found;
            Pause(0.4);
        }
        Console.WriteLine("HAND: no “" + name + "” in " + window);
        return null;
    }

    // By how many steps of 25 % the screen shows everything larger than Windows recommends.
    static void Scale(int percent) {
        uint paths = 8, modes = 16; var path = new byte[72 * 8]; var mode = new byte[64 * 16];
        int said = QueryDisplayConfig(2, ref paths, path, ref modes, mode, IntPtr.Zero);
        if (said != 0) { Console.WriteLine("HAND: no screen " + said); return; }
        var get = new byte[32]; BitConverter.GetBytes(-3).CopyTo(get, 0); BitConverter.GetBytes(32).CopyTo(get, 4); Array.Copy(path, 0, get, 8, 12);
        said = DisplayConfigGetDeviceInfo(get);
        int fewest = BitConverter.ToInt32(get, 20), now = BitConverter.ToInt32(get, 24), most = BitConverter.ToInt32(get, 28);
        int[] all = { 100, 125, 150, 175, 200, 225, 250, 300, 350 };
        Console.WriteLine("scale said " + said + " fewest " + fewest + " now " + now + " most " + most);
        var set = new byte[24]; BitConverter.GetBytes(-4).CopyTo(set, 0); BitConverter.GetBytes(24).CopyTo(set, 4); Array.Copy(path, 0, set, 8, 12);
        BitConverter.GetBytes(Array.IndexOf(all, percent) + fewest).CopyTo(set, 20);
        Console.WriteLine("scale " + percent + ": " + DisplayConfigSetDeviceInfo(set));
    }
    static void Screen(uint width, uint height) {
        var mode = new DevMode(); mode.size = (ushort)Marshal.SizeOf(typeof(DevMode));
        EnumDisplaySettings(null, -1, ref mode);
        Console.WriteLine("screen was " + mode.width + "x" + mode.height);
        if (width == 0) { var one = new DevMode { size = mode.size }; var seen = new List<string>(); for (int n = 0; EnumDisplaySettings(null, n, ref one); n++) seen.Add(one.width + "x" + one.height); Console.WriteLine(String.Join(" ", seen.Distinct())); return; }
        mode.width = width; mode.height = height; mode.fields = 0x80000 | 0x100000;
        Console.WriteLine("screen " + width + "x" + height + ": " + ChangeDisplaySettings(ref mode, 1));
    }

    static void Do(string verb, string rest) {
        var parts = rest.Split(new[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
        Func<int, int> number = n => int.Parse(parts[n]);
        switch (verb) {
            case "wait": Pause(double.Parse(rest, System.Globalization.CultureInfo.InvariantCulture)); break;
            case "shot": Pause(0.25); Shot(rest); break;
            case "shotwin": { var at = Place(Find(rest.Substring(parts[0].Length + 1))); Pause(0.25); Shot(parts[0], at); break; }
            case "wins": foreach (var one in All()) Console.WriteLine(Told(one)); break;
            case "front": Console.WriteLine("front " + Told(GetForegroundWindow())); break;
            case "tofront": { var one = Find(rest); if (one == IntPtr.Zero) Console.WriteLine("HAND: no window " + rest); else ToFront(one); break; }
            case "altcode": Send(Key(18, false)); foreach (char c in rest) { Pause(0.04); Send(Key(0x60 + c - '0', false)); Pause(0.03); Send(Key(0x60 + c - '0', true)); } Pause(0.04); Send(Key(18, true)); break;
            case "size": { var one = GetForegroundWindow(); MoveWindow(one, number(0), number(1), number(2), number(3), true); Pause(0.4); break; }
            case "min": ShowWindow(Find(rest), 6); break;
            case "max": ShowWindow(Find(rest), 3); Pause(0.4); break;
            case "click": Click(number(0), number(1)); break;
            case "dclick": Click(number(0), number(1), 2); break;
            case "tclick": Click(number(0), number(1), 3); break;
            case "right": Click(number(0), number(1), 1, true); break;
            case "shiftclick": Send(Key(16, false)); Click(number(0), number(1)); Send(Key(16, true)); break;
            case "move": Move(number(0), number(1)); break;
            case "drag":
                Move(number(0), number(1)); Pause(0.2); Send(Mouse(2)); Pause(0.2);
                for (int n = 1; n <= 30; n++) { SetCursorPos(number(0) + (number(2) - number(0)) * n / 30, number(1) + (number(3) - number(1)) * n / 30); Send(Mouse(1)); Pause(0.025); }
                Pause(0.5); Send(Mouse(4)); break;
            case "wheel": for (int n = 0; n < Math.Abs(number(0)); n++) { Send(Mouse(0x800, 120 * Math.Sign(number(0)))); Pause(0.05); } break;
            case "ctrlwheel": Send(Key(17, false)); for (int n = 0; n < Math.Abs(number(0)); n++) { Send(Mouse(0x800, 120 * Math.Sign(number(0)))); Pause(0.08); } Send(Key(17, true)); break;
            case "key": foreach (var one in parts) { Press(one); Pause(0.12); } break;
            case "type": Type(rest, 0.03); break;
            case "fast": Type(rest, 0.002); break;
            case "tree": { int most = 12; string name = rest; if (parts.Length > 0 && int.TryParse(parts[0], out most)) name = rest.Substring(parts[0].Length).Trim(); else most = 12; var one = Find(name == "" ? "front" : name); if (one == IntPtr.Zero) Console.WriteLine("HAND: no window " + name); else Tree(AutomationElement.FromHandle(one), 0, most); break; }
            case "press": case "dpress": case "rpress": case "where": {
                var one = Seek(rest); if (one == null) break;
                Console.WriteLine(Say(one)); if (verb == "where") break;
                var at = one.Current.BoundingRectangle;
                if (one.Current.ControlType == ControlType.MenuItem || one.Current.ControlType == ControlType.CheckBox) { Point2 from; GetCursorPos(out from); if (from.X > at.X && from.X < at.X + at.Width) { Move(from.X, (int)(at.Y + at.Height / 2)); at.X = from.X - 2; at.Width = 4; } }
                Click((int)(at.X + at.Width / 2), (int)(at.Y + at.Height / 2), verb == "dpress" ? 2 : 1, verb == "rpress"); break; }
            case "focus": try { Console.WriteLine("focus " + Say(AutomationElement.FocusedElement)); } catch (Exception wrong) { Console.WriteLine("focus? " + wrong.Message); } break;
            case "scale": Scale(number(0)); break;
            case "screen": Screen(parts.Length > 0 ? (uint)number(0) : 0, parts.Length > 1 ? (uint)number(1) : 0); break;
            case "out": Environment.SetEnvironmentVariable("OUT", rest); break;
            case "run": { int cut = rest.StartsWith("\"") ? rest.IndexOf('"', 1) + 1 : rest.IndexOf(' '); if (cut <= 0) cut = rest.Length; Process.Start(new ProcessStartInfo(rest.Substring(0, cut).Trim('"'), rest.Substring(cut).Trim()) { UseShellExecute = true }); break; }
            case "clip": Console.WriteLine("clip “" + System.Windows.Forms.Clipboard.GetText() + "” " + String.Join(", ", System.Windows.Forms.Clipboard.GetDataObject().GetFormats(false))); break;
            case "latency": Console.WriteLine("dpi " + GetDpiForSystem()); break;
            default: Console.WriteLine("HAND: what is " + verb + "?"); break;
        }
    }

    [STAThread] static void Main(string[] arguments) {
        try { SetProcessDpiAwarenessContext(new IntPtr(-4)); } catch { }
        if (arguments.Length > 1 && arguments[0] == "serve") { Serve(arguments[1]); return; }
        Console.OutputEncoding = new UTF8Encoding(false);
        IEnumerable<string> lines;
        if (arguments.Length > 0) lines = new[] { String.Join(" ", arguments) };
        else lines = new StreamReader(Console.OpenStandardInput(), Encoding.UTF8).ReadToEnd().Split('\n');
        All(lines);
    }
    // In another session: does what comes into a folder as N.do, and says what came of it in N.said.
    static void Serve(string box) {
        while (!File.Exists(Path.Combine(box, "stop"))) {
            foreach (var file in Directory.GetFiles(box, "*.do").OrderBy(name => name)) {
                var lines = File.ReadAllText(file, Encoding.UTF8).Split('\n');
                var said = new StringWriter(); Console.SetOut(said);
                All(lines);
                File.Delete(file);
                File.WriteAllText(Path.ChangeExtension(file, ".part"), said.ToString(), new UTF8Encoding(false));
                File.Move(Path.ChangeExtension(file, ".part"), Path.ChangeExtension(file, ".said"));
            }
            Thread.Sleep(150);
        }
    }
    static void All(IEnumerable<string> lines) {
        var clock = Stopwatch.StartNew();
        foreach (var raw in lines) {
            var line = raw.TrimEnd('\r'); if (line.Trim() == "" || line.StartsWith("#")) continue;
            int cut = line.IndexOf(' '); string verb = cut < 0 ? line : line.Substring(0, cut), rest = cut < 0 ? "" : line.Substring(cut + 1);
            if (new[] { "press", "dpress", "rpress", "wins", "tree", "front", "where", "focus" }.Contains(verb)) Console.WriteLine("- " + line + "  (" + (clock.ElapsedMilliseconds / 1000.0).ToString("0.0") + ")");
            try { Do(verb, rest); } catch (Exception wrong) { Console.WriteLine("HAND: " + line + ": " + wrong.GetType().Name + " " + wrong.Message); }
            Console.Out.Flush();
        }
    }
}
