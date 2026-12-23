import AppKit
import Core

/// The ruler: buttons for alignment, tabs and line spacing, over a scale with the margins'
/// markers and the tab stops.
final class RulerBar: NSView, NSTextFieldDelegate {
    static var height: Double { Look.isClassic ? 68 : 62 }

    /// Does something to the document.
    var act: (((Session) -> Void) -> Void)?
    private let scale = RulerScale(frame: .zero)
    private let alignment = Look.segments(NSSegmentedControl())
    private let spacing = Look.field("16")
    private let kind = Look.popUp()

    override init(frame: NSRect) {
        super.init(frame: frame)
        let looks = [
            ("text.alignleft", "Align left"), ("text.justify", "Justify"), ("text.aligncenter", "Centre"),
            ("text.alignright", "Align right"),
        ]
        alignment.segmentCount = looks.count
        alignment.trackingMode = .selectOne
        for (n, (symbol, title)) in looks.enumerated() {
            alignment.setImage(Look.icon(symbol, title), forSegment: n)
            alignment.setToolTip(title, forSegment: n)
        }
        alignment.target = self
        alignment.action = #selector(align)
        let wells = NSStackView(views: TabShape.allCases.map { TabWell($0, scale) })
        // Classic's buttons share the lines between them.
        wells.spacing = Look.isClassic ? -1 : 2
        spacing.alignment = .right
        spacing.toolTip = "Line spacing in points"
        spacing.setAccessibilityLabel("Line spacing in points")
        spacing.target = self
        spacing.action = #selector(space)
        (spacing.cell as? NSTextFieldCell)?.sendsActionOnEndEditing = true
        kind.addItems(withTitles: ["Flexible", "Fixed"])
        kind.toolTip = "Fixed spacing stays as it is; flexible spacing grows with larger type"
        kind.target = self
        kind.action = #selector(chooseKind)
        let closer = SpacingButton(-1, "Less line spacing") { [weak self] in self?.widen(by: -1, goingOn: $0) }
        let wider = SpacingButton(1, "More line spacing") { [weak self] in self?.widen(by: 1, goingOn: $0) }
        let row = NSStackView(views: [alignment, wells, closer, wider, spacing, kind])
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
            row.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 10),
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

    /// `paperLeft` is where the paper's left edge is in the window.
    func show(_ ruler: Format.Ruler, paperLeft: Double) {
        scale.show(ruler, paperLeft: paperLeft)
        alignment.selectedSegment = ruler.alignment
        if spacing.currentEditor() == nil { spacing.doubleValue = ruler.spacing }
        kind.selectItem(at: ruler.fixed ? 1 : 0)
    }

    @objc private func align() {
        let chosen = alignment.selectedSegment
        let key = Session.MarkerKey(NSApp.currentEvent?.modifierFlags ?? [])
        act? { $0.align(chosen, with: key) }
    }

    @objc private func space() {
        let points = spacing.doubleValue
        guard points >= 1 else { return NSSound.beep() }
        act? { $0.setSpacing(points) }
    }

    private func widen(by points: Int, goingOn: Bool) {
        let key = Session.MarkerKey(NSEvent.modifierFlags)
        act? { $0.addSpacing(points, with: key, goingOn: goingOn) }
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
        super.init(frame: .zero)
        (bezelStyle, imagePosition, toolTip) = (.texturedRounded, .imageOnly, title)
        image = Self.lines(gap: points < 0 ? 2.5 : 4)
        image?.accessibilityDescription = title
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

/// Where new tab stops are dragged from onto the scale.
final class TabWell: NSView {
    private let shape: TabShape
    private weak var scale: RulerScale?

    init(_ shape: TabShape, _ scale: RulerScale) {
        (self.shape, self.scale) = (shape, scale)
        super.init(frame: .zero)
        toolTip = "\(shape.title): drag it onto the ruler"
        setAccessibilityElement(true)
        setAccessibilityLabel(shape.title)
        let side = Look.isClassic ? Classic.cell + 1 : 22
        widthAnchor.constraint(equalToConstant: side).isActive = true
        heightAnchor.constraint(equalToConstant: side).isActive = true
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }

    override func draw(_ dirty: NSRect) {
        if Look.isClassic { Classic.plainly { Classic.box(bounds, in: $0) } }
        Look.fill(shape.path(at: CGPoint(x: bounds.midX, y: Look.isClassic ? 8 : 7)), Look.now.ink)
    }

    override func mouseDown(with event: NSEvent) { scale?.drag(.tab(shape, from: nil), from: event) }
}

/// The scale in inches or centimetres. Its places are points from the ruler's 0, as the core gives them.
final class RulerScale: NSView {
    static let height = 31.0

    enum Thing {
        case marker(Session.Marker)
        case tab(TabShape, from: Double?)
    }

    var act: (((Session) -> Void) -> Void)?
    private var ruler: Format.Ruler?
    private var paperLeft = 0.0
    /// What is being dragged, and where it is now; nil off the scale.
    private var dragged: (thing: Thing, at: Double?)?

    override var isFlipped: Bool { true }

    func show(_ ruler: Format.Ruler, paperLeft: Double) {
        (self.ruler, self.paperLeft) = (ruler, paperLeft)
        needsDisplay = true
    }

    private func x(_ place: Double) -> Double { paperLeft + (ruler?.origin ?? 0) + place }

    private func path(_ thing: Thing, at place: Double) -> NSBezierPath {
        let x = x(place)
        switch thing {
        case .tab(let shape, _): return shape.path(at: CGPoint(x: x, y: 17))
        case .marker(.firstLine): return NSBezierPath(ovalIn: NSRect(x: x - 3, y: 24, width: 6, height: 6))
        case .marker:
            let path = NSBezierPath()
            path.move(to: NSPoint(x: x, y: 17))
            path.line(to: NSPoint(x: x + 5, y: 24))
            path.line(to: NSPoint(x: x - 5, y: 24))
            path.close()
            return path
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
        NSRect(x: x(0), y: 0, width: ruler.width, height: 16).fill()
        look.ink.setFill()
        let attributes: [NSAttributedString.Key: Any] = [.font: look.numberFont, .foregroundColor: look.numbers]
        let top = Look.isClassic ? -4.0 : 0
        let tick = ruler.number / Double(ruler.ticks)
        for n in 0...Int(ruler.width / tick) {
            let place = (Double(n) * tick).rounded(.down)
            let long = n % ruler.ticks == 0 ? 16.0 : 2 * n % ruler.ticks == 0 ? 7 : 4
            NSRect(x: x(place).rounded(), y: 16 - long, width: 1, height: long).fill()
            if n % ruler.ticks == 0, place < ruler.width - 12 {
                String(n / ruler.ticks).draw(at: NSPoint(x: x(place) + 4, y: top), withAttributes: attributes)
            }
        }
        for (thing, place) in things { Look.fill(path(thing, at: place), look.ink) }
        if let dragged, let at = dragged.at { Look.fill(path(dragged.thing, at: at), look.accent) }
    }

    override func mouseDown(with event: NSEvent) {
        let p = convert(event.locationInWindow, from: nil)
        // The one drawn last lies on top.
        let hit = things.last { path($0.0, at: $0.1).bounds.insetBy(dx: -2, dy: -1).contains(p) }
        if let hit { drag(hit.0, from: event) }
    }

    /// Follows the mouse until it is let go, and gives the core where that is.
    func drag(_ thing: Thing, from down: NSEvent) {
        guard let window, let ruler else { return }
        var moved = false
        var last = down
        while let event = window.nextEvent(matching: [.leftMouseDragged, .leftMouseUp]) {
            last = event
            let start = down.locationInWindow
            moved = moved || hypot(event.locationInWindow.x - start.x, event.locationInWindow.y - start.y) > 2
            if event.type == .leftMouseUp { break }
            dragged = moved ? (thing, place(of: event, on: ruler)) : nil
            needsDisplay = true
        }
        dragged = nil
        needsDisplay = true
        guard moved else { return }
        drop(thing, at: place(of: last, on: ruler), held: last.modifierFlags)
    }

    private func place(of event: NSEvent, on ruler: Format.Ruler) -> Double? {
        let p = convert(event.locationInWindow, from: nil)
        guard p.y > -12, p.y < bounds.height + 12 else { return nil }
        let place = p.x - x(0)
        let free = event.modifierFlags.contains(.option)
        // As the core does it, so that what is dragged shows where it will land.
        let stepped = ((place / ruler.step).rounded() * ruler.step).rounded(.down)
        return min(max(free ? place.rounded() : stepped, 0), ruler.width)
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
