// The mouse and the keys of a Mac, from lines on standard input: events as the hardware gives them, for whatever window is there.
// move X Y | down [N] | drag X Y [STEPS] | up [N] | right X Y | middle X Y | wheel DY [DX] | swipe DY STEPS (a trackpad's two fingers)
// key CODE [cmd,shift,opt,ctrl] | hold CODE MS | text WORDS | flags cmd,shift,... | wait MS | where
import AppKit

setbuf(stdout, nil)
let source = CGEventSource(stateID: .hidSystemState)
var at = CGPoint(x: 100, y: 100)
var isDown = false
var held: CGEventFlags = []
func flags(_ names: String?) -> CGEventFlags {
  var all: CGEventFlags = []
  for name in (names ?? "").split(separator: ",") {
    switch name { case "cmd": all.insert(.maskCommand); case "shift": all.insert(.maskShift); case "opt": all.insert(.maskAlternate); case "ctrl": all.insert(.maskControl); default: break }
  }
  return all
}
func mouse(_ type: CGEventType, _ button: CGMouseButton = .left, _ count: Int = 1) {
  let event = CGEvent(mouseEventSource: source, mouseType: type, mouseCursorPosition: at, mouseButton: button)!
  event.setIntegerValueField(.mouseEventClickState, value: Int64(count))
  event.flags = held
  event.post(tap: .cghidEventTap)
  usleep(12_000)
}
func go(_ x: Double, _ y: Double, _ steps: Int) {
  let from = at
  for k in 1 ... max(steps, 1) {
    let part = Double(k) / Double(max(steps, 1))
    at = CGPoint(x: from.x + (x - from.x) * part, y: from.y + (y - from.y) * part)
    mouse(isDown ? .leftMouseDragged : .mouseMoved)
  }
}
/// Held, it comes again and again, as from a keyboard: that is what brings the accents.
func key(_ code: Int, _ with: CGEventFlags, hold: Int = 20) {
  let post = { (down: Bool, again: Bool) in
    let event = CGEvent(keyboardEventSource: source, virtualKey: CGKeyCode(code), keyDown: down)!
    event.flags = with.union(held)
    if again { event.setIntegerValueField(.keyboardEventAutorepeat, value: 1) }
    event.post(tap: .cghidEventTap)
  }
  post(true, false)
  var gone = min(hold, 400)
  usleep(UInt32(gone) * 1000)
  while gone < hold {
    post(true, true)
    usleep(60_000)
    gone += 60
  }
  post(false, false)
  usleep(20_000)
}
print("may post events: \(CGPreflightPostEventAccess()), screen \(NSScreen.main?.frame.size ?? .zero)")
while let line = readLine() {
  let parts = line.split(separator: " ").map(String.init)
  let n = { (k: Int, usual: Double) in parts.count > k ? Double(parts[k]) ?? usual : usual }
  switch parts.first {
  case "move": go(n(1, 0), n(2, 0), 5)
  case "nudge": go(at.x + n(1, 0), at.y + n(2, 0), 6) // from where it is
  case "down": isDown = true; mouse(.leftMouseDown, .left, Int(n(1, 1)))
  case "drag": go(n(1, 0), n(2, 0), Int(n(3, 12)))
  case "up": isDown = false; mouse(.leftMouseUp, .left, Int(n(1, 1)))
  case "right": go(n(1, 0), n(2, 0), 3); mouse(.rightMouseDown, .right); mouse(.rightMouseUp, .right)
  case "middle": go(n(1, 0), n(2, 0), 3); mouse(.otherMouseDown, .center); mouse(.otherMouseUp, .center)
  case "wheel":
    let event = CGEvent(scrollWheelEvent2Source: source, units: .line, wheelCount: 2, wheel1: Int32(n(1, 0)), wheel2: Int32(n(2, 0)), wheel3: 0)!
    event.flags = held
    event.post(tap: .cghidEventTap)
  case "swipe":
    let steps = Int(n(2, 10))
    for k in 0 ... steps {
      let event = CGEvent(scrollWheelEvent2Source: source, units: .pixel, wheelCount: 2, wheel1: k == steps ? 0 : Int32(n(1, 0) / Double(steps)), wheel2: 0, wheel3: 0)!
      event.setIntegerValueField(.scrollWheelEventIsContinuous, value: 1)
      event.setIntegerValueField(.scrollWheelEventScrollPhase, value: k == 0 ? 1 : k == steps ? 4 : 2)
      event.flags = held
      event.post(tap: .cghidEventTap)
      usleep(12_000)
    }
  case "key": key(Int(n(1, 0)), flags(parts.count > 2 ? parts[2] : nil))
  case "hold": key(Int(n(1, 0)), [], hold: Int(n(2, 500)))
  case "text":
    for c in line.dropFirst(5) {
      let units = Array(String(c).utf16)
      for down in [true, false] {
        let event = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: down)!
        event.keyboardSetUnicodeString(stringLength: units.count, unicodeString: units)
        event.flags = []
        event.post(tap: .cghidEventTap)
        usleep(12_000)
      }
    }
  case "flags": held = flags(parts.count > 1 ? parts[1] : nil)
  case "wait": usleep(UInt32(n(1, 100)) * 1000)
  case "where": print("at \(NSEvent.mouseLocation)")
  default: print("what? \(line)"); continue
  }
  print("ok")
}
