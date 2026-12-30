import AppKit
import Core

extension NSView {
    /// The pointer's look over the part of `place` that is in sight. What is out of sight has none:
    /// AppKit throws at the place such an intersection gives, and that ends the application.
    func addCursor(_ cursor: NSCursor, over place: CGRect) {
        let seen = place.intersection(visibleRect)
        if !seen.isEmpty { addCursorRect(seen, cursor: cursor) }
    }
}

extension NSCursor {
    /// The preferences' thick pointer over text: black, with a white edge.
    static let thickIBeam = NSCursor(
        image: NSImage(size: NSSize(width: 16, height: 20), flipped: true) { _ in
            let beam = NSBezierPath()
            for (end, bend) in [(2.5, 4.0), (17.5, 16.0)] {
                beam.move(to: NSPoint(x: 3, y: end))
                for (x, y) in [(6.0, end), (8.0, bend), (10.0, end), (13.0, end)] { beam.line(to: NSPoint(x: x, y: y)) }
            }
            beam.move(to: NSPoint(x: 8, y: 4))
            beam.line(to: NSPoint(x: 8, y: 16))
            for (colour, width) in [(NSColor.white, 5.0), (NSColor.black, 3.0)] {
                colour.setStroke()
                beam.lineWidth = width
                beam.stroke()
            }
            return true
        }, hotSpot: NSPoint(x: 8, y: 10))
}

/// The text of a document's window: draws the core's view, and passes it keys and the mouse.
final class PageView: NSView, NSTextInputClient, NSMenuItemValidation {
    weak var controller: DocumentWindowController?
    /// What is being composed with an input method or a dead key; the core does not know it yet.
    private var composed = ""
    /// What an input method has selected in that.
    private var chosen = NSRange()
    private var caretOn = true
    private var blinking: Timer?
    /// What is being dragged over it, and where in the text that would go (Dropping.swift).
    var dragged: Dragged?
    var landing: Rect? { didSet { if landing != oldValue { needsDisplay = true } } }

    override init(frame: NSRect) {
        super.init(frame: frame)
        // Paper is white, also in dark mode.
        appearance = NSAppearance(named: .aqua)
        setAccessibilityElement(true)
        setAccessibilityRole(.textArea)
        registerForDraggedTypes(Dragged.types)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override func accessibilityLabel() -> String? { "Document".said }

    override var isFlipped: Bool { true }
    override var isOpaque: Bool { true }
    override var acceptsFirstResponder: Bool { true }

    // MARK: Showing

    /// How the pages lie on the desk: so many of the window's points to one of the paper (Zoom.swift), and so much grey
    /// above the first page and below the last. The core is told only how much of its window that takes.
    private(set) var (zoom, margin) = (1.0, 0.0)

    /// Where the paper's left edge is: in the middle of a window wider than it.
    var paperLeft: Double {
        guard let shown = controller?.shown else { return 0 }
        let beside: Double = bounds.width - shown.size.width * zoom
        return max(0, (beside / 2).rounded(.down))
    }

    /// A place in this view as one on the paper, in the core's points from the first page's corner.
    func onPaper(_ p: NSPoint) -> NSPoint { NSPoint(x: (p.x - paperLeft) / zoom, y: (p.y - margin) / zoom) }

    /// And the other way round.
    func inView(_ p: NSPoint) -> NSPoint { NSPoint(x: paperLeft + p.x * zoom, y: margin + p.y * zoom) }

    func inView(_ r: Rect) -> NSRect {
        NSRect(origin: inView(NSPoint(x: r.x, y: r.y)), size: NSSize(width: r.width * zoom, height: r.height * zoom))
    }

    /// Takes the size of what the controller shows now, and says whether the pages lie otherwise than before.
    @discardableResult
    func fit() -> Bool {
        guard let controller, let clip = enclosingScrollView?.contentView else { return false }
        let (before, whole, room) = ((zoom, margin), controller.shown.size, clip.bounds.size)
        margin = Look.margin
        zoom = controller.zoom.scale(of: whole.width, in: room.width)
        let below = margin > 0 ? margin - controller.shown.band * zoom : 0
        let size = NSSize(
            width: max(room.width, (whole.width * zoom).rounded()),
            height: max(room.height, (margin + whole.height * zoom + below).rounded()))
        if frame.size != size { setFrameSize(size) }
        window?.invalidateCursorRects(for: self)
        needsDisplay = true
        restartCaret()
        return before != (zoom, margin)
    }

    /// Only what shows is drawn: the core gives no others than the pages in the window.
    override func prepareContent(in rect: NSRect) { super.prepareContent(in: visibleRect) }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext, let controller else { return }
        let look = Look.now
        look.desk.fill(dirty, in: context)
        context.translateBy(x: paperLeft, y: margin)
        context.scaleBy(x: zoom, y: zoom)
        let highlight = look.selection.map { (isInFront ? $0.active : $0.inactive).usingColorSpace(.sRGB)?.cgColor }
        let hidden = controller.session.hidesGraphics
        let dots = zoom * convertToBacking(NSSize(width: 1, height: 1)).width
        let drawing = Drawing(context: context, dots: dots, zoom: zoom) { hidden ? nil : controller.picture($0) }
        drawing.draw(
            controller.shown,
            in: CGRect(origin: onPaper(dirty.origin), size: CGSize(width: dirty.width / zoom, height: dirty.height / zoom)),
            highlight: highlight.map { $0 ?? CGColor(gray: 0.8, alpha: 1) },
            caret: landing ?? (caretOn && hasKeyboard ? controller.shown.caret : nil))
        if !composed.isEmpty, let caret = typingPlace { drawComposed(at: caret, in: context) }
    }

    /// The insertion point, or the first line of what is selected: what is typed takes its place.
    private var typingPlace: Rect? { controller?.shown.caret ?? controller?.shown.highlight.first }

    /// What is being composed, over the text from the insertion point on, underlined and on the baseline of its line.
    private func drawComposed(at caret: Rect, in context: CGContext) {
        let format = controller?.format
        let key = FontKey(name: format?.font ?? "Geneva", size: format?.size ?? 12, style: [])
        let line = Fonts.shared.line(composed, key)
        let isHere = { (l: Line) in abs(l.top - caret.y) < 0.5 && abs(l.height - caret.height) < 0.5 }
        let above = controller?.shown.lines.first(where: isHere)?.baseline ?? Fonts.shared.reach(of: key).above
        context.setFillColor(CGColor(gray: 1, alpha: 1))
        context.fill(CGRect(x: caret.x, y: caret.y, width: line.width + 1, height: caret.height))
        line.draw(in: context, at: CGPoint(x: caret.x, y: caret.y + above), CGColor(gray: 0, alpha: 1))
        context.setFillColor(CGColor(gray: 0, alpha: 1))
        context.fill(CGRect(x: caret.x, y: caret.y + above + 2, width: line.width, height: 1))
    }

    private var hasKeyboard: Bool { window?.isKeyWindow == true && window?.firstResponder === self }

    /// Also while Find/Replace has the keyboard: what it found is to be seen, and the grey of a window behind is pale.
    var isInFront: Bool { window?.isMainWindow == true && window?.firstResponder === self }

    private func restartCaret() {
        caretOn = true
        blinking?.invalidate()
        // It stands still for whoever asks for less motion.
        if NSWorkspace.shared.accessibilityDisplayShouldReduceMotion { return }
        blinking = Timer.scheduledTimer(withTimeInterval: 0.53, repeats: true) { [weak self] _ in
            guard let self, let caret = controller?.shown.caret, hasKeyboard else { return }
            caretOn.toggle()
            setNeedsDisplay(inView(caret).insetBy(dx: -1, dy: -1))
        }
    }

    /// The window has got or lost the keyboard.
    func keyboardChanged() {
        controller?.session.holdTab(false)
        needsDisplay = true
        restartCaret()
    }

    override func becomeFirstResponder() -> Bool {
        keyboardChanged()
        return true
    }

    override func resignFirstResponder() -> Bool {
        controller?.session.holdTab(false)
        needsDisplay = true
        return true
    }

    override func viewDidMoveToWindow() {
        if window == nil { blinking?.invalidate() }
    }

    // MARK: A screen reader

    /// What it finds, worked out when it asks and kept until something is done.
    private var kept: Reading?
    private var reading: Reading {
        if let kept { return kept }
        controller?.session.setReads(on: Voice.isOn())
        let now = controller?.session.reading ?? .nothing
        kept = now
        return now
    }
    /// Whether the reader has moved the insertion point itself, as it does while it reads on.
    private var isMovedByReader = false

    /// The name of the place where the insertion point is; empty while nobody listens, as it has to be worked out.
    var place: String { Voice.isOn() ? reading.place : "" }

    /// Something was done. Where the insertion point has come to is said, if that is another page, note or cell.
    func tellReader() {
        let before = kept
        kept = nil
        // VoiceOver begins to say what is at the insertion point for each of these, and breaks the first off for the
        // second: only what has changed is told.
        let now = Voice.isOn() ? reading : nil
        if now == nil || now?.text != before?.text { NSAccessibility.post(element: self, notification: .valueChanged) }
        if now == nil || now != before { NSAccessibility.post(element: self, notification: .selectedTextChanged) }
        // Of another text VoiceOver says nothing by itself: what is there now is said with the place. While it reads on it
        // would be broken off, and what is selected it says itself.
        if let before, let now, before.place != now.place, !isMovedByReader, now.selected.length == 0 || now.text != before.text {
            let there = now.selected.length > 0 ? now.selected : now.lines[now.line(of: now.selected.location)]
            let words = now.part(there)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
            Voice.say(words.isEmpty ? now.place : "\(now.place), \(words)", in: window)
        }
        layBoxes()
    }

    /// The boxes on the bars over headers and footers, which are drawn with the text.
    private var boxes: [Spot] = []
    private var bars: [Rect] = []
    /// The language that the boxes have their names in.
    private var language = ""

    private func layBoxes() {
        let shown = controller?.shown.bars ?? []
        if shown.map(\.rect) == bars, language == Language.code { return }
        (bars, language) = (shown.map(\.rect), Language.code)
        boxes = shown.indices.flatMap { n in
            // They stand where the core takes their clicks (Drawing.swift).
            [("Even", 113.0), ("Odd", 171.0)].map { name, x in
                let bar = { [weak self] in self?.controller?.shown.bars.dropFirst(n).first }
                return Spot(
                    .checkBox, shown[n].footer ? "Footer: \(name)" : "Header: \(name)", in: self,
                    at: { [weak self] in
                        guard let self, let at = bar()?.rect else { return .zero }
                        return inView(Rect(x: x, y: at.y + 3, width: 12, height: 12))
                    }, isOn: { name == "Even" ? bar()?.even : bar()?.odd },
                    press: { [weak self] in
                        guard let at = bar()?.rect else { return }
                        self?.controller?.act {
                            $0.click(x: x + 6, y: at.y + 9, count: 1)
                            $0.release()
                        }
                    })
            }
        }
        NSAccessibility.post(element: self, notification: .layoutChanged)
    }

    override func accessibilityChildren() -> [Any]? { boxes }

    override func accessibilityValue() -> Any? { reading.text }
    override func accessibilityNumberOfCharacters() -> Int { reading.text.utf16.count }
    override func accessibilityVisibleCharacterRange() -> NSRange { NSRange(location: 0, length: reading.text.utf16.count) }
    override func accessibilitySelectedText() -> String? { reading.part(reading.selected) }
    override func accessibilitySelectedTextRange() -> NSRange { reading.selected }
    override func setAccessibilitySelectedTextRange(_ range: NSRange) {
        isMovedByReader = true
        defer { isMovedByReader = false }
        controller?.act { $0.select(read: range) }
    }
    /// VoiceOver says "edit text" of what can be typed in, and else only "text": it asks whether this can be set.
    override func setAccessibilityValue(_ value: Any?) {
        guard let text = value as? String else { return }
        let (old, new) = (Array(reading.text.utf16), Array(text.utf16))
        // Only what is another text now, or the lines as they are drawn would become paragraphs.
        let from = zip(old, new).prefix { $0 == $1 }.count
        let rest = min(old.count, new.count) - from
        let after = zip(old.reversed(), new.reversed()).prefix(rest).prefix { $0 == $1 }.count
        let typed = String(decoding: new[from..<(new.count - after)], as: UTF16.self).replacingOccurrences(of: "\n", with: "\r")
        controller?.act { $0.type(typed, over: NSRange(location: from, length: old.count - after - from)) }
    }
    override func setAccessibilitySelectedText(_ text: String?) {
        let typed = (text ?? "").replacingOccurrences(of: "\n", with: "\r")
        controller?.act { $0.type(typed, over: reading.selected) }
    }
    override func accessibilityInsertionPointLineNumber() -> Int { reading.line(of: reading.selected.location) }
    override func accessibilityLine(for index: Int) -> Int { reading.line(of: index) }
    override func accessibilityRange(forLine line: Int) -> NSRange {
        let lines = reading.lines
        return lines.indices.contains(line) ? lines[line] : NSRange(location: NSNotFound, length: 0)
    }
    override func accessibilityString(for range: NSRange) -> String? { reading.part(range) }
    override func accessibilityAttributedString(for range: NSRange) -> NSAttributedString? {
        reading.part(range).map { NSAttributedString(string: $0) }
    }
    /// What the reader puts its frame round: from the first line of it to its end.
    override func accessibilityFrame(for range: NSRange) -> NSRect {
        guard let window, let session = controller?.session else { return .zero }
        let end = NSRange(location: NSMaxRange(range), length: 0)
        let places = [range, end].compactMap { session.rect(read: $0).map(inView) }
        let place = places.dropFirst().reduce(places.first ?? visibleRect) { $0.union($1) }
        return window.convertToScreen(convert(place, to: nil))
    }
    /// The character that the pointer is on, which the reader may follow.
    override func accessibilityRange(for point: NSPoint) -> NSRange {
        let nowhere = NSRange(location: NSNotFound, length: 0)
        guard let window else { return nowhere }
        let place = onPaper(convert(window.convertPoint(fromScreen: point), from: nil))
        return controller?.session.character(x: place.x, y: place.y).map { NSRange(location: $0, length: 1) } ?? nowhere
    }

    // MARK: The mouse

    private func place(_ event: NSEvent) -> (x: Double, y: Double) {
        let p = onPaper(convert(event.locationInWindow, from: nil))
        return (p.x - grip.x, p.y - grip.y)
    }

    /// Where a chosen picture's handle was taken, from its place for the core: as large as it shows it may stick out
    /// of that.
    private var grip = NSPoint.zero

    private func takeHandle(_ event: NSEvent) {
        let p = onPaper(convert(event.locationInWindow, from: nil))
        let core = controller?.shown.chosen?.handles(at: zoom).first { $0.rect.contains(x: p.x, y: p.y) }?.core
        grip = .zero
        guard let core, !core.contains(x: p.x, y: p.y) else { return }
        grip = NSPoint(x: p.x - core.cg.midX, y: p.y - core.cg.midY)
    }

    override func mouseDown(with event: NSEvent) {
        if event.modifierFlags.contains(.control), let menu = self.menu(for: event) {
            return NSMenu.popUpContextMenu(menu, with: event, for: self)
        }
        window?.makeFirstResponder(self)
        unmarkText()
        takeHandle(event)
        let (x, y) = place(event)
        pressed = event.locationInWindow
        controller?.act {
            if event.modifierFlags.contains(.shift) {
                $0.extend(x: x, y: y)
            } else {
                $0.click(x: x, y: y, count: event.clickCount)
            }
        }
    }

    /// Where the mouse button went down, until the mouse has moved: the click itself may have
    /// scrolled the text under it.
    private var pressed: NSPoint?

    override func mouseDragged(with event: NSEvent) {
        let p = event.locationInWindow
        if let from = pressed, hypot(p.x - from.x, p.y - from.y) < 3 { return }
        pressed = nil
        following?.invalidate()
        follow(event)
        // Held still beside the window, it goes on scrolling (spec/mouse.md).
        guard let shown = enclosingScrollView?.contentView.bounds, !shown.contains(convert(p, from: nil)) else { return }
        let timer = Timer(timeInterval: 0.05, repeats: true) { [weak self] _ in self?.follow(event) }
        RunLoop.current.add(timer, forMode: .common)
        following = timer
    }

    private var following: Timer?

    private func follow(_ event: NSEvent) {
        // The core scrolls up and down.
        if let shown = enclosingScrollView?.contentView.bounds {
            let x = convert(event.locationInWindow, from: nil).x
            if x < shown.minX { controller?.scroll(aside: -36) } else if x >= shown.maxX { controller?.scroll(aside: 36) }
        }
        let (x, y) = place(event)
        controller?.act { $0.extend(x: x, y: y) }
    }

    override func mouseUp(with event: NSEvent) {
        following?.invalidate()
        controller?.act { $0.release() }
    }

    override func resetCursorRects() {
        guard let shown = controller?.shown else { return }
        let seen = (onPaper(visibleRect.origin).y, onPaper(NSPoint(x: 0, y: visibleRect.maxY)).y)
        for n in shown.pages(from: seen.0, to: seen.1) {
            addCursor(Kept.thickPointer ? .thickIBeam : .iBeam, over: inView(shown.pages[n]))
        }
        for line in shown.columns { addCursor(.resizeLeftRight, over: inView(line)) }
        guard let chosen = shown.chosen else { return }
        addCursor(.arrow, over: inView(chosen.frame))
        for handle in chosen.handles(at: zoom) {
            let cursor: NSCursor =
                handle.kind == .right ? .resizeLeftRight : handle.kind == .bottom ? .resizeUpDown : .crosshair
            addCursor(cursor, over: inView(handle.rect))
        }
    }

    /// Two fingers on a trackpad.
    override func magnify(with event: NSEvent) {
        controller?.zoom(by: 1 + event.magnification, at: event.locationInWindow)
    }

    /// With ⌘ the wheel zooms, and so do two fingers that scroll. What they push on after they are gone does nothing.
    override func scrollWheel(with event: NSEvent) {
        guard event.modifierFlags.contains(.command) else { return super.scrollWheel(with: event) }
        guard event.momentumPhase.isEmpty else { return }
        let by: Double = event.scrollingDeltaY * (event.hasPreciseScrollingDeltas ? 1 : 10)
        let hundredths = min(max(by, -12), 12)
        controller?.zoom(by: exp(hundredths / 100), at: event.locationInWindow)
    }

    /// Without ⌘ scrolling is AppKit's own.
    override class var isCompatibleWithResponsiveScrolling: Bool { true }

    // MARK: Keys

    private static let names: [NSEvent.SpecialKey: String] = [
        .leftArrow: "Left", .rightArrow: "Right", .upArrow: "Up", .downArrow: "Down",
        .home: "Home", .end: "End", .pageUp: "Page_Up", .pageDown: "Page_Down",
        .carriageReturn: "Return", .enter: "Return", .newline: "Return", .tab: "Tab", .backTab: "Tab",
        .delete: "BackSpace", .backspace: "BackSpace", .deleteForward: "Delete",
        .f5: "F5", .f6: "F6", .f7: "F7", .f8: "F8", .f9: "F9", .f10: "F10", .f11: "F11", .f12: "F12", .f13: "F13",
        .f14: "F14", .f15: "F15",
    ]
    private static let signs = [".": "period", ";": "semicolon", "-": "minus"]

    /// The core's name for a key that does something else than type, or nil.
    private func name(of event: NSEvent) -> String? {
        let held = event.modifierFlags
        var name = event.specialKey.flatMap { Self.names[$0] }
        if name == nil, held.contains(.command), let sign = event.charactersIgnoringModifiers?.lowercased(),
            sign.count == 1
        {
            name = Self.signs[sign] ?? sign
        }
        guard let name else { return nil }
        return (held.contains(.command) ? "alt+" : "") + (held.contains(.option) ? "super+" : "")
            + (held.contains(.shift) ? "shift+" : "") + name
    }

    /// F1 to F4 are Undo, Cut, Copy and Paste, as on the Macs of WriteNow's time (ST12).
    private static let editing: [NSEvent.SpecialKey: Selector] = [
        .f1: #selector(undo), .f2: #selector(cut), .f3: #selector(copy(_:)), .f4: #selector(paste),
    ]

    override func keyDown(with event: NSEvent) {
        NSCursor.setHiddenUntilMouseMoves(true)
        if composed.isEmpty, takes(event) || takesInText(event) { return }
        if !event.modifierFlags.contains(.command), let command = event.specialKey.flatMap({ Self.editing[$0] }) {
            NSApp.sendAction(command, to: self, from: self)
            return
        }
        let tab = event.specialKey == .tab || event.specialKey == .backTab
        // A text has a use for the Tab key: ⌃Tab goes on to the next part of a window, as anywhere on the Mac.
        if tab, event.modifierFlags.contains(.control), let controller {
            return Ways.go(back: event.modifierFlags.contains(.shift), from: self, in: controller)
        }
        let moves = [.leftArrow, .rightArrow, .upArrow, .downArrow].contains(event.specialKey)
        if !movesOrDeletes(event), let name = name(of: event) {
            let chooses = moves && !event.modifierFlags.contains(.command) || name == "Return"
            if chooses || !composed.isEmpty, isTaken(event) { return }
            // It comes here when Redo is dimmed. For the core it is Add to Style, which has another key in Modern.
            if !Look.isClassic, name == "alt+shift+z" { return redo(nil) }
            if tab, !event.isARepeat { tabDown = event.timestamp }
            let press = { (session: Session) in
                if tab, !event.isARepeat { session.holdTab(false) }
                if !session.key(name) { NSSound.beep() }
                if tab { session.holdTab(true) }
            }
            // With Command, or if it is a style's own, it may change how letters look. The arrows go through them.
            if name.contains("F") || (event.modifierFlags.contains(.command) && !moves) {
                controller?.command(press)
            } else {
                controller?.act(press)
            }
        } else {
            if event.timestamp - tabDown < 0.2 { controller?.session.holdTab(false) }
            interpret(event)
        }
    }

    /// When the Tab key went down. A character typed before it is let go is that tab's leader
    /// (spec/keyboard.md), but not one that comes at once: that is somebody typing fast
    /// (docs/deviations.md).
    private var tabDown: TimeInterval = 0

    override func keyUp(with event: NSEvent) {
        if event.specialKey == .tab || event.specialKey == .backTab { controller?.session.holdTab(false) }
    }

    /// While Command is held the system does not tell that another key is let go.
    override func flagsChanged(with event: NSEvent) {
        if event.modifierFlags.contains(.command) { controller?.session.holdTab(false) }
        super.flagsChanged(with: event)
    }

    // MARK: Typing (NSTextInputClient)

    // The system counts in the text that a screen reader finds, with what is being composed in the place of the
    // selection.
    private static let nowhere = NSRange(location: NSNotFound, length: 0)

    private func text(_ string: Any) -> String {
        (string as? NSAttributedString)?.string ?? string as? String ?? ""
    }

    /// What typed text is to come in the place of, if that is not just the selection: the letter for which an accent
    /// was chosen while its key was held, or a word that dictation puts right. All of what is composed goes.
    private func replaced(by range: NSRange) -> NSRange? {
        guard range.location != NSNotFound else { return nil }
        let (selected, count) = (reading.selected, composed.utf16.count)
        var there = range
        if count > 0 {
            there.location = min(range.location, selected.location)
            there.length = max(NSMaxRange(range) - count, selected.location) + selected.length - there.location
        }
        return there == selected ? nil : there
    }

    func insertText(_ string: Any, replacementRange: NSRange) {
        obey()
        let there = replaced(by: replacementRange)
        composed = ""
        let typed = text(string).replacingOccurrences(of: "\n", with: "\r")
        if let there {
            controller?.act { $0.type(typed, over: there) }
        } else if typed.isEmpty {
            needsDisplay = true
        } else {
            controller?.act { $0.type(typed) }
        }
    }

    func setMarkedText(_ string: Any, selectedRange: NSRange, replacementRange: NSRange) {
        if let there = replaced(by: replacementRange) {
            composed = ""
            controller?.act { $0.type("", over: there) }
        }
        (composed, chosen) = (text(string), selectedRange)
        needsDisplay = true
    }

    func unmarkText() {
        guard !composed.isEmpty else { return }
        insertText(composed, replacementRange: Self.nowhere)
        inputContext?.discardMarkedText()
    }

    func hasMarkedText() -> Bool { !composed.isEmpty }
    func markedRange() -> NSRange {
        composed.isEmpty ? Self.nowhere : NSRange(location: reading.selected.location, length: composed.utf16.count)
    }
    func selectedRange() -> NSRange {
        let selected = reading.selected
        return composed.isEmpty ? selected : NSRange(location: selected.location + chosen.location, length: chosen.length)
    }
    func validAttributesForMarkedText() -> [NSAttributedString.Key] { [] }

    /// What stands round the insertion point tells dictation whether a sentence begins.
    func attributedSubstring(forProposedRange range: NSRange, actualRange: NSRangePointer?) -> NSAttributedString? {
        let whole = NSMutableString(string: reading.text)
        if !composed.isEmpty { whole.replaceCharacters(in: reading.selected, with: composed) }
        guard range.location != NSNotFound, range.location <= whole.length else { return nil }
        let there = NSRange(location: range.location, length: min(range.length, whole.length - range.location))
        actualRange?.pointee = there
        return NSAttributedString(string: whole.substring(with: there))
    }
    func characterIndex(for point: NSPoint) -> Int { NSNotFound }

    /// Where the input method's window goes, and the one with the emoji: under the insertion point.
    func firstRect(forCharacterRange range: NSRange, actualRange: NSRangePointer?) -> NSRect {
        guard let window, let caret = typingPlace else { return .zero }
        return window.convertToScreen(convert(inView(caret), to: nil))
    }

    /// What AppKit has said a key means that is being interpreted, for some keys more than one thing; nil while none is.
    var asked: [Selector]?

    override func doCommand(by selector: Selector) {
        if asked == nil { obey([selector]) } else { asked?.append(selector) }
    }

    /// Whether an input method has a use for a key that has a name here: the arrows go through the accents of a held
    /// key, and Return takes one of them or ends what is being composed. If it has none, AppKit says what the key means.
    private func isTaken(_ event: NSEvent) -> Bool {
        asked = []
        defer { asked = nil }
        interpretKeyEvents([event])
        return asked?.isEmpty == true
    }

    // MARK: The Edit menu

    @objc func undo(_ sender: Any?) { controller?.undo() }
    @objc func redo(_ sender: Any?) { controller?.redo() }
    @objc func cut(_ sender: Any?) { controller?.copy(with: "alt+x") }
    @objc func copy(_ sender: Any?) { controller?.copy(with: "alt+c") }
    @objc func paste(_ sender: Any?) { controller?.paste() }
    @objc func delete(_ sender: Any?) { controller?.act { $0.clear() } }
    override func selectAll(_ sender: Any?) { controller?.act { $0.key("alt+a") } }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let controller else { return false }
        switch item.action {
        case #selector(undo):
            item.name = controller.session.undoItem
            return !["Undo", "Can't Undo"].contains(item.name) && !controller.styling
        case #selector(redo):
            item.name = controller.session.redoItem
            return !["Redo", "Can't Redo"].contains(item.name) && !controller.styling
        default: return !controller.dimmed.contains(item.name)
        }
    }
}
