import AppKit
import Core

/// The ruler: buttons for alignment, tabs and line spacing, over a scale with the margins'
/// markers and the tab stops.
final class RulerBar: NSView, NSTextFieldDelegate {
    static var height: Double { Look.isClassic ? 68 : 69 }

    /// Does something to the document.
    var act: (((Session) -> Void) -> Void)?
    /// Gives the keyboard back to the text.
    var leave: (() -> Void)?
    private let scale = RulerScale(frame: .zero)
    private let alignment = Look.segments(Segments())
    private let spacing = Look.field("16")
    private let kind = Look.popUp()
    private var row = NSStackView()
    private lazy var start = row.leadingAnchor.constraint(equalTo: leadingAnchor, constant: Self.edge)
    private static let edge = 10.0

    override init(frame: NSRect) {
        super.init(frame: frame)
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel("Ruler".said)
        let looks = [
            ("text.alignleft", "Align left"), ("text.justify", "Justify"), ("text.aligncenter", "Centre"),
            ("text.alignright", "Align right"),
        ]
        alignment.segmentCount = looks.count
        alignment.trackingMode = .selectOne
        for (n, (symbol, title)) in looks.enumerated() {
            alignment.setImage(Look.icon(symbol, title), forSegment: n)
            alignment.setToolTip(title.said, forSegment: n)
        }
        alignment.setAccessibilityLabel("Alignment".said)
        alignment.target = self
        alignment.action = #selector(align)
        let wells = NSStackView(views: TabShape.allCases.map { TabWell($0, scale) })
        // Classic's buttons share the lines between them.
        wells.spacing = Look.isClassic ? -1 : 2
        spacing.alignment = .right
        spacing.toolTip = "Line spacing in points".said
        spacing.setAccessibilityLabel("Line spacing in points".said)
        spacing.target = self
        spacing.action = #selector(space)
        spacing.delegate = self
        (spacing.cell as? NSTextFieldCell)?.sendsActionOnEndEditing = true
        kind.addItems(withTitles: ["Flexible".said, "Fixed".said])
        kind.toolTip = "Fixed spacing stays as it is; flexible spacing grows with larger type".said
        kind.setAccessibilityLabel("Kind of line spacing".said)
        kind.target = self
        kind.action = #selector(chooseKind)
        let closer = SpacingButton(-1, "Less line spacing") { [weak self] in self?.widen(by: -1, goingOn: $0) }
        let wider = SpacingButton(1, "More line spacing") { [weak self] in self?.widen(by: 1, goingOn: $0) }
        row = NSStackView(views: [alignment, wells, closer, wider, spacing, kind])
        row.spacing = 14
        row.setCustomSpacing(Look.isClassic ? -1 : 2, after: closer)
        row.setCustomSpacing(Look.isClassic ? 10 : 6, after: wider)
        row.setCustomSpacing(Look.isClassic ? 10 : 4, after: spacing)
        let edge = Look.line()
        for view in [row, scale, edge] {
            view.translatesAutoresizingMaskIntoConstraints = false
            addSubview(view)
        }
        Look.shrink([spacing, kind])
        NSLayoutConstraint.activate([
            start,
            row.topAnchor.constraint(equalTo: topAnchor, constant: Look.isClassic ? 5 : 4),
            row.heightAnchor.constraint(equalToConstant: Look.isClassic ? 26 : 24),
            spacing.widthAnchor.constraint(equalToConstant: 40),
            scale.leadingAnchor.constraint(equalTo: leadingAnchor),
            scale.trailingAnchor.constraint(equalTo: trailingAnchor),
            scale.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -1),
            scale.heightAnchor.constraint(equalToConstant: RulerScale.height),
            edge.leadingAnchor.constraint(equalTo: leadingAnchor),
            edge.trailingAnchor.constraint(equalTo: trailingAnchor),
            edge.bottomAnchor.constraint(equalTo: bottomAnchor),
        ])
        if Look.isClassic { Look.addLine(to: self, at: scale.topAnchor) }
        scale.act = { [weak self] in self?.act?($0) }
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// `paperLeft` is where the paper's left edge is in the window, and `zoom` how large the page shows there.
    func show(_ ruler: Format.Ruler, paperLeft: Double, zoom: Double) {
        scale.show(ruler, paperLeft: paperLeft, zoom: zoom)
        // In Modern the buttons begin over the paper's left edge, as the scale does, as far as there is room for them.
        let most: Double = bounds.width - rowWidth - Self.edge
        let from: Double = Look.isClassic ? Self.edge : max(Self.edge, min(paperLeft, most))
        if start.constant != from { start.constant = from }
        // This is done after every key, and AppKit lays the window out again for some of these, also when they get what
        // they had.
        if alignment.selectedSegment != ruler.alignment { alignment.selectedSegment = ruler.alignment }
        let fixed = ruler.fixed ? 1 : 0
        points = ruler.spacing.said
        if spacing.currentEditor() == nil {
            wasTyped = false
            if spacing.stringValue != points { spacing.stringValue = points }
        }
        if kind.indexOfSelectedItem != fixed { kind.selectItem(at: fixed) }
    }

    /// What is in the row stays as wide as it is: a look or a language has a ruler of its own.
    private lazy var rowWidth = Double(row.fittingSize.width)

    @objc private func align() {
        let chosen = alignment.selectedSegment
        let key = Session.MarkerKey(NSApp.currentEvent?.modifierFlags ?? [])
        act? { $0.align(chosen, with: key) }
    }

    /// The line spacing in words, as the document has it.
    private var points = ""
    /// Whether something was typed in the field since the keyboard went there, be it the same number.
    private var wasTyped = false

    func controlTextDidChange(_ notification: Notification) { wasTyped = true }

    @objc private func space() {
        // AppKit also sends this for a field that was only looked at: paragraphs with another spacing keep that.
        guard wasTyped || spacing.stringValue != points else { return }
        wasTyped = false
        guard let typed = Double(typed: spacing.stringValue), typed >= 1 else {
            spacing.stringValue = points
            return NSSound.beep()
        }
        act? { $0.setSpacing(typed) }
    }

    /// Return and Tab in the line spacing use it and go back to the text, as OK in WriteNow's dialog did: what is typed
    /// next belongs there. With what is no number the field keeps the keyboard. Escape is `Ways`'.
    func control(_ control: NSControl, textView: NSTextView, doCommandBy selector: Selector) -> Bool {
        guard [#selector(NSResponder.insertNewline), #selector(NSResponder.insertTab)].contains(selector) else { return false }
        if Double(typed: textView.string).map({ $0 >= 1 }) == true { leave?() } else { NSSound.beep() }
        return true
    }

    private func widen(by points: Int, goingOn: Bool) {
        let key = Session.MarkerKey(NSEvent.modifierFlags)
        act? { $0.addSpacing(points, with: key, goingOn: goingOn) }
        Voice.say("\(spacing.stringValue) point".said, in: window)
    }

    @objc private func chooseKind() {
        let fixed = kind.indexOfSelectedItem == 1
        let key = Session.MarkerKey(NSEvent.modifierFlags)
        act? { $0.setFixedSpacing(fixed, with: key) }
    }
}

/// A point less or more line spacing: at once, and held down on after half a second, five points a
/// second (spec/ruler.md, R4).
final class SpacingButton: NSButton {
    private let press: (Bool) -> Void
    private var started = false

    /// `press` gets whether the button has been down since the last call.
    init(_ points: Int, _ title: String, press: @escaping (Bool) -> Void) {
        self.press = press
        let title = title.said
        super.init(frame: .zero)
        (bezelStyle, imagePosition, toolTip) = (.texturedRounded, .imageOnly, title)
        image = Self.lines(gap: points < 0 ? 2.5 : 4)
        image?.accessibilityDescription = title
        setAccessibilityLabel(title)
        if Look.isClassic {
            let icon = Classic.icon(points < 0 ? "less space" : "more space")
            setButtonType(.momentaryChange)
            (isBordered, focusRingType) = (false, .none)
            (image, alternateImage) = (Classic.boxed(icon), Classic.boxed(icon, pressed: true))
            image?.accessibilityDescription = title
        }
        (target, action) = (self, #selector(go))
        sendAction(on: [.leftMouseDown, .periodic])
        setPeriodicDelay(0.5, interval: 0.2)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override func mouseDown(with event: NSEvent) {
        started = false
        super.mouseDown(with: event)
        started = false
    }

    /// The mouse leaves the keyboard where it is.
    override var acceptsFirstResponder: Bool { isEnabled && NSApp.currentEvent?.type != .leftMouseDown }

    override func keyDown(with event: NSEvent) {
        if event.presses { press(false) } else { super.keyDown(with: event) }
    }

    override func accessibilityPerformPress() -> Bool {
        press(false)
        return true
    }

    override func draw(_ dirty: NSRect) {
        super.draw(dirty)
        Classic.ring(bounds.insetBy(dx: 2, dy: 2), of: self)
    }

    override func becomeFirstResponder() -> Bool {
        needsDisplay = true
        return super.becomeFirstResponder()
    }

    override func resignFirstResponder() -> Bool {
        needsDisplay = true
        return super.resignFirstResponder()
    }

    @objc private func go() {
        press(started)
        started = true
    }

    /// Lines of text, close together or far apart.
    private static func lines(gap: Double) -> NSImage {
        let image = NSImage(size: NSSize(width: 16, height: 14), flipped: true) { room in
            NSColor.black.setFill()
            for y in stride(from: 1.0, to: room.height, by: gap) { NSRect(x: 1, y: y, width: 14, height: 1).fill() }
            return true
        }
        image.isTemplate = true
        return image
    }
}

extension Session.MarkerKey {
    /// Shift counts before Command, as in WriteNow (spec/ruler.md).
    init(_ held: NSEvent.ModifierFlags) {
        self = held.contains(.shift) ? .shift : held.contains(.command) ? .command : .none
    }
}

/// The four kinds of tab stop, drawn round their place on the scale.
enum TabShape: Int, CaseIterable {
    case left, centre, right, decimal

    var title: String { ["Left tab", "Centre tab", "Right tab", "Decimal tab"][rawValue] }

    func path(at p: CGPoint) -> NSBezierPath {
        let path = NSBezierPath()
        let line = { (points: [(Double, Double)]) in
            path.move(to: NSPoint(x: p.x + points[0].0, y: p.y + points[0].1))
            for (x, y) in points.dropFirst() { path.line(to: NSPoint(x: p.x + x, y: p.y + y)) }
            path.close()
        }
        switch self {
        case .left: line([(-1, 0), (-1, 9), (5, 4.5)])
        case .centre: line([(0, 0), (4.5, 4.5), (0, 9), (-4.5, 4.5)])
        case .right: line([(1, 0), (1, 9), (-5, 4.5)])
        case .decimal:
            line([(-4, 1), (4, 1), (4, 9), (-4, 9)])
            line([(-1.5, 3.5), (-1.5, 6.5), (1.5, 6.5), (1.5, 3.5)])
            path.windingRule = .evenOdd
        }
        return path
    }
}

/// Where new tab stops are dragged from onto the scale. Return or the space bar puts one behind the last.
final class TabWell: KeyView {
    private let shape: TabShape
    private weak var scale: RulerScale?

    init(_ shape: TabShape, _ scale: RulerScale) {
        (self.shape, self.scale) = (shape, scale)
        super.init(frame: .zero)
        toolTip = "\(shape.title): drag it onto the ruler, or press Return".said
        setAccessibilityElement(true)
        setAccessibilityRole(.button)
        setAccessibilityLabel(shape.title.said)
        setAccessibilityHelp("Drag it onto the ruler, or press Return".said)
        let side = Look.isClassic ? Classic.cell + 1 : 22
        widthAnchor.constraint(equalToConstant: side).isActive = true
        heightAnchor.constraint(equalToConstant: side).isActive = true
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var ring: NSRect { Look.isClassic ? bounds.insetBy(dx: 2, dy: 2) : bounds }

    override func draw(_ dirty: NSRect) {
        if Look.isClassic { Classic.plainly { Classic.box(bounds, in: $0) } }
        Look.fill(shape.path(at: CGPoint(x: bounds.midX, y: Look.isClassic ? 8 : 7)), Look.now.ink)
        drawRing()
    }

    override func mouseDown(with event: NSEvent) { scale?.drag(.tab(shape, from: nil), from: event) }

    override func keyDown(with event: NSEvent) {
        if event.presses { scale?.add(shape, held: event.modifierFlags) } else { super.keyDown(with: event) }
    }

    override func accessibilityPerformPress() -> Bool {
        scale?.add(shape, held: [])
        return true
    }
}

/// A margin's marker or a tab stop, for the keys and for a screen reader: the scale draws it and has the mouse.
final class RulerHandle: KeyView {
    private weak var scale: RulerScale?
    private(set) var thing: RulerScale.Thing
    private(set) var place: Double

    init(_ thing: RulerScale.Thing, at place: Double, on scale: RulerScale) {
        (self.scale, self.thing, self.place) = (scale, thing, place)
        super.init(frame: .zero)
        setAccessibilityElement(true)
        setAccessibilityRole(.slider)
        setAccessibilityOrientation(.horizontal)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    func take(_ thing: RulerScale.Thing, at place: Double, _ frame: NSRect) {
        (self.thing, self.place, self.frame) = (thing, place, frame)
        toolTip = thing.title.said
        setAccessibilityLabel(thing.title.said)
        noteFocusRingMaskChanged()
        needsDisplay = true
    }

    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func draw(_ dirty: NSRect) { drawRing() }

    /// The arrows move it by a step of a drag, with Option by a point; Delete takes a tab away.
    override func keyDown(with event: NSEvent) {
        let held = event.modifierFlags
        switch event.specialKey {
        case .leftArrow?, .downArrow?: scale?.move(self, by: -1, held: held)
        case .rightArrow?, .upArrow?: scale?.move(self, by: 1, held: held)
        case .delete?, .backspace?, .deleteForward?:
            if thing.isTab { scale?.remove(self, held: held) } else { NSSound.beep() }
        default: super.keyDown(with: event)
        }
    }

    // In the numbers of the scale.
    override func accessibilityValue() -> Any? { scale?.inNumbers(place).map { NSNumber(value: $0) } }
    override func accessibilityValueDescription() -> String? {
        scale?.inNumbers(place).map(\.said)
    }
    override func accessibilityMinValue() -> Any? { NSNumber(value: 0) }
    override func accessibilityMaxValue() -> Any? { scale?.inNumbers(.infinity).map { NSNumber(value: $0) } }

    override func accessibilityPerformIncrement() -> Bool {
        scale?.move(self, by: 1, held: [])
        return true
    }

    override func accessibilityPerformDecrement() -> Bool {
        scale?.move(self, by: -1, held: [])
        return true
    }

    override func accessibilityPerformDelete() -> Bool {
        if thing.isTab { scale?.remove(self, held: []) }
        return thing.isTab
    }

    override func isAccessibilitySelectorAllowed(_ selector: Selector) -> Bool {
        if selector == #selector(accessibilityPerformDelete) { return thing.isTab }
        return super.isAccessibilitySelectorAllowed(selector)
    }
}

/// The scale in inches or centimetres. Its places are points from the ruler's 0, as the core gives them.
final class RulerScale: NSView {
    static var height: Double { Look.isClassic ? 31 : 38 }

    enum Thing {
        case marker(Session.Marker)
        case tab(TabShape, from: Double?)

        var title: String {
            switch self {
            case .tab(let shape, _): return shape.title
            case .marker(.left): return "Left margin"
            case .marker(.firstLine): return "First line"
            case .marker(.right): return "Right margin"
            }
        }

        var isTab: Bool { if case .tab = self { return true } else { return false } }
    }

    var act: (((Session) -> Void) -> Void)?
    private var ruler: Format.Ruler?
    private var (paperLeft, zoom) = (0.0, 1.0)
    /// What is being dragged, and where it is now; nil off the scale.
    private var dragged: (thing: Thing, at: Double?)?
    private var handles: [RulerHandle] = []
    /// Where the thing with the keyboard is going.
    private var going: Double?

    override init(frame: NSRect) {
        super.init(frame: frame)
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
        setAccessibilityLabel("Margins and tabs".said)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }

    func show(_ ruler: Format.Ruler, paperLeft: Double, zoom: Double) {
        // Most of what is done to the text changes nothing here.
        if ruler == self.ruler, paperLeft == self.paperLeft, zoom == self.zoom { return }
        let had = handles.first { window?.firstResponder === $0 }
        let (title, place) = (had?.thing.title, going ?? had?.place ?? 0)
        (self.ruler, self.paperLeft, self.zoom) = (ruler, paperLeft, zoom)
        let now = things
        while handles.count < now.count {
            let handle = RulerHandle(now[handles.count].0, at: 0, on: self)
            handles.append(handle)
            addSubview(handle)
        }
        for (handle, (thing, place)) in zip(handles, now) {
            handle.take(thing, at: place, reach(thing, at: place))
        }
        // What has the keyboard is somewhere else in the row now, or another one is the nearest.
        if let title { focus(title, at: place) }
        while handles.count > now.count { handles.removeLast().removeFromSuperview() }
        needsDisplay = true
    }

    // MARK: Keys

    /// Gives the keyboard to the nearest thing of that name, or of all.
    private func focus(_ title: String, at place: Double) {
        let there = handles.prefix(things.count)
        let named = there.filter { $0.thing.title == title }
        let nearest = (named.isEmpty ? Array(there) : named).min { abs($0.place - place) < abs($1.place - place) }
        guard let best = nearest, let window, window.firstResponder !== best else { return }
        window.makeFirstResponder(best)
    }

    func add(_ shape: TabShape, held: NSEvent.ModifierFlags) {
        guard let place = ruler?.nextTab else { return }
        drop(.tab(shape, from: nil), at: place, held: held)
        focus(shape.title, at: place)
    }

    func move(_ handle: RulerHandle, by way: Double, held: NSEvent.ModifierFlags) {
        guard let to = ruler?.moved(handle.place, by: way, freely: held.contains(.option)), to != handle.place else { return }
        going = to
        defer { going = nil }
        drop(handle.thing, at: to, held: held)
        NSAccessibility.post(element: handle, notification: .valueChanged)
    }

    func remove(_ handle: RulerHandle, held: NSEvent.ModifierFlags) { drop(handle.thing, at: nil, held: held) }

    /// A place as the scale has it, and its end for one beyond that.
    func inNumbers(_ place: Double) -> Double? { ruler.map { $0.inNumbers(min(place, $0.width)) } }

    private func x(_ place: Double) -> Double { paperLeft + ((ruler?.origin ?? 0) + place) * zoom }

    private func path(_ thing: Thing, at place: Double) -> NSBezierPath {
        let x = x(place)
        switch thing {
        case .tab(let shape, _): return shape.path(at: CGPoint(x: x, y: 17))
        case .marker(.firstLine):
            // In Modern it has a row of its own, below the left margin's.
            let circle = Look.isClassic ? NSRect(x: x - 3, y: 24, width: 6, height: 6) : NSRect(x: x - 4, y: 27, width: 8, height: 8)
            return NSBezierPath(ovalIn: circle)
        case .marker:
            let path = NSBezierPath()
            path.move(to: NSPoint(x: x, y: 17))
            path.line(to: NSPoint(x: x + 5, y: 24))
            path.line(to: NSPoint(x: x - 5, y: 24))
            path.close()
            return path
        }
    }

    /// Where the pointer can take it: in Modern the margins' have more room round them.
    private func reach(_ thing: Thing, at place: Double) -> NSRect {
        let drawn = path(thing, at: place).bounds.integral
        guard !Look.isClassic, !thing.isTab else { return drawn.insetBy(dx: -2, dy: -1) }
        if case .marker(.firstLine) = thing { return NSRect(x: drawn.midX - 9, y: 26, width: 18, height: 12) }
        return NSRect(x: drawn.midX - 9, y: 16, width: 18, height: 10)
    }

    private var small: [NSAttributedString.Key: Any] { [.font: Look.now.numberFont, .foregroundColor: Look.now.numbers] }

    /// In Modern the margins' names stand beside them, where there is room, and can be dragged as well.
    private var names: [(thing: Thing, place: Double, text: String, frame: NSRect)] {
        guard !Look.isClassic else { return [] }
        let all = things
        return all.compactMap { thing, place in
            guard case .marker(let marker) = thing else { return nil }
            let text = thing.title.said
            let size = text.size(withAttributes: small)
            let own = reach(thing, at: place)
            let frame = NSRect(
                x: marker == .left ? own.minX - size.width - 1 : own.maxX + 1, y: own.midY - size.height / 2,
                width: size.width, height: size.height)
            let covers = all.contains { other, at in other.isTab && reach(other, at: at).intersects(frame.insetBy(dx: 0, dy: 3)) }
            return frame.minX < 0 || frame.maxX > bounds.width || covers ? nil : (thing, place, text, frame)
        }
    }

    private var things: [(Thing, Double)] {
        guard let ruler else { return [] }
        let tabs = ruler.tabs.map { (Thing.tab(TabShape(rawValue: $0.kind) ?? .left, from: $0.at), $0.at) }
        return tabs + [(.marker(.right), ruler.right), (.marker(.left), ruler.left), (.marker(.firstLine), ruler.first)]
    }

    override func draw(_ dirty: NSRect) {
        guard let ruler else { return }
        let look = Look.now
        Look.begin()
        look.paper.setFill()
        NSRect(x: x(0), y: 0, width: ruler.width * zoom, height: 16).fill()
        look.ink.setFill()
        let attributes: [NSAttributedString.Key: Any] = [.font: look.numberFont, .foregroundColor: look.numbers]
        let top = Look.isClassic ? -4.0 : 0
        let tick = ruler.number / Double(ruler.ticks)
        for n in 0...Int(ruler.width / tick) {
            let place = (Double(n) * tick).rounded(.down)
            let long = n % ruler.ticks == 0 ? 16.0 : 2 * n % ruler.ticks == 0 ? 7 : 4
            // Closer than that the smallest are a grey band.
            if long == 4, tick * zoom < 4 { continue }
            NSRect(x: x(place).rounded(), y: 16 - long, width: 1, height: long).fill()
            if n % ruler.ticks == 0, (ruler.width - place) * zoom > 12 {
                String(n / ruler.ticks).draw(at: NSPoint(x: x(place) + 4, y: top), withAttributes: attributes)
            }
        }
        for (thing, place) in things { Look.fill(path(thing, at: place), look.ink) }
        guard let dragged else {
            for name in names { name.text.draw(at: name.frame.origin, withAttributes: small) }
            return
        }
        guard let at = dragged.at else { return }
        Look.fill(path(dragged.thing, at: at), look.accent)
        guard !Look.isClassic else { return }
        // What is held has its name and its place beside it.
        let text = "\(dragged.thing.title.said) \(ruler.inNumbers(at).said)"
        var held = small
        held[.foregroundColor] = look.accent
        let size = text.size(withAttributes: held)
        text.draw(at: NSPoint(x: max(0, min(x(at) + 12, bounds.width - size.width - 4)), y: 25), withAttributes: held)
    }

    override func mouseDown(with event: NSEvent) {
        let p = convert(event.locationInWindow, from: nil)
        // The one drawn last lies on top.
        let hit = things.last { reach($0.0, at: $0.1).contains(p) } ?? names.first { $0.frame.contains(p) }.map { ($0.thing, $0.place) }
        guard let hit else { return }
        // In Modern what was taken beside the mark, or by its name, moves as far as the pointer does.
        drag(hit.0, from: event, grip: Look.isClassic ? 0 : p.x - x(hit.1))
    }

    /// Follows the mouse until it is let go, and gives the core where that is.
    func drag(_ thing: Thing, from down: NSEvent, grip: Double = 0) {
        guard let window, let ruler else { return }
        var moved = false
        var last = down
        while let event = window.nextEvent(matching: [.leftMouseDragged, .leftMouseUp]) {
            last = event
            let start = down.locationInWindow
            moved = moved || hypot(event.locationInWindow.x - start.x, event.locationInWindow.y - start.y) > 2
            if event.type == .leftMouseUp { break }
            dragged = moved ? (thing, place(of: event, on: ruler, grip)) : nil
            needsDisplay = true
        }
        dragged = nil
        needsDisplay = true
        guard moved else { return }
        drop(thing, at: place(of: last, on: ruler, grip), held: last.modifierFlags)
    }

    private func place(of event: NSEvent, on ruler: Format.Ruler, _ grip: Double) -> Double? {
        let p = convert(event.locationInWindow, from: nil)
        guard p.y > -12, p.y < bounds.height + 12 else { return nil }
        let place = (p.x - grip - x(0)) / zoom
        let free = event.modifierFlags.contains(.option)
        // What is dragged shows where it will land.
        return min(max(free ? place.rounded() : ruler.stepped(place), 0), ruler.width)
    }

    /// Lets a tab stop go on the scale or off it, or a margin's marker on it.
    func drop(_ thing: Thing, at place: Double?, held: NSEvent.ModifierFlags) {
        switch thing {
        case .tab(let shape, let from):
            guard from != nil || place != nil else { return }
            act? { $0.dragTab(from: from, to: place, kind: shape.rawValue, with: .init(held)) }
        case .marker(let marker):
            guard let place else { return }
            act? { $0.dropMarker(marker, at: place, with: .init(held)) }
        }
    }
}
