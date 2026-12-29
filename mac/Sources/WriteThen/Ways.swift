import AppKit

/// WriteThen without a mouse, as on the web page (spec/screen.md): F6 goes to the next part of the window in front
/// and to the panels that are open, with Shift to the one before, and Escape back to the text. From there on Tab
/// goes through all there is in a part, also where macOS has not been asked to do that.
enum Ways {
    /// Whether the keyboard is where it is by F6 or ⌃Tab.
    private static var byKeys = false
    /// Whether it is going somewhere now.
    private(set) static var isGoing = false

    /// Takes a key that goes somewhere else. `window`, a document's or a panel, has the keyboard.
    static func take(_ event: NSEvent, in window: NSWindow) -> Bool {
        guard let controller = window.windowController as? DocumentWindowController ?? DocumentWindowController.front,
            !controller.page.hasMarkedText()
        else { return false }
        let held = event.modifierFlags.intersection([.shift, .option, .command, .control])
        let back = held.contains(.shift)
        let view = focused(in: window)
        let isInText = view === controller.page
        if isInText { byKeys = false }
        if event.charactersIgnoringModifiers == "\u{1b}" {
            // Of the panels only the table's tools have nothing for Escape to press or to close.
            guard window.windowController is DocumentWindowController || window === Panels.table.panel, !isInText, held.isEmpty
            else { return false }
            // What was typed in a field and not used is dropped, as in any program of the Mac.
            (view as? NSControl)?.abortEditing()
            focus([controller.page])
            return true
        }
        switch event.specialKey {
        case .f6? where held.isSubset(of: [.shift, .option]):
            // A style may have the key. With Option it goes on all the same.
            if !held.contains(.option), controller.session.styles.have("F6") { return false }
            go(back: back, from: view, in: controller)
        case .tab?, .backTab?:
            // AppKit takes this one for itself before the text sees it, and goes to a scroll bar.
            if isInText, held.subtracting(.shift) == .control {
                go(back: back, from: view, in: controller)
                return true
            }
            guard byKeys, held.isSubset(of: .shift), let view, let part = parts(of: controller).first(where: { $0.contains(view) }),
                let at = part.firstIndex(of: view)
            else { return false }
            let rest = back ? part[..<at].reversed() : Array(part[(at + 1)...])
            if focus(rest) { return true }
            if window.windowController is DocumentWindowController {
                go(back: back, from: view, in: controller, atItsEnd: back)
            } else {
                focus(back ? part.reversed() : part)
            }
        default: return false
        }
        return true
    }

    /// Goes to the next part, or back to the one before.
    static func go(back: Bool, from view: NSView?, in controller: DocumentWindowController, atItsEnd: Bool = false) {
        let parts = parts(of: controller)
        let at = view.flatMap { view in parts.firstIndex { $0.contains(view) } } ?? 0
        let next = parts[(at + (back ? -1 : 1) + parts.count) % parts.count]
        focus(atItsEnd ? next.reversed() : next)
        // From a panel that closes the keyboard comes back to the text, and not to where it was on the way there.
        if let window = controller.window, next.first?.window !== window { window.makeFirstResponder(controller.page) }
    }

    /// What there is to go to: the text, the ruler, the way back to the text, the table's tools, the styles, the other
    /// panels, and the pop-ups in the title bar, which full screen has not.
    static func parts(of controller: DocumentWindowController) -> [[NSView]] {
        let open = { (panel: ToolPanel) in panel.isOpen ? panel.panel.contentView.map(stops) ?? [] : [] }
        let panels: [ToolPanel] = [Panels.find, Panels.spelling, Panels.merge, Panels.style, Panels.clipboard]
        let all: [[NSView]] = [
            [controller.page], stops(in: controller.ruler), stops(in: controller.wayBack), open(Panels.table),
            stops(in: controller.styleBar),
        ]
        let title = controller.window?.styleMask.contains(.fullScreen) == true ? [] : stops(in: controller.popUps.view)
        return (all + panels.map(open) + [title]).filter { !$0.isEmpty }
    }

    /// What in a view can have the keyboard now, in its order.
    private static func stops(in view: NSView) -> [NSView] {
        if view.isHidden { return [] }
        let isStop: Bool
        switch view {
        case let field as NSTextField: isStop = field.isEditable && field.isEnabled
        case is NSScroller, is NSImageView: isStop = false
        case let control as NSControl: isStop = control.isEnabled
        default: isStop = view is KeyView
        }
        return isStop ? [view] : view.subviews.flatMap(stops)
    }

    /// What has the keyboard in a window: for the editor of a field that is the field.
    static func focused(in window: NSWindow) -> NSView? {
        if let editor = window.firstResponder as? NSTextView, editor.isFieldEditor { return editor.delegate as? NSView }
        return window.firstResponder as? NSView
    }

    /// The first of them that takes the keyboard has it now.
    @discardableResult private static func focus(_ views: [NSView]) -> Bool {
        isGoing = true
        defer { isGoing = false }
        for view in views {
            guard let window = view.window, window.makeFirstResponder(view) else { continue }
            byKeys = !(view is PageView)
            if !window.isKeyWindow { window.makeKeyAndOrderFront(nil) }
            return true
        }
        return false
    }
}

/// The window of a document.
final class DocumentWindow: NSWindow {
    override func sendEvent(_ event: NSEvent) {
        if event.type == .keyDown, Ways.take(event, in: self) { return }
        super.sendEvent(event)
    }
}

/// A button that Ways goes to also where macOS does not go to buttons, and that the space bar presses there.
class KeyButton: NSButton {
    override var acceptsFirstResponder: Bool { super.acceptsFirstResponder || (Ways.isGoing && isEnabled) }

    override func keyDown(with event: NSEvent) {
        if event.characters == " " { performClick(nil) } else { super.keyDown(with: event) }
    }
}

/// A pop-up of the same kind.
class KeyPopUp: NSPopUpButton {
    override var acceptsFirstResponder: Bool { super.acceptsFirstResponder || (Ways.isGoing && isEnabled) }

    override func keyDown(with event: NSEvent) {
        if event.characters == " " { performClick(nil) } else { super.keyDown(with: event) }
    }
}

extension NSEvent {
    /// Return or the space bar, which press what has the keyboard.
    var presses: Bool { specialKey == .carriageReturn || specialKey == .enter || charactersIgnoringModifiers == " " }
}

/// A view of WriteThen's own that can have the keyboard, and shows it: with macOS's ring, or Classic's dotted box.
class KeyView: NSView {
    /// Where it shows that.
    var ring: NSRect { bounds }

    override init(frame: NSRect) {
        super.init(frame: frame)
        focusRingType = Look.isClassic ? .none : .default
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }
    /// The mouse leaves the keyboard where it is.
    override var acceptsFirstResponder: Bool { NSApp.currentEvent?.type != .leftMouseDown }
    /// For macOS's own Tab key: in a dialog always, as a list is, elsewhere where it goes to every control.
    override var canBecomeKeyView: Bool {
        super.canBecomeKeyView && (NSApp.isFullKeyboardAccessEnabled || window?.isSheet == true)
    }
    override var focusRingMaskBounds: NSRect { ring }
    override func drawFocusRingMask() { ring.fill() }

    /// To be called last when it draws itself.
    func drawRing() { Classic.ring(ring, of: self) }

    override func becomeFirstResponder() -> Bool {
        needsDisplay = true
        return true
    }

    override func resignFirstResponder() -> Bool {
        needsDisplay = true
        return true
    }
}

/// Something a view draws and clicks are for, as a screen reader finds it.
final class Spot: NSAccessibilityElement {
    private weak var view: NSView?
    private let place: () -> NSRect
    private let isOn: () -> Bool?
    private let press: () -> Void

    /// `place` is in the view; `isOn` says whether it is chosen, nil where nothing is.
    init(
        _ role: NSAccessibility.Role, _ name: String, in view: NSView, at place: @escaping () -> NSRect,
        isOn: @escaping () -> Bool? = { nil }, press: @escaping () -> Void
    ) {
        (self.view, self.place, self.isOn, self.press) = (view, place, isOn, press)
        super.init()
        setAccessibilityElement(true)
        setAccessibilityEnabled(true)
        setAccessibilityRole(role)
        setAccessibilityLabel(name.said)
        setAccessibilityParent(view)
    }

    override func accessibilityFrame() -> NSRect {
        guard let view, let window = view.window else { return .zero }
        return window.convertToScreen(view.convert(place(), to: nil))
    }

    override func accessibilityValue() -> Any? { isOn().map { NSNumber(value: $0 ? 1 : 0) } }

    override func accessibilityPerformPress() -> Bool {
        press()
        return true
    }
}

/// What is said to somebody who does not see it.
enum Voice {
    /// Whether anybody listens. (A variable for SelfTest.)
    static var isOn: () -> Bool = { NSWorkspace.shared.isVoiceOverEnabled }
    /// The last that was said.
    private(set) static var said = ""

    /// `after`: when the reader has said what it is saying, and not in the place of that.
    static func say(_ words: String, in window: NSWindow?, after: Bool = false) {
        guard isOn(), let window else { return }
        said = words
        let level: NSAccessibilityPriorityLevel = after ? .medium : .high
        NSAccessibility.post(
            element: window, notification: .announcementRequested,
            userInfo: [.announcement: words, .priority: level.rawValue])
    }

    /// The same when WriteThen has just started: VoiceOver says first which window there is and what has the keyboard,
    /// and nothing of what was told before that. Who has answered by then does not hear it any more.
    static func sayAtStart(_ words: String, in window: NSWindow) {
        DispatchQueue.main.asyncAfter(deadline: .now() + 2) { [weak window] in
            if let window, window.isVisible { say(words, in: window, after: true) }
        }
    }
}
