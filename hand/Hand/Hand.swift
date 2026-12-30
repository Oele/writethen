// A hand for the simulator: a UI test without an end that does what it finds in files of a folder of the Mac, one after
// the other, and answers in files: ask-1.json, said-1.json. Its touches are those of a finger, for every program there.
import XCTest

final class Hand: XCTestCase {
  let folder = "/tmp/hand"
  var apps: [String: XCUIApplication] = [:]

  func app(_ name: String?) -> XCUIApplication {
    let id = name ?? "com.apple.mobilesafari"
    if let known = apps[id] { return known }
    let new = XCUIApplication(bundleIdentifier: id)
    apps[id] = new
    return new
  }

  func testHand() throws {
    continueAfterFailure = true
    try? "yes".write(toFile: "\(folder)/ready", atomically: true, encoding: .utf8)
    var n = 1
    while true {
      let path = "\(folder)/ask-\(n).json"
      guard let data = FileManager.default.contents(atPath: path), let ask = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] else {
        usleep(30_000)
        continue
      }
      if ask["do"] as? String == "end" { break }
      let said = act(ask)
      let bytes = (try? JSONSerialization.data(withJSONObject: ["said": said], options: [])) ?? Data("{}".utf8)
      try? bytes.write(to: URL(fileURLWithPath: "\(folder)/said-\(n).json"), options: .atomic)
      n += 1
    }
  }

  func frame(_ e: XCUIElement) -> [Double] { [e.frame.minX, e.frame.minY, e.frame.width, e.frame.height].map { Double($0.isFinite ? $0 : -1) } }

  func act(_ ask: [String: Any]) -> Any {
    let app = app(ask["app"] as? String)
    let number = { (name: String, usual: Double) in (ask[name] as? NSNumber)?.doubleValue ?? usual }
    let label = ask["label"] as? String ?? ""
    let point = { (x: Double, y: Double) in app.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: x, dy: y)) }
    let at = point(number("x", 0), number("y", 0))
    /// The elements with a label, or an identifier, of any kind, or of buttons or keys alone.
    let found = { () -> XCUIElementQuery in
      let all: XCUIElementQuery
      switch ask["kind"] as? String {
      case "key": all = app.keyboards.descendants(matching: .any)
      case "button": all = app.buttons
      case "field": all = app.textFields
      default: all = app.descendants(matching: .any)
      }
      return all.matching(NSPredicate(format: ask["like"] != nil ? "label CONTAINS[c] %@ OR identifier CONTAINS[c] %@" : "label ==[c] %@ OR identifier ==[c] %@", label, label))
    }
    switch ask["do"] as? String {
    case "open":
      app.activate()
      return app.wait(for: .runningForeground, timeout: 30)
    case "end app": app.terminate()
    case "tap":
      switch Int(number("count", 1)) {
      case 2: at.doubleTap()
      default: at.tap()
      }
    case "taps": // as quick as they go, one after the other
      for _ in 0 ..< Int(number("count", 1)) { at.tap() }
    case "press": at.press(forDuration: number("for", 1))
    case "drag":
      let to = point(number("toX", 0), number("toY", 0))
      at.press(forDuration: number("for", 0.05), thenDragTo: to, withVelocity: XCUIGestureVelocity(CGFloat(number("speed", 400))), thenHoldForDuration: number("hold", 0))
    case "fingers": // two, one above the other round a place: `from` and `to` are how far each is from it
      return fingers(CGPoint(x: number("x", 200), y: number("y", 300)), number("from", 40), number("to", 120), number("for", 0.8))
    case "pinch":
      let on = label.isEmpty ? app.webViews.firstMatch : found().firstMatch // The fingers begin in its corners.
      guard on.exists else { return "nothing to pinch" }
      on.pinch(withScale: CGFloat(number("scale", 2)), velocity: CGFloat(number("speed", 1)))
    case "turn":
      XCUIDevice.shared.orientation = ["portrait": .portrait, "left": .landscapeLeft, "right": .landscapeRight][label] ?? .portrait
      return XCUIDevice.shared.orientation.rawValue
    case "home": XCUIDevice.shared.press(.home)
    case "web":
      let on = app.webViews.firstMatch
      return on.exists ? frame(on) : []
    case "keyboard":
      let on = app.keyboards.firstMatch
      return on.exists ? frame(on) : []
    case "touch": // the element with a label
      let one = found().firstMatch
      guard one.waitForExistence(timeout: number("wait", 3)) else { return "nothing like \(label)" }
      if ask["for"] != nil { one.press(forDuration: number("for", 1)) } else if one.isHittable { one.tap() } else { one.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap() }
      return frame(one)
    case "slide": // from a key that is held to beside it
      let one = found().firstMatch
      guard one.waitForExistence(timeout: number("wait", 3)) else { return "nothing like \(label)" }
      let middle = one.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
      middle.press(forDuration: number("for", 1), thenDragTo: middle.withOffset(CGVector(dx: number("byX", 0), dy: number("byY", 0))))
    case "find":
      return found().allElementsBoundByIndex.prefix(30).map { ["label": $0.label, "id": $0.identifier, "kind": $0.elementType.rawValue, "at": frame($0)] as [String: Any] }
    case "type": app.typeText(ask["text"] as? String ?? "")
    case "tree": return app.debugDescription
    case "state": return app.state.rawValue
    default: return "what?"
    }
    return "done"
  }
}

/// Two fingers at places of one's own choice, for which XCTest has only what its own pinch(withScale:) uses inside.
private func fingers(_ middle: CGPoint, _ from: Double, _ to: Double, _ time: Double) -> String {
  guard let path = NSClassFromString("XCPointerEventPath"), let record = NSClassFromString("XCSynthesizedEventRecord") else { return "no such classes" }
  func made(_ kind: AnyClass) -> AnyObject { (kind as AnyObject).perform(NSSelectorFromString("alloc")).takeUnretainedValue() }
  typealias Begin = @convention(c) (AnyObject, Selector, CGPoint, Double) -> Unmanaged<AnyObject>
  typealias Move = @convention(c) (AnyObject, Selector, CGPoint, Double) -> Void
  typealias Lift = @convention(c) (AnyObject, Selector, Double) -> Void
  typealias Named = @convention(c) (AnyObject, Selector, NSString, Int) -> Unmanaged<AnyObject>
  typealias Done = @convention(c) (AnyObject, Selector, UnsafeMutablePointer<NSError?>?) -> Bool
  let names = ["initForTouchAtPoint:offset:", "moveToPoint:atOffset:", "liftUpAtOffset:"].map(NSSelectorFromString)
  let (named, add, done) = (NSSelectorFromString("initWithName:interfaceOrientation:"), NSSelectorFromString("addPointerEventPath:"), NSSelectorFromString("synthesizeWithError:"))
  for name in names where !path.instancesRespond(to: name) { return "no \(name)" }
  for name in [named, add, done] where !record.instancesRespond(to: name) { return "no \(name)" }
  func way<T>(_ kind: AnyClass, _ name: Selector, _: T.Type) -> T { unsafeBitCast(class_getMethodImplementation(kind, name)!, to: T.self) }
  let event = way(record, named, Named.self)(made(record), named, "two fingers", 1).takeUnretainedValue()
  for side in [-1.0, 1.0] {
    let at = { (far: Double) in CGPoint(x: middle.x, y: middle.y + side * far) }
    let finger = way(path, names[0], Begin.self)(made(path), names[0], at(from), 0).takeUnretainedValue()
    for k in 1 ... 20 { way(path, names[1], Move.self)(finger, names[1], at(from + (to - from) * Double(k) / 20), time * Double(k) / 20) }
    way(path, names[2], Lift.self)(finger, names[2], time + 0.05)
    _ = event.perform(add, with: finger)
  }
  var error: NSError?
  return way(record, done, Done.self)(event, done, &error) ? "done" : "\(error?.localizedDescription ?? "not done")"
}
