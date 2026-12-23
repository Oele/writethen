import AppKit
import Core

/// File ▸ Print Preview: the printed pages reduced to fit the window, one, two or all of them. A
/// click on a page shows it at full size, another puts it back.
final class Preview: NSWindowController, NSWindowDelegate {
    private static var open: Preview?

    private let controller: DocumentWindowController
    private let sheets: PreviewSheets
    private let views = NSSegmentedControl(
        labels: ["One Page", "Two Pages", "Many Pages"], trackingMode: .selectOne, target: nil, action: nil)
    private let turns = NSSegmentedControl(labels: ["◀", "▶"], trackingMode: .momentary, target: nil, action: nil)
    private let place = NSTextField(labelWithString: "")

    static func show(_ controller: DocumentWindowController) {
        open?.close()
        let made = Preview(controller)
        open = made
        made.showWindow(nil)
    }

    init(_ controller: DocumentWindowController) {
        self.controller = controller
        controller.session.setClock(Date())
        sheets = PreviewSheets(controller.session.printed) { [weak controller] in controller?.picture($0) }
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 760, height: 640), styleMask: [.titled, .closable, .resizable],
            backing: .buffered, defer: false)
        super.init(window: window)
        window.title = "Print Preview: \(controller.window?.title ?? "")"
        window.delegate = self
        (views.target, views.action, views.selectedSegment) = (self, #selector(look), 1)
        (turns.target, turns.action) = (self, #selector(turn))
        turns.setAccessibilityLabel("Page back and on")
        let print = NSButton(title: "Print…", target: self, action: #selector(printIt))
        let done = NSButton(title: "Done", target: self, action: #selector(finish))
        done.keyEquivalent = "\u{1b}"
        let bar = NSStackView(views: [views, turns, place, NSView(), print, done])
        bar.edgeInsets = NSEdgeInsets(top: 8, left: 12, bottom: 8, right: 12)
        let scroll = NSScrollView()
        scroll.documentView = sheets
        (scroll.hasVerticalScroller, scroll.hasHorizontalScroller) = (true, true)
        scroll.autohidesScrollers = true
        let content = NSView()
        for view in [bar, scroll] {
            view.translatesAutoresizingMaskIntoConstraints = false
            content.addSubview(view)
            view.leadingAnchor.constraint(equalTo: content.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: content.trailingAnchor).isActive = true
        }
        NSLayoutConstraint.activate([
            bar.topAnchor.constraint(equalTo: content.topAnchor), scroll.topAnchor.constraint(equalTo: bar.bottomAnchor),
            scroll.bottomAnchor.constraint(equalTo: content.bottomAnchor),
        ])
        window.contentView = content
        window.center()
        window.layoutIfNeeded()
        sheets.changed = { [weak self] in self?.tell() }
        sheets.lay()
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// Says which pages show, and dims the arrows that lead nowhere.
    private func tell() {
        place.stringValue = sheets.places
        turns.setEnabled(sheets.canTurn(-1), forSegment: 0)
        turns.setEnabled(sheets.canTurn(1), forSegment: 1)
        views.selectedSegment = [1: 0, 2: 1][sheets.across] ?? 2
    }

    @objc private func look(_ sender: Any?) { sheets.look(at: [1, 2, 0][max(0, views.selectedSegment)]) }
    @objc private func turn(_ sender: Any?) { sheets.turn(turns.selectedSegment == 0 ? -1 : 1) }
    @objc private func finish(_ sender: Any?) { close() }

    @objc private func printIt(_ sender: Any?) {
        close()
        controller.window?.makeKeyAndOrderFront(nil)
        (controller.document as? NSDocument)?.printDocument(nil)
    }

    func windowDidResize(_ notification: Notification) { sheets.lay() }
    func windowWillClose(_ notification: Notification) { Self.open = nil }

    /// For the self-test.
    static var content: NSView? { open?.window?.contentView }
    static func end() { open?.close() }
}

/// The reduced pages.
final class PreviewSheets: NSView {
    private let printed: Printed
    private let picture: (Int) -> CGImage?
    /// 1 or 2 pages beside each other, or 0 for all of them.
    private(set) var across = 2
    private var first = 0
    /// The page shown at full size.
    private var whole: Int?
    private var frames: [(page: Int, frame: NSRect)] = []
    private var scale = 1.0
    var changed: (() -> Void)?

    init(_ printed: Printed, picture: @escaping (Int) -> CGImage?) {
        (self.printed, self.picture) = (printed, picture)
        super.init(frame: .zero)
        appearance = NSAppearance(named: .aqua)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }

    var places: String {
        let numbers = frames.map { printed.pages[$0.page].number }
        guard let from = numbers.first, let to = numbers.last else { return "" }
        return (from == to ? "Page \(from)" : "Pages \(from)–\(to)") + " of \(printed.pages.count)"
    }

    func canTurn(_ by: Int) -> Bool {
        guard across > 0 || whole != nil else { return false }
        return by < 0 ? first > 0 : first + (whole == nil ? across : 1) < printed.pages.count
    }

    func look(at pages: Int) {
        (across, whole) = (pages, nil)
        lay()
    }

    func turn(_ by: Int) {
        guard canTurn(by) else { return }
        first = max(0, min(printed.pages.count - 1, first + by * (whole == nil ? across : 1)))
        if whole != nil { whole = first }
        lay()
    }

    /// Gives the pages their places, as large as fit.
    func lay() {
        guard let room = enclosingScrollView?.contentView.bounds.size, room.width > 40, room.height > 40 else { return }
        let paper = NSSize(width: printed.paper[0], height: printed.paper[1])
        let (edge, gap) = (16.0, 12.0)
        let all = Array(printed.pages.indices)
        let pages = whole.map { [$0] } ?? (across == 0 ? all : Array(all.dropFirst(first).prefix(across)))
        let fitting = { (columns: Int) -> Double in
            let rows = (pages.count + columns - 1) / columns
            return min(
                (room.width - 2 * edge - gap * Double(columns - 1)) / Double(columns) / paper.width,
                (room.height - 2 * edge - gap * Double(rows - 1)) / Double(rows) / paper.height)
        }
        // Many pages lie in as many rows as let them be largest.
        let columns = across > 0 ? across : (1...max(1, pages.count)).max { fitting($0) < fitting($1) } ?? 1
        scale = whole != nil ? 1 : max(0.08, fitting(columns))
        let size = NSSize(width: paper.width * scale, height: paper.height * scale)
        frames = pages.enumerated().map { n, page in
            let (column, row) = (Double(n % columns), Double(n / columns))
            return (page, NSRect(
                x: edge + column * (size.width + gap), y: edge + row * (size.height + gap), width: size.width,
                height: size.height))
        }
        let used = frames.reduce(NSRect.zero) { $0.union($1.frame) }
        let left = max(0, (room.width - edge - used.maxX) / 2)
        frames = frames.map { ($0.page, $0.frame.offsetBy(dx: left, dy: 0)) }
        setFrameSize(NSSize(width: max(room.width, used.maxX + edge), height: max(room.height, used.maxY + edge)))
        needsDisplay = true
        changed?()
    }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        context.setFillColor(CGColor(gray: 0.55, alpha: 1))
        context.fill(dirty)
        for (page, frame) in frames where frame.intersects(dirty) {
            context.saveGState()
            context.setFillColor(CGColor(gray: 1, alpha: 1))
            context.fill(frame)
            context.clip(to: frame)
            context.translateBy(x: frame.minX, y: frame.minY)
            context.scaleBy(x: scale, y: scale)
            Drawing(context: context, picture: picture).draw(printed.pages[page])
            context.restoreGState()
        }
    }

    override func mouseDown(with event: NSEvent) {
        let p = convert(event.locationInWindow, from: nil)
        guard let hit = frames.first(where: { $0.frame.contains(p) }) else { return }
        whole = whole == nil ? hit.page : nil
        first = hit.page
        lay()
        if whole != nil { scroll(.zero) }
    }

    override func keyDown(with event: NSEvent) {
        switch event.specialKey {
        case .pageUp?, .leftArrow?: turn(-1)
        case .pageDown?, .rightArrow?: turn(1)
        default: super.keyDown(with: event)
        }
    }
}
