import AppKit
import Core
import UniformTypeIdentifiers

extension NSPasteboard.PasteboardType {
    /// Everything the core copied, for other documents of WriteThen.
    static let writeThen = NSPasteboard.PasteboardType("org.writethen.clipping")
}

extension NSPasteboard {
    /// A picture copied in Safari, which puts where it comes from beside it, as an address and as text.
    fileprivate var isPictureWithAddress: Bool {
        guard availableType(from: [.tiff, .png]) != nil, let address = string(forType: .URL), let text = string(forType: .string),
            let scheme = address.firstIndex(of: ":").map({ address[...$0] })
        else { return false }
        // The text has some of its signs in another way.
        return text.hasPrefix(scheme) && !text.contains(where: \.isNewline)
    }
}

extension Session {
    /// Gives Paste the text on the pasteboard, of another document or another program; false if it has none.
    func take(_ board: NSPasteboard) -> Bool {
        if let clipping = board.data(forType: .writeThen), setClipboard(clipping) { return true }
        if board.isPictureWithAddress { return false }
        let text = board.string(forType: .string)
        if let richText = board.data(forType: .rtf).flatMap({ RichText($0) }) {
            setClipboard(richText, text: text)
        } else if let text {
            setClipboard(text: text)
        } else {
            return false
        }
        return true
    }
}

extension RichText {
    convenience init?(_ data: Data) {
        self.init(data) { NSBitmapImageRep(data: $0)?.cgImage?.pixels }
    }
}

/// A document's window: the ruler over the text, and its styles under it. Everything done to the
/// document goes through `act`, which then shows what the core says.
final class DocumentWindowController: NSWindowController, NSWindowDelegate, NSMenuItemValidation {
    private(set) var session: Session { didSet { prepare() } }
    private(set) var shown: View
    private(set) var format: Format
    private var dimmedNow: Set<String>?
    let page = PageView(frame: .zero)
    private(set) var ruler = RulerBar(frame: .zero)
    private(set) var wayBack = WayBack(frame: .zero)
    private let scrollView = NSScrollView()
    private(set) lazy var styleBar = StyleBar(self)
    /// In the title bar.
    private(set) var popUps = TitlePopUps()
    /// How far down the core knows the window to be, in points on the paper.
    private var told = 0.0
    /// What was chosen for the pages' size (Zoom.swift).
    private(set) var zoom = Kept.zoom
    private var hand = HandZoom()
    /// Until a document that has come is shown from the top of its page, or was scrolled away from there.
    private var isOpening = false
    private var pictures: [Int: DrawnPicture] = [:]
    /// The general pasteboard's count when a document put there what it copied last, and whose that is. Weak: another
    /// document may get the place in memory of one that is closed, and has nothing copied.
    private static var pasteboardCount = -1
    private static weak var pasteboardOwner: Session?

    init(session: Session) {
        self.session = session
        session.setClock(Date())
        (shown, format) = (session.view, session.format)
        let window = DocumentWindow(
            contentRect: NSRect(x: 0, y: 0, width: 660, height: 720),
            styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        super.init(window: window)
        prepare()
        window.delegate = self
        window.minSize = NSSize(width: 420, height: 240)
        window.setFrameAutosaveName("Document")
        window.center()
        // AppKit does that for windows from a nib file alone: see `offTheOthers`.
        shouldCascadeWindows = false
        layOut(window)
        page.controller = self
        refresh()
        window.makeFirstResponder(page)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// What the program knows and a document does not: the preferences, and whose habits the look has.
    private func prepare() {
        session.set(Kept.preferences)
        session.setHabits(ofToday: !Look.isClassic)
    }

    /// The look has been changed: the same window with other controls, and of the steps to undo the last one.
    func changeLook() {
        guard let window else { return }
        prepare()
        let typing = window.firstResponder === page
        let place = page.onPaper(scrollView.contentView.bounds.origin).y
        // These two alone: AppKit tells a window's delegate of other things in the same way.
        for name in [NSView.boundsDidChangeNotification, NSView.frameDidChangeNotification] {
            NotificationCenter.default.removeObserver(self, name: name, object: scrollView.contentView)
        }
        (ruler, wayBack, styleBar, popUps) = (RulerBar(frame: .zero), WayBack(frame: .zero), StyleBar(self), TitlePopUps())
        layOut(window)
        page.fit()
        scroll(to: down(to: place))
        tellWindow()
        refresh()
        if typing { window.makeFirstResponder(page) }
    }

    private func layOut(_ window: NSWindow) {
        ruler.act = { [weak self] change in self?.act(change) }
        ruler.leave = { [weak self] in self?.window?.makeFirstResponder(self?.page) }
        (wayBack.button.target, wayBack.button.action) = (self, #selector(goBack))
        scrollView.documentView = page
        scrollView.hasVerticalScroller = true
        scrollView.hasHorizontalScroller = true
        scrollView.autohidesScrollers = false
        Look.scrollBars(of: scrollView)
        scrollView.contentView.postsBoundsChangedNotifications = true
        scrollView.contentView.postsFrameChangedNotifications = true
        // A stack gives the text the room of the pop-ups while they are hidden.
        let below = NSStackView(views: [scrollView, styleBar])
        below.orientation = .vertical
        (below.spacing, below.alignment) = (0, .leading)
        // Not the pop-ups: hidden, they are not in the stack, and a constraint with it would fail.
        scrollView.widthAnchor.constraint(equalTo: below.widthAnchor).isActive = true
        scrollView.setContentHuggingPriority(.defaultLow, for: .vertical)
        styleBar.setContentHuggingPriority(.required, for: .vertical)
        let content = NSView()
        for view in [ruler, wayBack, below] {
            view.translatesAutoresizingMaskIntoConstraints = false
            content.addSubview(view)
            view.leadingAnchor.constraint(equalTo: content.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: content.trailingAnchor).isActive = true
        }
        NSLayoutConstraint.activate([
            ruler.topAnchor.constraint(equalTo: content.topAnchor),
            ruler.heightAnchor.constraint(equalToConstant: RulerBar.height),
            wayBack.topAnchor.constraint(equalTo: ruler.bottomAnchor), below.topAnchor.constraint(equalTo: wayBack.bottomAnchor),
            below.bottomAnchor.constraint(equalTo: content.bottomAnchor),
        ])
        Look.addCorner(to: content, of: scrollView)
        for n in window.titlebarAccessoryViewControllers.indices.reversed() { window.removeTitlebarAccessoryViewController(at: n) }
        window.addTitlebarAccessoryViewController(popUps)
        Look.put(content, in: window)
        window.layoutIfNeeded()
        let center = NotificationCenter.default
        center.addObserver(
            self, selector: #selector(scrolled), name: NSView.boundsDidChangeNotification, object: scrollView.contentView)
        center.addObserver(
            self, selector: #selector(resized), name: NSView.frameDidChangeNotification, object: scrollView.contentView)
        center.addObserver(
            self, selector: #selector(windowInFront), name: NSWindow.didBecomeKeyNotification, object: nil)
    }

    /// A dialog, a panel or another document has the keyboard: what is typed here next is another
    /// step for Undo. It is not after a visit to another program (spec/editing.md).
    @objc private func windowInFront(_ notification: Notification) {
        if notification.object as? NSWindow !== window { session.endTyping() }
    }

    /// Another document in the same window, after Revert to Saved.
    func show(_ session: Session) {
        self.session = session
        (pictures, told, isOpening) = ([:], 0, true)
        refresh()
    }

    // MARK: Doing and showing

    /// Does something to the document and shows what came of it.
    func act(_ change: (Session) -> Void) {
        tellWindow()
        session.setClock(Date())
        change(session)
        refresh()
    }

    /// The same for a command that may change how letters look, which nobody hears without being told.
    func command(_ change: (Session) -> Void) { saying { act(change) } }

    private func saying(_ work: () -> Void) {
        let before = (format, page.place)
        work()
        // Where the insertion point has come to is said already.
        guard Voice.isOn(), page.place == before.1, let looks = format.looks(since: before.0) else { return }
        Voice.say(looks, in: window)
    }

    private func refresh() {
        (shown, format, dimmedNow) = (read(), session.format, nil)
        // The core scrolls to follow the insertion point.
        var place = abs(shown.scroll - told) > 0.5 ? shown.scroll : nil
        // Other pages may be as wide as the window otherwise, and then it shows more or less of them.
        if page.fit() { shown = read() }
        if opensAtTop() {
            session.setWindow(top: 0, height: height, above: above)
            (shown, place) = (read(), 0)
        }
        page.tellReader()
        if let place {
            told = place
            scroll(to: down(to: place))
        }
        // It takes its room from the pages, which are where they belong by now: `resized` follows.
        if wayBack.show(shown.view != .document && !Look.isClassic) { window?.layoutIfNeeded() }
        showCaret()
        showRuler()
        (document as? NSDocument)?.updateChangeCount(session.changed ? .changeDone : .changeCleared)
        let styles = session.styles
        styling = styles.dialog != nil || styles.list != nil
        styleBar.show(styles, defining: styling)
        wayBack.button.isEnabled = !styling
        Panels.update(self)
        Preview.follow(self)
        if let alert = shown.alert { answer(alert) }
    }

    /// A style's dialog or the list of styles is open: only the menus that define a style work.
    private(set) var styling = false

    private func showRuler() {
        popUps.show(zoom: page.zoom)
        let left = page.paperLeft - scrollView.contentView.bounds.minX
        ruler.show(format.ruler, paperLeft: left, zoom: page.zoom)
        wayBack.lead(left)
    }

    /// Where the first page's top right corner is on the screen when the document is at its start; at the most a
    /// little left of the window's edge.
    var besidePaper: NSPoint? {
        guard let window, let paper = shown.pages.first else { return nil }
        let desk = window.convertToScreen(scrollView.convert(scrollView.contentView.frame, to: nil))
        let right: Double = page.inView(NSPoint(x: paper.x + paper.width, y: 0)).x - scrollView.contentView.bounds.minX
        return NSPoint(x: min(desk.minX + right, window.frame.maxX - 50), y: desk.maxY - page.margin)
    }

    /// How much of the paper is as high as the window.
    private var height: Double { scrollView.contentView.bounds.height / page.zoom }

    /// How much of that the grey above the first page takes while it shows.
    private var above: Double { page.margin / page.zoom }

    /// What the core shows from where it is scrolled.
    private func read() -> View {
        session.setWindow(height: height, above: above)
        return session.view
    }

    /// WriteNow's window opens 85 points down the first page at most, just above the text (spec/screen.md). In Modern
    /// it shows that page from its top, with the grey, unless the insertion point would be out of the window then.
    private func opensAtTop() -> Bool {
        if shown.scroll > 85 { isOpening = false }
        guard isOpening, page.margin > 0 else { return false }
        let end = (shown.caret ?? shown.highlight.last)?.bottom ?? 0
        if end > height - above, end <= shown.scroll + height { return false }
        isOpening = false
        return shown.scroll > 0
    }

    /// Where the window is when the core has it at `place` on the paper. At the start the grey shows too.
    private func down(to place: Double) -> Double { place > 0 ? page.inView(NSPoint(x: 0, y: place)).y : 0 }

    /// Tells the core what part of the document the window shows: also before it is saved, as the file
    /// says where the window was.
    func tellWindow() {
        // The window goes by whole points of the screen, which is no news.
        var place = told
        if abs(top - down(to: told)) >= 1 {
            // Less than 0 where only some of the grey above shows.
            place = page.onPaper(NSPoint(x: 0, y: top)).y
            told = max(0, place)
        }
        session.setWindow(top: place, height: height, above: above)
    }

    /// How far the window is scrolled.
    var top: Double { scrollView.contentView.bounds.minY }

    func scroll(to y: Double) { scroll(to: NSPoint(x: scrollView.contentView.bounds.minX, y: y)) }
    func scroll(aside x: Double) { scroll(to: NSPoint(x: scrollView.contentView.bounds.minX + x, y: top)) }

    /// As near to `place` as there is anything, on whole points: the lines are sharp there.
    private func scroll(to place: NSPoint) {
        let clip = scrollView.contentView
        let most = NSSize(width: page.frame.width - clip.bounds.width, height: page.frame.height - clip.bounds.height)
        clip.scroll(to: NSPoint(x: max(0, min(place.x, most.width)).rounded(), y: max(0, min(place.y, most.height)).rounded()))
        scrollView.reflectScrolledClipView(clip)
    }

    /// Where the insertion point is, or the end of the selection that moves.
    private var active: Rect? {
        guard shown.caret == nil, let first = shown.highlight.first, let last = shown.highlight.last else { return shown.caret }
        if went.last == last, went.first != first { return first }
        return Rect(x: last.right, y: last.y, width: 0, height: last.height)
    }

    /// Where it was, and the selection's ends.
    private var went: (at: Rect?, first: Rect?, last: Rect?) = (nil, nil, nil)

    /// The core scrolls up and down to follow the insertion point. Where the page is wider than the window, this goes
    /// along to its sides, once it has moved: when it is out of sight, and in another line also when that line's start
    /// is and there is room for both. Within a line that is in sight nothing moves.
    private func showCaret() {
        let at = active
        let before = went.at
        defer { went = (at, shown.highlight.first, shown.highlight.last) }
        // A drag scrolls by itself.
        guard let at, at != before, NSEvent.pressedMouseButtons == 0 else { return }
        let (x, seen) = (page.inView(at).minX, scrollView.contentView.bounds)
        let isInSight = x >= seen.minX && x + 2 <= seen.maxX
        let isSameLine = before.map { at.y < $0.bottom && $0.y < at.bottom } ?? false
        let start = page.inView(NSPoint(x: format.ruler.origin + min(format.ruler.left, format.ruler.first), y: 0)).x
        if isInSight, isSameLine || start >= seen.minX || start < leastAside(for: x) { return }
        scroll(aside: leastAside(for: x) - seen.minX)
    }

    /// How far to the side the window has to be scrolled to show a place at `x`, with a little room behind it.
    private func leastAside(for x: Double) -> Double { max(0, x + 20 - scrollView.contentView.bounds.width) }

    /// The core gives what the pages in the window show, and no others.
    @objc private func scrolled() {
        let now = page.onPaper(NSPoint(x: 0, y: top)).y
        if shown.pages(from: now, to: now + height) != shown.pages(from: told, to: told + height) { look() }
        showRuler()
    }

    @objc private func resized() {
        let place = page.onPaper(NSPoint(x: 0, y: top)).y
        if page.fit() { scroll(to: down(to: place)) }
        if opensAtTop() { scroll(to: 0) }
        look()
        showRuler()
        if DocumentWindowController.front === self { Panels.table.follow() }
    }

    /// Shows what is in the window now.
    private func look() {
        tellWindow()
        shown = read()
        page.needsDisplay = true
    }

    /// From the headers and footers, or the notes, to behind the number or the marker in the text: by the button above
    /// them, or by Escape in them. In Classic only the menu does that.
    @objc func goBack() {
        guard shown.view != .document, !Look.isClassic, !styling else { return }
        act { $0.show(.document) }
        window?.makeFirstResponder(page)
    }

    /// The insertion point, or the end of the selection that moves, comes to the middle of the window.
    func centre() {
        act { $0.goToSelection() }
        guard let at = active.map(page.inView) else { return }
        scroll(to: at.midY - scrollView.contentView.bounds.height / 2)
        look()
    }

    // MARK: Zoom

    /// The menu's next size, up or down.
    func nextZoom(larger: Bool) -> Zoom? {
        let now = Int((page.zoom * 100).rounded())
        return (larger ? Zoom.sizes.first { $0 > now } : Zoom.sizes.last { $0 < now }).map { .percent($0) }
    }

    /// By the menu or a key.
    func zoom(larger: Bool) {
        if let next = nextZoom(larger: larger) { choose(next) } else { NSSound.beep() }
    }

    /// From the menu: the insertion point stays as high as it is in the window, with the start of its line in sight if
    /// there is room for both. If it does not show, the middle stays where it is.
    func choose(_ next: Zoom) {
        widen(for: next)
        let seen = scrollView.contentView.bounds
        var spot = NSPoint(x: seen.midX, y: seen.midY)
        let at = active.map(page.inView).flatMap { seen.contains($0.origin) ? $0.origin : nil }
        if let at { spot = at }
        show(next, page.onPaper(spot), at: spot)
        if at != nil, let now = active.map(page.inView) {
            scroll(aside: leastAside(for: now.minX) - scrollView.contentView.bounds.minX)
        }
        // From the document's start it still shows that, if the insertion point does too.
        if seen.minY <= 0, active.map({ page.inView($0).maxY < seen.height }) ?? true { scroll(to: 0) }
        Voice.say(next.name.said, in: window)
    }

    /// In Modern the window gets as wide as the pages will be, with the grey beside them, if the screen has the room.
    /// It never gets narrower by itself.
    private func widen(for next: Zoom) {
        guard case .percent = next, !Look.isClassic, let window, !window.styleMask.contains(.fullScreen),
            let room = (window.screen ?? .main)?.visibleFrame
        else { return }
        let wide: Double = shown.size.width * next.scale(of: shown.size.width, in: 0) + 2 * page.margin
        let frame = Zoom.widened(window.frame, by: wide.rounded(.up) - scrollView.contentView.bounds.width, in: room)
        guard frame != window.frame else { return }
        window.setFrame(frame, display: true)
        window.layoutIfNeeded()
    }

    /// By a hand: `times` as large, and what is under the pointer stays there.
    func zoom(by times: Double, at pointer: NSPoint) {
        guard NSEvent.pressedMouseButtons == 0, let next = hand.step(times, from: page.zoom * 100) else { return }
        let clip = scrollView.contentView
        let spot = clip.convert(pointer, from: nil)
        let place = hand.hold(page.onPaper(spot), [pointer, clip.bounds.origin])
        show(.percent(next), place, at: spot)
        hand.stepped([pointer, clip.bounds.origin])
    }

    /// Shows the pages so large from now on, with the paper's `place` where `spot` is in the window now.
    private func show(_ next: Zoom, _ place: NSPoint, at spot: NSPoint) {
        let seen = scrollView.contentView.bounds
        (zoom, Kept.zoom) = (next, next)
        page.fit()
        let there = page.inView(place)
        scroll(to: NSPoint(x: seen.minX + there.x - spot.x, y: seen.minY + there.y - spot.y))
        look()
        showRuler()
        if DocumentWindowController.front === self { Panels.table.follow() }
    }

    func picture(_ id: Int) -> DrawnPicture? {
        if let made = pictures[id] { return made }
        let picture = DrawnPicture(id, of: session)
        pictures[id] = picture
        return picture
    }

    /// The core has something to say, and waits for OK or Cancel. In Modern Return does not delete what somebody may not
    /// know of.
    private func answer(_ message: String) {
        guard let window, window.attachedSheet == nil else { return }
        let buttons = !shown.alertCancels ? ["OK"] : Look.isClassic ? ["OK", "Cancel"] : ["Cancel", "Delete"]
        Question.ask(message, buttons, on: window) { [weak self] in
            let key = buttons.indices.contains($0) && buttons[$0] != "Cancel" ? "Return" : "alt+period"
            self?.act { $0.key(key) }
        }
    }

    func windowDidBecomeKey(_ notification: Notification) { page.keyboardChanged() }
    func windowDidResignKey(_ notification: Notification) { page.keyboardChanged() }
    func windowDidResignMain(_ notification: Notification) { page.needsDisplay = true }

    /// The document the panels work on: the last one that was in front.
    private(set) static weak var front: DocumentWindowController?

    func windowDidBecomeMain(_ notification: Notification) {
        comeToFront()
        page.needsDisplay = true
    }

    func comeToFront() {
        Self.front = self
        Panels.update(self)
    }

    func windowWillClose(_ notification: Notification) {
        keepPlace()
        Preview.leave(self)
        guard Self.front === self else { return }
        // Its panels go with it; the next document's come when it is in front.
        Self.front = nil
        for panel in [Panels.style, Panels.table, Panels.spelling] as [ToolPanel] { panel.update() }
    }

    // MARK: Its place on the screen

    /// The window of a file opens where it was the last time, and as large (WriteNow's Save Window Locations).
    /// Any other opens in the middle, or where the last one was left. Either is a little below one that is there already.
    func putWhereItWas() {
        // How much there is room for is known when the window is as large as it was.
        defer {
            isOpening = true
            resized()
        }
        guard let window else { return }
        defer { offTheOthers(window) }
        guard let place = file.flatMap(Kept.place) else { return }
        window.setFrame(from: place)
        // AppKit is content with a corner in sight when the screen it was on is not there. The hand needs the title.
        let title = NSRect(x: window.frame.minX, y: window.frame.maxY - 28, width: window.frame.width, height: 28)
        let isInReach = NSScreen.screens.contains {
            let seen = $0.visibleFrame.intersection(title)
            return seen.width >= 100 && seen.height >= 20
        }
        guard !isInReach, let room = (window.screen ?? .main)?.visibleFrame else { return }
        let size = NSSize(width: min(window.frame.width, room.width), height: min(window.frame.height, room.height))
        let corner = NSPoint(
            x: min(max(window.frame.minX, room.minX), room.maxX - size.width),
            y: min(max(window.frame.minY, room.minY), room.maxY - size.height))
        window.setFrame(NSRect(origin: corner, size: size), display: false)
    }

    /// On one place a window would hide the other wholly, and its document would seem to be gone.
    private func offTheOthers(_ window: NSWindow) {
        let corner = { (window: NSWindow) in NSPoint(x: window.frame.minX, y: window.frame.maxY) }
        let taken = Windows.all.filter { $0 !== window }.map(corner)
        var place = corner(window)
        for _ in taken where taken.contains(place) { place = window.cascadeTopLeft(from: place) }
        window.setFrameTopLeftPoint(place)
    }

    func keepPlace() {
        guard let window, let file, window.isVisible, !window.styleMask.contains(.fullScreen) else { return }
        Kept.keep(window.frameDescriptor, of: file)
    }

    private var file: URL? { (document as? NSDocument)?.fileURL }

    func windowDidMove(_ notification: Notification) {
        keepPlace()
        if DocumentWindowController.front === self { Panels.table.follow() }
    }
    func windowDidResize(_ notification: Notification) { keepPlace() }

    // MARK: The clipboard

    var hasSelection: Bool { shown.selected }

    /// Copies or cuts: the core keeps it for itself, and other documents and programs get it
    /// from the pasteboard.
    func copy(with key: String) {
        let some = hasSelection
        act { $0.key(key) }
        if some { shareClipboard() }
    }

    /// Whether this document is what put on the pasteboard what is there.
    private var ownsPasteboard: Bool {
        Self.pasteboardCount == NSPasteboard.general.changeCount && Self.pasteboardOwner === session
    }

    /// Puts what the core's own clipboard holds on the pasteboard.
    private func shareClipboard() {
        session.share(on: .general)
        (Self.pasteboardCount, Self.pasteboardOwner) = (NSPasteboard.general.changeCount, session)
    }

    /// ⌘Z. In Classic Copy and Cut, undone, give back what was on the clipboard before (spec/editing.md), to
    /// other programs too, unless something was copied there in the meantime.
    func undo() {
        let item = session.undoItem
        let copies = Look.isClassic && ownsPasteboard && (item.hasSuffix(" Copy") || item.hasSuffix(" Cut"))
        command { $0.undo() }
        if copies { shareClipboard() }
    }

    /// ⇧⌘Z in Modern. In Classic ⌘Z does it.
    func redo() { command { $0.redo() } }

    func paste() {
        let board = NSPasteboard.general
        if !ownsPasteboard {
            // The Finder puts the name of a file beside it.
            let files = Dragged(board).pictures
            if !files.isEmpty { return files.forEach(insert) }
            if !session.take(board) {
                guard let image = NSImage(pasteboard: board) else { return NSSound.beep() }
                return insert(image)
            }
        }
        act { $0.key("alt+v") }
    }

    // MARK: Inserting files

    /// Puts an image in the text as large as it is, or as wide as an empty page's text.
    func insert(_ image: NSImage) {
        guard let source = image.cgImage(forProposedRect: nil, context: nil, hints: nil) else { return NSSound.beep() }
        let (pixels, width, height) = source.pixels
        let points = min(1, 468 / image.size.width)
        act {
            _ = $0.insert(
                pixels: pixels, width: width, height: height, across: max(1, Int((image.size.width * points).rounded())),
                down: max(1, Int((image.size.height * points).rounded())))
        }
    }

    /// File ▸ Insert Document/Graphic…
    func chooseInsertion() {
        guard let window else { return }
        let panel = NSOpenPanel()
        panel.prompt = "Insert".said
        panel.beginSheetModal(for: window) { [weak self] in
            guard $0 == .OK, let url = panel.url else { return }
            self?.insert(url)
        }
    }

    func insert(_ url: URL) {
        do {
            let data = try Data(contentsOf: url)
            if let richText = RichText(data) {
                act { $0.insert(richText) }
                if let said = richText.said, let window { Question.ask(said, on: window) }
                return
            }
            var done = false
            act { done = $0.insert(file: data) }
            if done { return }
            if let image = NSImage(data: data) { return insert(image) }
            let text = try TextFile.text(data, of: url.shownName, for: .insert)
            guard let breaks = TextFile.askLineBreaks(url.shownName, text) else { return }
            act { $0.insert(text: text, lineBreaks: breaks) }
        } catch {
            presentError(error)
        }
    }

    // MARK: The menus' commands

    @objc func runCommand(_ sender: NSMenuItem) { saying { (sender as? CommandItem)?.command(self) } }

    /// The names of the menu items that are dimmed as things are, kept until something changes: every
    /// item asks whenever a menu opens.
    var dimmed: Set<String> {
        let now = dimmedNow ?? session.dimmed
        dimmedNow = now
        return now
    }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let item = item as? CommandItem else { return true }
        let state = item.state(for: self)
        item.state = state.checked ? .on : .off
        if let title = state.title { item.name = title }
        return state.enabled && !dimmed.contains(item.name) && (!styling || state.definesStyle || item.definesStyles)
    }
}
