import AppKit
import Core

/// File ▸ Print Preview (spec/screen.md): the printed pages reduced to fit the window, one, two or
/// many at a time, or as spreads, with WriteNow's three tools. The core says where they lie.
final class Preview: NSWindowController, NSWindowDelegate {
    private static var open: Preview?
    /// The view and Facing the preview was left with: it opens with them again.
    private static var kept = (view: Session.PreviewView.one, facing: false)

    private let controller: DocumentWindowController
    let sheets: PreviewSheets
    private var views = Preview.segments()
    private var facing = Look.checkBox("Facing")
    private var tools = Preview.segments()
    private var place = Look.label("")

    static func show(_ controller: DocumentWindowController) {
        open?.close()
        let made = Preview(controller)
        open = made
        made.showWindow(nil)
        made.window?.makeFirstResponder(made.sheets)
    }

    /// The document is closed: a page of it, or Print…, would bring its window back without it.
    static func leave(_ controller: DocumentWindowController) {
        if open?.controller === controller { open?.close() }
    }

    /// The document may have been changed. The pages are taken anew once nothing more comes for a moment: a longer one
    /// in a long document, where that takes a while and typing would have to wait.
    static func follow(_ controller: DocumentWindowController) {
        guard let open, open.controller === controller else { return }
        cancelPreviousPerformRequests(withTarget: open, selector: #selector(Preview.takeAnew), object: nil)
        open.perform(#selector(Preview.takeAnew), with: nil, afterDelay: max(0.5, 5 * open.took))
    }

    /// The seconds that it took the last time.
    private var took = 0.0

    @objc private func takeAnew() {
        let start = ProcessInfo.processInfo.systemUptime
        sheets.takeAnew()
        took = ProcessInfo.processInfo.systemUptime - start
    }

    /// The look has been changed: the same preview with other controls.
    static func renew() {
        guard let open, let window = open.window else { return }
        (open.views, open.facing, open.tools) = (segments(), Look.checkBox("Facing"), segments())
        open.place = Look.label("")
        NotificationCenter.default.removeObserver(open.sheets, name: NSView.boundsDidChangeNotification, object: nil)
        open.layOut(window)
        open.sheets.lay()
        window.makeFirstResponder(open.sheets)
    }

    private static func segments() -> Segments {
        let segments = Look.segments(Segments(
            images: [NSImage(), NSImage(), NSImage()], trackingMode: .selectOne, target: nil, action: nil))
        (segments.segmentCount, segments.trackingMode) = (3, .selectOne)
        return segments
    }

    init(_ controller: DocumentWindowController) {
        self.controller = controller
        controller.session.setClock(Date())
        sheets = PreviewSheets(controller.session) { [weak controller] in controller?.picture($0) }
        (sheets.view, sheets.facing) = (Self.kept.view, Self.kept.facing)
        let window = PreviewWindow(
            contentRect: NSRect(x: 0, y: 0, width: 760, height: 640), styleMask: [.titled, .closable, .resizable],
            backing: .buffered, defer: false)
        super.init(window: window)
        window.delegate = self
        window.minSize = NSSize(width: 620, height: 320)
        window.tabbingMode = .disallowed
        window.center()
        layOut(window)
        sheets.changed = { [weak self] in self?.tell() }
        sheets.go = { [weak self] in self?.goToPage($0) }
        sheets.lay()
    }

    private func layOut(_ window: NSWindow) {
        window.title = "Print Preview: \(controller.window?.title ?? "")".said
        (views.target, views.action) = (self, #selector(look))
        (facing.target, facing.action) = (self, #selector(look))
        (tools.target, tools.action) = (self, #selector(take))
        views.setAccessibilityLabel("Views".said)
        tools.setAccessibilityLabel("Tools".said)
        let print = Look.button("Print…", self, #selector(printIt))
        let done = Look.button("Done", self, #selector(finish))
        done.keyEquivalent = "\r"
        let bar = NSStackView(views: [views, facing, tools, place, NSView(), print, done])
        bar.edgeInsets = NSEdgeInsets(top: 8, left: 12, bottom: 8, right: 12)
        let scroll = NSScrollView()
        scroll.documentView = sheets
        scroll.hasVerticalScroller = true
        Look.scrollBars(of: scroll)
        // An arrow of Classic goes on by a row of pages.
        (scroll.verticalScroller as? ClassicScroller)?.step = PreviewSheets.step
        (scroll.verticalScrollElasticity, scroll.horizontalScrollElasticity) = (.none, .none)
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
        if Look.isClassic { Look.addLine(to: content, at: bar.bottomAnchor) }
        Look.put(content, in: window)
        window.layoutIfNeeded()
        sheets.watch(scroll.contentView)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// Shows in the bar what the pages show.
    private func tell() {
        if place.stringValue != sheets.places { Voice.say(sheets.places, in: window) }
        place.stringValue = sheets.places
        let (small, spreads) = (sheets.whole == nil, sheets.facing)
        let set = { (control: NSSegmentedControl, n: Int, symbol: String, title: String) in
            control.setImage(Look.icon(symbol, title), forSegment: n)
            control.setToolTip(title.said, forSegment: n)
        }
        set(views, 0, spreads ? "book" : "rectangle.portrait", spreads ? "One Spread" : "One Page")
        set(views, 1, spreads ? "rectangle.split.2x2" : "rectangle.split.2x1", spreads ? "Two Spreads" : "Two Pages")
        set(views, 2, "square.grid.3x3", spreads ? "Many Spreads" : "Many Pages")
        views.selectedSegment = Int(sheets.view.rawValue)
        facing.state = spreads ? .on : .off
        (views.isEnabled, facing.isEnabled) = (small, small)
        set(tools, 0, small ? "plus.magnifyingglass" : "minus.magnifyingglass",
            small ? "Magnify Where You Click" : "Back to the Whole Page")
        set(tools, 1, "hand.raised", "Move the Page")
        set(tools, 2, "arrowshape.turn.up.left", "Go to the Page You Click, in the Document")
        tools.setEnabled(!small, forSegment: 1)
        tools.selectedSegment = sheets.tool.rawValue
    }

    @objc private func look(_ sender: Any?) {
        Self.kept = (Session.PreviewView(rawValue: Int32(views.selectedSegment)) ?? .one, facing.state == .on)
        (sheets.view, sheets.facing) = (Self.kept.view, Self.kept.facing)
        sheets.lay()
        leaveBar()
    }

    @objc private func take(_ sender: Any?) {
        sheets.tool = PreviewSheets.Tool(rawValue: tools.selectedSegment) ?? .magnifier
        leaveBar()
    }

    /// The pages have the keyboard after a click in the bar, and not after a key there.
    private func leaveBar() { if NSApp.currentEvent?.type != .keyDown { window?.makeFirstResponder(sheets) } }

    @objc private func finish(_ sender: Any?) { close() }

    @objc private func printIt(_ sender: Any?) {
        close()
        controller.window?.makeKeyAndOrderFront(nil)
        (controller.document as? NSDocument)?.printDocument(nil)
    }

    /// File ▸ Print…, which is a document's, while its pages are in front.
    @objc func printDocument(_ sender: Any?) { printIt(sender) }

    /// The third tool: back to the document, that page at the top of its window. The insertion
    /// point stays where it is.
    private func goToPage(_ page: Int) {
        close()
        controller.window?.makeKeyAndOrderFront(nil)
        controller.act { $0.showPage(page) }
    }

    func windowDidResize(_ notification: Notification) { sheets.lay() }
    func windowWillClose(_ notification: Notification) {
        Self.cancelPreviousPerformRequests(withTarget: self)
        Self.open = nil
    }

    /// For the self-test.
    static var content: NSView? { open?.window?.contentView }
    static var sheets: PreviewSheets? { open?.sheets }
    static func end() { open?.close() }
}

/// Escape and ⌘. close it, as Return does, whatever in it has the keyboard: a window asks nobody else about them.
private final class PreviewWindow: NSWindow {
    override func sendEvent(_ event: NSEvent) {
        let held = event.modifierFlags.intersection([.shift, .option, .command, .control])
        let sign = event.type == .keyDown ? event.charactersIgnoringModifiers : nil
        if (sign == "\u{1b}" && held.isEmpty) || (sign == "." && held == .command) { return close() }
        super.sendEvent(event)
    }
}

/// The reduced pages, or one at full size. The view is taller than the window by a step for each
/// row of pages there is to scroll; the pages are drawn where the window is.
final class PreviewSheets: NSView {
    enum Tool: Int { case magnifier, hand, go }

    private let session: Session
    private var printed: Printed
    private let picture: (Int) -> DrawnPicture?
    var view = Session.PreviewView.one
    var facing = false
    var tool = Tool.magnifier {
        didSet { window?.invalidateCursorRects(for: self) }
    }
    /// The page shown at full size.
    private(set) var whole: Int?
    private(set) var shown: PreviewPages?
    private var first: Int
    private var laying = false
    var changed: (() -> Void)?
    var go: ((Int) -> Void)?

    /// How far to scroll for a row of pages, and the grey kept around the room and a whole page.
    static let step = 80.0
    private static let margin = 8.0

    init(_ session: Session, picture: @escaping (Int) -> DrawnPicture?) {
        (self.session, self.picture) = (session, picture)
        (printed, first) = (session.printed, session.selectionPage)
        super.init(frame: .zero)
        appearance = NSAppearance(named: .aqua)
        setAccessibilityElement(true)
        setAccessibilityRole(.group)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// The pages as the document has them now, which may be fewer.
    func takeAnew() {
        printed = session.printed
        let last = printed.pages.count - 1
        (first, whole) = (min(first, last), whole.map { min($0, last) })
        spots = []
        lay()
    }

    override func accessibilityLabel() -> String? { "Pages".said }
    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }

    private var paper: NSSize { NSSize(width: printed.paper[0], height: printed.paper[1]) }
    private var clip: NSClipView? { enclosingScrollView?.contentView }

    var places: String {
        let pages = whole.map { [$0] } ?? shown?.pages.map { $0.page } ?? []
        guard let from = pages.first, let to = pages.last else { return "" }
        let (a, b) = (printed.pages[from].number, printed.pages[to].number)
        // Page Setup can have them begin with another number than 1.
        let last = printed.pages.last?.number ?? b
        return (a == b ? "Page \(a) of \(last)" : "Pages \(a)–\(b) of \(last)").said
    }

    /// Follows the window as it is scrolled.
    func watch(_ clip: NSClipView) {
        clip.postsBoundsChangedNotifications = true
        NotificationCenter.default.addObserver(
            self, selector: #selector(scrolled), name: NSView.boundsDidChangeNotification, object: clip)
    }

    @objc private func scrolled(_ notification: Notification) {
        guard !laying, whole == nil, let clip, let shown else { return }
        let row = Int((clip.bounds.minY / Self.step).rounded())
        needsDisplay = true
        if row != shown.row { lay(turn: row - shown.row, following: true) }
    }

    /// Gives the pages their places, from the row the first page shown is on, `turn` rows on.
    func lay(turn: Int = 0, following: Bool = false) {
        guard let clip, clip.bounds.width > 60, clip.bounds.height > 60 else { return }
        laying = true
        defer { laying = false }
        let room = clip.bounds.size
        if whole != nil {
            setFrameSize(NSSize(
                width: max(room.width, paper.width + 2 * Self.margin),
                height: max(room.height, paper.height + 2 * Self.margin)))
        } else {
            if tool == .hand { tool = .magnifier }
            let now = session.preview(
                width: room.width - 2 * Self.margin, height: room.height - 2 * Self.margin,
                count: printed.pages.count, view: view, facing: facing, page: first, turn: turn)
            (shown, first) = (now, now.first)
            setFrameSize(NSSize(width: room.width, height: room.height + Double(now.rows - now.visible) * Self.step))
            if !following { scrollTo(NSPoint(x: 0, y: Double(now.row) * Self.step)) }
        }
        needsDisplay = true
        window?.invalidateCursorRects(for: self)
        if spots.map(\.page) != frames.map(\.page) {
            spots = frames.map { page, _ in
                let spot = Spot(
                    .button, "Page \(printed.pages[page].number)", in: self,
                    at: { [weak self] in self?.frames.first { $0.page == page }?.frame ?? .zero },
                    press: { [weak self] in self?.click(page, at: 0.5, across: 0.5) })
                return (page, spot)
            }
            NSAccessibility.post(element: self, notification: .layoutChanged)
        }
        changed?()
    }

    /// The pages that show, for a screen reader.
    private var spots: [(page: Int, spot: Spot)] = []
    override func accessibilityChildren() -> [Any]? { spots.map(\.spot) }

    private func scrollTo(_ point: NSPoint) {
        guard let clip else { return }
        let end = NSPoint(x: max(0, frame.width - clip.bounds.width), y: max(0, frame.height - clip.bounds.height))
        clip.scroll(to: NSPoint(x: min(max(point.x, 0), end.x), y: min(max(point.y, 0), end.y)))
        enclosingScrollView?.reflectScrolledClipView(clip)
    }

    /// The whole page's place, or that of a rectangle of the core's layout, where the window is.
    private var wholeFrame: NSRect {
        NSRect(origin: NSPoint(x: ((frame.width - paper.width) / 2).rounded(.down), y: Self.margin), size: paper)
    }

    private func place(_ r: Rect) -> NSRect {
        let at = clip?.bounds.origin ?? .zero
        return NSRect(x: r.x + Self.margin + at.x, y: r.y + Self.margin + at.y, width: r.width, height: r.height)
    }

    private var frames: [(page: Int, frame: NSRect)] {
        whole.map { [($0, wholeFrame)] } ?? shown?.pages.map { ($0.page, place($0.rect)) } ?? []
    }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        let look = Look.now
        look.table.fill(dirty, in: context)
        if whole == nil, let shown {
            context.setStrokeColor(CGColor(gray: 0, alpha: 0.6))
            context.setLineDash(phase: 0, lengths: [3, 2])
            for blank in shown.blanks { context.stroke(place(blank).insetBy(dx: -0.5, dy: -0.5), width: 1) }
            context.setLineDash(phase: 0, lengths: [])
        }
        for (page, frame) in frames where frame.insetBy(dx: -4, dy: -4).intersects(dirty) {
            context.setFillColor(look.shadow)
            context.fill(frame.insetBy(dx: -1, dy: -1).offsetBy(dx: 2, dy: 2))
            context.setFillColor(look.sheet)
            context.fill(frame.insetBy(dx: -1, dy: -1))
            context.saveGState()
            context.setFillColor(CGColor(gray: 1, alpha: 1))
            context.fill(frame)
            context.clip(to: frame)
            context.translateBy(x: frame.minX, y: frame.minY)
            context.scaleBy(x: frame.width / paper.width, y: frame.width / paper.width)
            Drawing(context: context, picture: picture).draw(printed.pages[page])
            context.restoreGState()
        }
        guard whole == nil else { return }
        Look.begin()
        for page in shown?.pages ?? [] {
            guard let label = page.label.map(place) else { continue }
            let number = NSAttributedString(
                string: String(printed.pages[page.page].number),
                attributes: [.font: look.numberFont, .foregroundColor: NSColor.black])
            let size = number.size()
            let box = label.insetBy(dx: min(0, (label.width - size.width - 4) / 2), dy: 0)
            context.setFillColor(CGColor(gray: 1, alpha: 1))
            context.fill(box)
            number.draw(at: NSPoint(x: box.midX - size.width / 2, y: box.midY - size.height / 2))
        }
    }

    // MARK: The tools

    override func mouseDown(with event: NSEvent) {
        let p = convert(event.locationInWindow, from: nil)
        if tool == .hand, whole != nil { return drag(from: event) }
        guard let hit = frames.first(where: { $0.frame.contains(p) }) else { return }
        click(hit.page, at: (p.y - hit.frame.minY) / hit.frame.height, across: (p.x - hit.frame.minX) / hit.frame.width)
    }

    /// A click on a page with the magnifier or the third tool, at these parts of its height and
    /// width. The magnifier brings that place to the middle; another click goes back.
    func click(_ page: Int, at down: Double, across: Double) {
        switch tool {
        case .hand: return
        case .go: go?(page)
        case .magnifier where whole != nil:
            whole = nil
            lay()
        case .magnifier:
            whole = page
            lay()
            let room = clip?.bounds.size ?? .zero
            scrollTo(NSPoint(
                x: wholeFrame.minX + across * paper.width - room.width / 2,
                y: session.previewZoomed(height: room.height, at: down * paper.height)))
        }
    }

    private func drag(from down: NSEvent) {
        guard let window, let clip else { return }
        NSCursor.closedHand.push()
        defer { NSCursor.pop() }
        let (start, origin) = (down.locationInWindow, clip.bounds.origin)
        while let event = window.nextEvent(matching: [.leftMouseDragged, .leftMouseUp]), event.type == .leftMouseDragged {
            let now = event.locationInWindow
            scrollTo(NSPoint(x: origin.x - (now.x - start.x), y: origin.y + (now.y - start.y)))
        }
    }

    override func resetCursorRects() {
        let cursor = { (symbol: String) -> NSCursor in
            guard let image = NSImage(systemSymbolName: symbol, accessibilityDescription: nil) else { return .arrow }
            return NSCursor(image: image, hotSpot: NSPoint(x: image.size.width * 0.4, y: image.size.height * 0.4))
        }
        switch tool {
        case .hand: addCursor(.openHand, over: visibleRect)
        case .go: frames.forEach { addCursor(.pointingHand, over: $0.frame) }
        case .magnifier:
            let look = cursor(whole == nil ? "plus.magnifyingglass" : "minus.magnifyingglass")
            frames.forEach { addCursor(look, over: $0.frame) }
        }
    }

    // MARK: Keys

    override func keyDown(with event: NSEvent) {
        guard let clip, let shown else { return super.keyDown(with: event) }
        let page = clip.bounds.height - 2 * Self.margin
        let (rows, points): (Int, Double)
        switch event.specialKey {
        case .pageUp?: (rows, points) = (-shown.visible, -page)
        case .pageDown?: (rows, points) = (shown.visible, page)
        case .home?: (rows, points) = (-shown.rows, -paper.height)
        case .end?: (rows, points) = (shown.rows, paper.height)
        case .upArrow?: (rows, points) = (-1, -8)
        case .downArrow?: (rows, points) = (1, 8)
        case .leftArrow?: (rows, points) = (-1, 0)
        case .rightArrow?: (rows, points) = (1, 0)
        default: return super.keyDown(with: event)
        }
        if whole == nil {
            lay(turn: rows)
        } else {
            scrollTo(NSPoint(x: clip.bounds.minX, y: clip.bounds.minY + points))
        }
    }
}
