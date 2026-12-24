import AppKit
import Core

/// How large a document's pages show: View ▸ Zoom, which is WriteThen's own (docs/deviations.md). The core knows
/// nothing of it, so that lines, pages, paper and the file are the same at every zoom.
enum Zoom: Equatable {
    /// So many hundredths of the size on paper, or the page as wide as the window.
    case percent(Int), fitWidth

    /// In the menu; and how far a hand gets, and Fit Width in a small window.
    static let sizes = [50, 75, 100, 125, 150, 200, 300, 400]
    static let (least, most, narrowest) = (50, 400, 25)

    var title: String {
        switch self {
        case .percent(let n): return "\(n)%"
        case .fitWidth: return "Fit Width"
        }
    }

    /// So many of the window's points to one of a paper `width` wide, with `room` for it in the window.
    func scale(of width: Double, in room: Double) -> Double {
        switch self {
        case .percent(let n): return Double(n) / 100
        case .fitWidth:
            // Grey beside the page as above it, but in a small window, where the page needs the room.
            let beside = min(Look.margin, room / 40)
            let (least, most) = (Double(Self.narrowest) / 100, Double(Self.most) / 100)
            return min(max((room - 2 * beside) / max(width, 1), least), most)
        }
    }
}

extension PageView {
    /// Before the menus, which know one key for each: ⌘= is ⌘+ without Shift, and ⌘0 is the whole size.
    override func performKeyEquivalent(with event: NSEvent) -> Bool { zooms(event) || super.performKeyEquivalent(with: event) }

    /// Takes the keys that zoom in Modern, also those of the number pad.
    func zooms(_ event: NSEvent) -> Bool {
        let held = event.modifierFlags.intersection([.command, .option, .control])
        guard !Look.isClassic, event.type == .keyDown, held == .command, let controller else { return false }
        switch event.charactersIgnoringModifiers {
        case "+", "=": controller.zoom(larger: true)
        case "-": controller.zoom(larger: false)
        // A style may have the key, and keeps it.
        case "0" where !controller.session.styles.have("⌘0"): controller.choose(.percent(100))
        default: return false
        }
        return true
    }
}

extension Kept {
    /// How large the pages showed that were zoomed last: the next document's do too.
    static var zoom: Zoom {
        get {
            let kept = UserDefaults.standard.object(forKey: "Zoom")
            if kept as? String == "fit" { return .fitWidth }
            return (kept as? Int).flatMap { (Zoom.least...Zoom.most).contains($0) ? .percent($0) : nil } ?? .percent(100)
        }
        set {
            switch newValue {
            case .percent(let n): UserDefaults.standard.set(n, forKey: "Zoom")
            case .fitWidth: UserDefaults.standard.set("fit", forKey: "Zoom")
            }
        }
    }
}

/// A hand's zoom, with two fingers on a trackpad or with the wheel and ⌘.
struct HandZoom {
    /// In hundredths: what is less than one of them counts too.
    private var exact = 100.0
    /// What is under the pointer stays there. It is the same place from one step to the next, as each would shift it
    /// a little: `last` is where the pointer and the window were after the step before.
    private var place = NSPoint.zero
    private var last: [NSPoint] = []

    /// The hundredths after a step that shows the pages `times` as large as `now`; nil if that is no other.
    mutating func step(_ times: Double, from now: Double) -> Int? {
        if exact.rounded() != now.rounded() { exact = now }
        exact = min(max(exact * times, Double(Zoom.least)), Double(Zoom.most))
        return exact.rounded() == now.rounded() ? nil : Int(exact.rounded())
    }

    /// The place on the paper that a step keeps where it is, if `under` is what the pointer is on now.
    mutating func hold(_ under: NSPoint, _ now: [NSPoint]) -> NSPoint {
        if now != last { place = under }
        return place
    }

    mutating func stepped(_ now: [NSPoint]) { last = now }
}
