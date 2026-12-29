import AppKit

// AppKit's controls with Classic's looks: they are drawn here, and work as they always do. Look.swift
// makes them.

/// A push button, a check box or a radio button.
final class ClassicButton: KeyButton {
    enum Kind { case push, check, radio }

    private let kind: Kind
    /// The room round a push button, for the ring of the one that Return presses.
    private static let ring = 4.0
    /// Whether that is this one. While its window is not in front, AppKit says that it has no key.
    private var isDefault = false

    init(_ kind: Kind, _ title: String, _ target: AnyObject?, _ action: Selector?) {
        self.kind = kind
        super.init(frame: .zero)
        setButtonType([.push: .momentaryPushIn, .check: .switch, .radio: .radio][kind] ?? .momentaryPushIn)
        (self.title, font, focusRingType) = (title, Classic.font, .none)
        (self.target, self.action) = (target, action)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var keyEquivalent: String {
        willSet { if !newValue.isEmpty { isDefault = newValue == "\r" } }
    }

    override var intrinsicContentSize: NSSize {
        let words = Classic.width(of: title)
        return kind == .push ? NSSize(width: max(64, words + 24), height: 22) : NSSize(width: words + 19, height: 18)
    }

    override var alignmentRectInsets: NSEdgeInsets {
        let ring = kind == .push ? Self.ring : 0
        return NSEdgeInsets(top: ring, left: ring, bottom: ring, right: ring)
    }

    override func draw(_ dirty: NSRect) {
        let focused = Look.hasKeys(self)
        Classic.plainly { context in
            switch kind {
            case .push:
                if isDefault {
                    Classic.fill(Classic.rounded(bounds, 9), Classic.black, in: context)
                    Classic.fill(Classic.rounded(bounds.insetBy(dx: 3, dy: 3), 7), Classic.white, in: context)
                }
                let body = bounds.insetBy(dx: Self.ring, dy: Self.ring)
                Classic.fill(Classic.rounded(body, 6), Classic.black, in: context)
                Classic.fill(Classic.rounded(body.insetBy(dx: 1, dy: 1), 5), Classic.white, in: context)
                let words = min(Classic.width(of: title), body.width - 8)
                Classic.draw(title, x: (body.midX - words / 2).rounded(.down), baseline: body.minY + 16, room: words, in: context)
                if focused { Classic.dottedBox(body.insetBy(dx: 4, dy: 4), in: context) }
                if isHighlighted { Classic.invert(Classic.rounded(body, 6), in: context) }
            case .check:
                let square = CGRect(x: 0, y: 3, width: 13, height: 13)
                Classic.box(square, line: isHighlighted ? 2 : 1, in: context)
                if state == .on {
                    context.setFillColor(Classic.black)
                    for n in 1..<12 {
                        context.fill(CGRect(x: Double(n), y: 3 + Double(n), width: 1, height: 1))
                        context.fill(CGRect(x: Double(n), y: 15 - Double(n), width: 1, height: 1))
                    }
                }
            case .radio:
                let circle = CGRect(x: 0, y: 3, width: 12, height: 12)
                Classic.fill(Classic.rounded(circle, 6), Classic.black, in: context)
                Classic.fill(Classic.rounded(circle.insetBy(dx: isHighlighted ? 2 : 1, dy: isHighlighted ? 2 : 1), 5), Classic.white, in: context)
                if state == .on { Classic.fill(Classic.rounded(circle.insetBy(dx: 3, dy: 3), 3), Classic.black, in: context) }
            }
            if kind != .push {
                Classic.draw(title, x: 19, baseline: 14, in: context)
                if focused { Classic.dottedBox(CGRect(x: 16, y: 1, width: bounds.width - 16, height: 17), in: context) }
            }
            if !isEnabled { Classic.dim(bounds, in: context) }
        }
    }
}

/// A box with a shadow and a triangle, and in it what is chosen. The menu it opens is macOS's.
final class ClassicPopUp: KeyPopUp {
    override init(frame: NSRect, pullsDown: Bool) {
        super.init(frame: frame, pullsDown: pullsDown)
        focusRingType = .none
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var intrinsicContentSize: NSSize {
        let items = pullsDown ? itemArray.prefix(1) : itemArray[...]
        let widths = items.map { Classic.width(of: $0.title) + ($0.image.map { $0.size.width + 6 } ?? 0) }
        return NSSize(width: (widths.max() ?? 0) + 34, height: 21)
    }

    override var alignmentRectInsets: NSEdgeInsets { NSEdgeInsets() }

    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            let box = CGRect(x: 0, y: 0, width: bounds.width - 1, height: bounds.height - 1)
            context.setFillColor(Classic.black)
            context.fill(box.offsetBy(dx: 1, dy: 1))
            Classic.box(box, in: context)
            var x = 8.0
            if let item = pullsDown ? item(at: 0) : selectedItem {
                if let image = item.image {
                    let place = NSRect(x: x, y: (box.midY - image.size.height / 2).rounded(), width: image.size.width, height: image.size.height)
                    context.saveGState()
                    context.clip(to: box.insetBy(dx: 1, dy: 4))
                    image.draw(in: place, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
                    context.restoreGState()
                    x += image.size.width + 6
                }
                let title = item.title.trimmingCharacters(in: .whitespaces)
                Classic.draw(title, x: x, baseline: 15, room: box.width - x - 22, in: context)
            }
            Classic.triangle(.down, x: box.maxX - 17, y: 8, in: context)
            if Look.hasKeys(self) { Classic.dottedBox(box.insetBy(dx: 2, dy: 2), in: context) }
            if !isEnabled { Classic.dim(bounds, in: context) }
        }
    }
}

/// Buttons side by side of which one is chosen, in both looks. The arrows choose the next one, as they do with
/// radio buttons.
class Segments: NSSegmentedControl {
    /// The mouse leaves the keyboard where it is.
    override var acceptsFirstResponder: Bool { isEnabled && NSApp.currentEvent?.type != .leftMouseDown }

    override func keyDown(with event: NSEvent) {
        let ways: [NSEvent.SpecialKey: Int] = [.leftArrow: -1, .upArrow: -1, .rightArrow: 1, .downArrow: 1]
        guard let way = event.specialKey.flatMap({ ways[$0] }) else { return super.keyDown(with: event) }
        var next = selectedSegment + way
        while (0..<segmentCount).contains(next), !isEnabled(forSegment: next) { next += way }
        guard (0..<segmentCount).contains(next) else { return }
        selectedSegment = next
        needsDisplay = true
        sendAction(action, to: target)
    }
}

/// Square buttons that share the lines between them; the one that is chosen is black.
final class ClassicSegments: Segments {
    override class var cellClass: AnyClass? {
        get { Cell.self }
        set {}
    }

    private func place(_ n: Int) -> NSRect {
        NSRect(x: Double(n) * Classic.cell, y: 0, width: Classic.cell + 1, height: Classic.cell + 1)
    }

    override func keyDown(with event: NSEvent) {
        let before = selectedSegment
        super.keyDown(with: event)
        guard selectedSegment != before, let now = cell?.accessibilityFocusedUIElement else { return }
        NSAccessibility.post(element: now, notification: .focusedUIElementChanged)
    }

    private func press(_ n: Int) -> Bool {
        guard isEnabled, (0..<segmentCount).contains(n), isEnabled(forSegment: n) else { return false }
        selectedSegment = n
        needsDisplay = true
        return sendAction(action, to: target)
    }

    /// Other programs, such as a screen reader, find the buttons where they are drawn here. AppKit's are wider.
    private final class Cell: NSSegmentedCell {
        private var parts: [Part] = []

        override func accessibilityChildren() -> [Any]? {
            guard let control = controlView as? ClassicSegments else { return super.accessibilityChildren() }
            if parts.count != segmentCount { parts = (0..<segmentCount).map { Part($0, in: control, self) } }
            return parts
        }

        /// The chosen one has the keyboard. AppKit would name a button of its own, which is not among these.
        override var accessibilityFocusedUIElement: Any? {
            let parts = accessibilityChildren() as? [Part] ?? []
            return parts.first { $0.isChosen } ?? self
        }

        override func accessibilityHitTest(_ point: NSPoint) -> Any? {
            (accessibilityChildren() as? [Part])?.first { $0.accessibilityFrame().contains(point) } ?? self
        }
    }

    private final class Part: NSAccessibilityElement {
        private let n: Int
        private weak var control: ClassicSegments?

        init(_ n: Int, in control: ClassicSegments, _ cell: Cell) {
            (self.n, self.control) = (n, control)
            super.init()
            setAccessibilityRole(.radioButton)
            setAccessibilityParent(cell)
        }

        override func accessibilityLabel() -> String? {
            control?.toolTip(forSegment: n) ?? control?.image(forSegment: n)?.accessibilityDescription
        }
        var isChosen: Bool { control?.selectedSegment == n }

        override func accessibilityValue() -> Any? { NSNumber(value: isChosen) }
        override func isAccessibilityFocused() -> Bool { isChosen && control?.window?.firstResponder === control }
        override func isAccessibilityEnabled() -> Bool { control?.isEnabled == true && control?.isEnabled(forSegment: n) == true }
        override func accessibilityPerformPress() -> Bool { control?.press(n) ?? false }
        override func accessibilityFrame() -> NSRect {
            guard let control, let window = control.window else { return .zero }
            return window.convertToScreen(control.convert(control.place(n), to: nil))
        }
    }

    override var intrinsicContentSize: NSSize {
        NSSize(width: Classic.cell * Double(segmentCount) + 1, height: Classic.cell + 1)
    }

    override var alignmentRectInsets: NSEdgeInsets { NSEdgeInsets() }

    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            for n in 0..<segmentCount {
                let place = place(n)
                let picture = Classic.boxed(image(forSegment: n), pressed: n == selectedSegment)
                picture.draw(in: place, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
                if !isEnabled || !isEnabled(forSegment: n) { Classic.dim(place.insetBy(dx: 1, dy: 1), in: context) }
                if n == selectedSegment, Look.hasKeys(self) {
                    Classic.dottedBox(place.insetBy(dx: 2, dy: 2), Classic.white, in: context)
                }
            }
        }
    }

    override func becomeFirstResponder() -> Bool {
        needsDisplay = true
        return super.becomeFirstResponder()
    }

    override func resignFirstResponder() -> Bool {
        needsDisplay = true
        return super.resignFirstResponder()
    }

    override func mouseDown(with event: NSEvent) {
        _ = press(Int(convert(event.locationInWindow, from: nil).x / Classic.cell))
    }
}

final class ClassicLabel: NSTextField {
    override func draw(_ dirty: NSRect) { Classic.plainly { _ in super.draw(dirty) } }
}

/// A field to type in: a line round it, and two while it has the keyboard.
final class ClassicField: NSTextField {
    override init(frame: NSRect) {
        super.init(frame: frame)
        cell = Cell(textCell: "")
        (isEditable, isSelectable, isBezeled, isBordered) = (true, true, false, false)
        (drawsBackground, textColor) = (false, .black)
        (font, focusRingType) = (Classic.font, .none)
        cell?.isScrollable = true
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: 22) }

    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            Classic.box(bounds, line: currentEditor() == nil ? 1 : 2, in: context)
            super.draw(dirty)
            if !isEnabled { Classic.dim(bounds, in: context) }
        }
    }

    override func becomeFirstResponder() -> Bool {
        needsDisplay = true
        return super.becomeFirstResponder()
    }

    override func textDidEndEditing(_ notification: Notification) {
        super.textDidEndEditing(notification)
        needsDisplay = true
    }

    /// Pasted text comes with the signs of the Find/Replace panel.
    var hasSigns: Bool {
        get { editor.hasSigns }
        set { editor.hasSigns = newValue }
    }

    /// Not the window's, which would keep the colours for the fields of Modern.
    private lazy var editor: Editor = {
        let editor = Editor(frame: .zero)
        // With a layout manager all of it is drawn in `draw`.
        _ = editor.layoutManager
        editor.isFieldEditor = true
        editor.insertionPointColor = .black
        return editor
    }()

    private final class Cell: NSTextFieldCell {
        override func fieldEditor(for view: NSView) -> NSTextView? { (view as? ClassicField)?.editor }

        /// While the editor is put where the words are drawn: AppKit is not to move it in once more.
        private var placing = false

        override func drawingRect(forBounds place: NSRect) -> NSRect { placing ? place : place.insetBy(dx: 3, dy: 3) }

        override func edit(withFrame place: NSRect, in view: NSView, editor: NSText, delegate: Any?, event: NSEvent?) {
            let words = drawingRect(forBounds: place)
            placing = true
            defer { placing = false }
            super.edit(withFrame: words, in: view, editor: editor, delegate: delegate, event: event)
        }

        override func select(
            withFrame place: NSRect, in view: NSView, editor: NSText, delegate: Any?, start: Int, length: Int
        ) {
            let words = drawingRect(forBounds: place)
            placing = true
            defer { placing = false }
            super.select(withFrame: words, in: view, editor: editor, delegate: delegate, start: start, length: length)
        }
    }

    private final class Editor: NSTextView {
        /// AppKit sets its own whenever a field gets the keyboard.
        override var selectedTextAttributes: [NSAttributedString.Key: Any] {
            get { [.backgroundColor: NSColor.black, .foregroundColor: NSColor.white] }
            set {}
        }

        override func draw(_ dirty: NSRect) { Classic.plainly { _ in super.draw(dirty) } }

        var hasSigns = false
        override func paste(_ sender: Any?) { if hasSigns { pasteWithSigns() } else { super.paste(sender) } }
    }
}

/// A scroll bar with an arrow at each end, which macOS's have no more: it scrolls by itself.
final class ClassicScroller: NSScroller {
    /// How far an arrow scrolls; nil: as far as the scroll view's lines.
    var step: Double?
    static let wide = 16.0
    private var upright: Bool { bounds.height > bounds.width }
    private var long: Double { upright ? bounds.height : bounds.width }
    private var scrolled: NSScrollView? { superview as? NSScrollView }

    override class var isCompatibleWithOverlayScrollers: Bool { false }
    override class func scrollerWidth(for size: NSControl.ControlSize, scrollerStyle: NSScroller.Style) -> CGFloat { wide }

    override var doubleValue: Double { didSet { needsDisplay = true } }
    override var knobProportion: CGFloat { didSet { needsDisplay = true } }

    /// Where the box that stands for the window begins and ends; nil if everything is in sight.
    private var thumb: (from: Double, to: Double)? {
        let room = long - 2 * Self.wide
        guard isEnabled, knobProportion < 1, room > Self.wide else { return nil }
        let size = max(Self.wide, (room * knobProportion).rounded())
        let from = Self.wide + (min(max(doubleValue, 0), 1) * (room - size)).rounded()
        return (from, from + size)
    }

    private func place(_ from: Double, _ to: Double) -> CGRect {
        upright
            ? CGRect(x: 0, y: from, width: bounds.width, height: to - from)
            : CGRect(x: from, y: 0, width: to - from, height: bounds.height)
    }

    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            let (end, ends) = (long - Self.wide, [place(0, Self.wide), place(long - Self.wide, long)])
            if let thumb {
                Classic.tile(Classic.light, over: bounds, in: context)
                // It shares its lines with the arrows beside it.
                Classic.box(place(max(thumb.from, Self.wide), min(thumb.to, end)), in: context)
            } else {
                context.setFillColor(Classic.white)
                context.fill(bounds)
            }
            context.setFillColor(Classic.white)
            context.fill(ends)
            context.setFillColor(Classic.black)
            context.fill([place(Self.wide - 1, Self.wide), place(end, end + 1)])
            // The one that lies may have the styles under it: it has a line there too.
            context.fill(upright ? CGRect(x: 0, y: 0, width: 1, height: long) : CGRect(x: 0, y: 0, width: long, height: 1))
            if !upright { context.fill(CGRect(x: 0, y: bounds.height - 1, width: long, height: 1)) }
            let ways: [(Classic.Way, Double, Double)] =
                upright ? [(.up, 4, 10), (.down, 4, long - 10)] : [(.left, 10, 4), (.right, long - 10, 4)]
            for (way, x, y) in ways { Classic.triangle(way, x: x, y: y, in: context) }
            if let pressed { Classic.invert(ends[pressed].insetBy(dx: 1, dy: 1), in: context) }
        }
    }

    /// The arrow that is held down.
    private var pressed: Int? { didSet { needsDisplay = true } }

    override func mouseDown(with event: NSEvent) {
        let at = along(event)
        if at < Self.wide || at >= long - Self.wide {
            let far = step ?? (upright ? scrolled?.verticalLineScroll : scrolled?.horizontalLineScroll) ?? 10
            pressed = at < Self.wide ? 0 : 1
            hold { self.scroll(by: at < Self.wide ? -far : far) }
            pressed = nil
        } else if let thumb, at >= thumb.from, at < thumb.to {
            drag(from: at)
        } else if thumb != nil {
            let window = scrolled?.contentView.bounds.size ?? .zero
            let far = max((upright ? window.height : window.width) - 16, 16)
            var mouse = at
            // As far as the mouse, and no further.
            hold {
                guard let thumb = self.thumb else { return }
                if mouse < thumb.from { self.scroll(by: -far) } else if mouse >= thumb.to { self.scroll(by: far) }
                mouse = self.window.map { self.along($0.mouseLocationOutsideOfEventStream) } ?? at
            }
        }
    }

    private func along(_ event: NSEvent) -> Double { along(event.locationInWindow) }

    private func along(_ place: NSPoint) -> Double {
        let p = convert(place, from: nil)
        return upright ? p.y : p.x
    }

    /// Does it at once, and again and again while the mouse button is down.
    private func hold(_ work: () -> Void) {
        work()
        var next = Date(timeIntervalSinceNow: 0.35)
        while true {
            if window?.nextEvent(matching: .leftMouseUp, until: next, inMode: .eventTracking, dequeue: true) != nil { return }
            work()
            window?.displayIfNeeded()
            next = Date(timeIntervalSinceNow: 0.05)
        }
    }

    private func drag(from start: Double) {
        guard let window, let thumb, let view = scrolled, let whole = view.documentView?.frame.size else { return }
        let before = view.contentView.bounds.origin
        let room = long - 2 * Self.wide - (thumb.to - thumb.from)
        let seen = view.contentView.bounds.size
        let most = upright ? whole.height - seen.height : whole.width - seen.width
        while let event = window.nextEvent(matching: [.leftMouseDragged, .leftMouseUp]), event.type != .leftMouseUp {
            scroll(to: (upright ? before.y : before.x) + (along(event) - start) / max(room, 1) * most)
        }
    }

    private func scroll(by points: Double) {
        let at = scrolled?.contentView.bounds.origin ?? .zero
        scroll(to: (upright ? at.y : at.x) + points)
    }

    private func scroll(to place: Double) {
        guard let view = scrolled, let whole = view.documentView?.frame.size else { return }
        let clip = view.contentView
        var at = clip.bounds.origin
        if upright {
            at.y = min(max(0, place), max(0, whole.height - clip.bounds.height))
        } else {
            at.x = min(max(0, place), max(0, whole.width - clip.bounds.width))
        }
        clip.scroll(to: at)
        view.reflectScrolledClipView(clip)
    }
}

/// The square where two scroll bars meet.
final class ClassicCorner: NSView {
    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            context.setFillColor(Classic.black)
            context.fill(bounds)
            context.setFillColor(Classic.white)
            context.fill(CGRect(x: 1, y: 1, width: bounds.width - 1, height: bounds.height - 2))
        }
    }
}

/// A row of a list: black while it is chosen.
final class ClassicRow: NSTableRowView {
    override var isSelected: Bool { didSet { colour() } }

    override func didAddSubview(_ view: NSView) {
        super.didAddSubview(view)
        colour()
    }

    private func colour() {
        for case let label as NSTextField in subviews { label.textColor = isSelected ? .white : .black }
    }

    override func drawSelection(in dirty: NSRect) {
        NSColor.black.setFill()
        bounds.fill()
    }
}
