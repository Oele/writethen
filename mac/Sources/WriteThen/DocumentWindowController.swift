import AppKit
import Core
import UniformTypeIdentifiers

extension NSPasteboard.PasteboardType {
    /// Everything the core copied, for other documents of WriteThen.
    static let writeThen = NSPasteboard.PasteboardType("org.writethen.clipping")
}

extension Session {
    /// Gives Paste the text on the pasteboard, of another document or another program; false if it has none.
    func take(_ board: NSPasteboard) -> Bool {
        if let clipping = board.data(forType: .writeThen), setClipboard(clipping) { return true }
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
    private(set) var session: Session { didSet { session.set(Kept.preferences) } }
    private(set) var shown: View
    private(set) var format: Format
    private var dimmedNow: Set<String>?
    let page = PageView(frame: .zero)
    private(set) var ruler = RulerBar(frame: .zero)
    private let scrollView = NSScrollView()
    private(set) lazy var styleBar = StyleBar(self)
    /// How far down the core knows the window to be.
    private var told = 0.0
    private var pictures: [Int: DrawnPicture] = [:]
    /// The general pasteboard's count when this document last knew what was on it.
    private static var pasteboard: (count: Int, owner: ObjectIdentifier?) = (-1, nil)

    init(session: Session) {
        self.session = session
        session.setClock(Date())
        session.set(Kept.preferences)
        (shown, format) = (session.view, session.format)
        let window = DocumentWindow(
            contentRect: NSRect(x: 0, y: 0, width: 660, height: 720),
            styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        super.init(window: window)
        window.delegate = self
        window.minSize = NSSize(width: 420, height: 240)
        window.setFrameAutosaveName("Document")
        window.center()
        shouldCascadeWindows = true
        layOut(window)
        page.controller = self
        refresh()
        window.makeFirstResponder(page)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// The appearance has been changed: the same window with other controls.
    func changeLook() {
        guard let window else { return }
        let typing = window.firstResponder === page
        // These two alone: AppKit tells a window's delegate of other things in the same way.
        for name in [NSView.boundsDidChangeNotification, NSView.frameDidChangeNotification] {
            NotificationCenter.default.removeObserver(self, name: name, object: scrollView.contentView)
        }
        (ruler, styleBar) = (RulerBar(frame: .zero), StyleBar(self))
        layOut(window)
        tellWindow()
        refresh()
        if typing { window.makeFirstResponder(page) }
    }

    private func layOut(_ window: NSWindow) {
        ruler.act = { [weak self] change in self?.act(change) }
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
        for view in [ruler, below] {
            view.translatesAutoresizingMaskIntoConstraints = false
            content.addSubview(view)
            view.leadingAnchor.constraint(equalTo: content.leadingAnchor).isActive = true
            view.trailingAnchor.constraint(equalTo: content.trailingAnchor).isActive = true
        }
        NSLayoutConstraint.activate([
            ruler.topAnchor.constraint(equalTo: content.topAnchor),
            ruler.heightAnchor.constraint(equalToConstant: RulerBar.height),
            below.topAnchor.constraint(equalTo: ruler.bottomAnchor),
            below.bottomAnchor.constraint(equalTo: content.bottomAnchor),
        ])
        Look.addCorner(to: content, of: scrollView)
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
        (pictures, told) = ([:], 0)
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
        (shown, format, dimmedNow) = (session.view, session.format, nil)
        page.fit()
        page.tellReader()
        // The core scrolls to follow the insertion point.
        if abs(shown.scroll - told) > 0.5 {
            told = shown.scroll
            scroll(to: told)
        }
        showRuler()
        (document as? NSDocument)?.updateChangeCount(session.changed ? .changeDone : .changeCleared)
        let styles = session.styles
        styling = styles.dialog != nil || styles.list != nil
        styleBar.show(styles, defining: styling)
        Panels.update(self)
        if let alert = shown.alert { answer(alert) }
    }

    /// A style's dialog or the list of styles is open: only the menus that define a style work.
    private(set) var styling = false

    private func showRuler() {
        ruler.show(format.ruler, paperLeft: page.paperLeft - scrollView.contentView.bounds.minX)
    }

    /// Tells the core what part of the document the window shows: also before it is saved, as the file
    /// says where the window was.
    func tellWindow() {
        let window = scrollView.contentView.bounds
        told = max(0, window.minY)
        session.setWindow(top: told, height: window.height)
    }

    /// How far the window is scrolled.
    var top: Double { scrollView.contentView.bounds.minY }

    func scroll(to y: Double) {
        let clip = scrollView.contentView
        let most = max(0, page.frame.height - clip.bounds.height)
        clip.scroll(to: NSPoint(x: clip.bounds.minX, y: min(max(0, y), most)))
        scrollView.reflectScrolledClipView(clip)
    }

    /// The core gives what the pages in the window show, and no others.
    @objc private func scrolled() {
        let window = scrollView.contentView.bounds
        let before = shown.pages(from: told, to: told + window.height)
        if shown.pages(from: window.minY, to: window.maxY) != before {
            tellWindow()
            shown = session.view
            page.needsDisplay = true
        }
        showRuler()
    }

    @objc private func resized() {
        tellWindow()
        shown = session.view
        page.fit()
        showRuler()
    }

    func picture(_ id: Int) -> DrawnPicture? {
        if let made = pictures[id] { return made }
        let picture = DrawnPicture(id, of: session)
        pictures[id] = picture
        return picture
    }

    /// The core has something to say, and waits for OK or Cancel.
    private func answer(_ message: String) {
        guard let window, window.attachedSheet == nil else { return }
        Question.ask(message, shown.alertCancels ? ["OK", "Cancel"] : ["OK"], on: window) { [weak self] in
            let key = $0 == 0 ? "Return" : "alt+period"
            self?.act { $0.key(key) }
        }
    }

    func windowDidBecomeKey(_ notification: Notification) { page.keyboardChanged() }
    func windowDidResignKey(_ notification: Notification) { page.keyboardChanged() }

    /// The document the panels work on: the last one that was in front.
    private(set) static weak var front: DocumentWindowController?

    func windowDidBecomeMain(_ notification: Notification) { comeToFront() }

    func comeToFront() {
        Self.front = self
        Panels.update(self)
    }

    func windowWillClose(_ notification: Notification) {
        keepPlace()
        guard Self.front === self else { return }
        // Its panels go with it; the next document's come when it is in front.
        Self.front = nil
        for panel in [Panels.style, Panels.table] as [ToolPanel] { panel.update() }
    }

    // MARK: Its place on the screen

    /// The window of a file opens where it was the last time, and as large (WriteNow's Save Window Locations).
    /// Any other opens a little below the last one, as AppKit has it.
    func putWhereItWas() {
        guard let window, let place = file.flatMap(Kept.place) else { return }
        shouldCascadeWindows = false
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

    func keepPlace() {
        guard let window, let file, window.isVisible, !window.styleMask.contains(.fullScreen) else { return }
        Kept.keep(window.frameDescriptor, of: file)
    }

    private var file: URL? { (document as? NSDocument)?.fileURL }

    func windowDidMove(_ notification: Notification) { keepPlace() }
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
        Self.pasteboard.count == NSPasteboard.general.changeCount && Self.pasteboard.owner == ObjectIdentifier(session)
    }

    /// Puts what the core's own clipboard holds on the pasteboard.
    private func shareClipboard() {
        session.share(on: .general)
        Self.pasteboard = (NSPasteboard.general.changeCount, ObjectIdentifier(session))
    }

    /// ⌘Z. Undone, Copy and Cut give back what was on the clipboard before (spec/editing.md), to
    /// other programs too, unless something was copied there in the meantime.
    func undo() {
        let item = session.undoItem
        let copies = ownsPasteboard && (item.hasSuffix(" Copy") || item.hasSuffix(" Cut"))
        command { $0.key("alt+z") }
        if copies { shareClipboard() }
    }

    func paste() {
        let board = NSPasteboard.general
        if !ownsPasteboard {
            if !session.take(board) {
                guard let image = NSImage(pasteboard: board) else { return NSSound.beep() }
                return insert(image)
            }
        }
        act { $0.key("alt+v") }
    }

    // MARK: Inserting files

    /// Puts an image in the text as large as it is, or as wide as an empty page's text.
    private func insert(_ image: NSImage) {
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
        panel.prompt = "Insert"
        panel.beginSheetModal(for: window) { [weak self] in
            guard $0 == .OK, let url = panel.url else { return }
            self?.insert(url)
        }
    }

    private func insert(_ url: URL) {
        do {
            let data = try Data(contentsOf: url)
            if let richText = RichText(data) { return act { $0.insert(richText) } }
            var done = false
            act { done = $0.insert(file: data) }
            if done { return }
            if let image = NSImage(data: data) { return insert(image) }
            guard let text = TextFile.text(data) else { throw CocoaError(.fileReadCorruptFile, userInfo: [NSURLErrorKey: url]) }
            guard let breaks = TextFile.askLineBreaks(url.lastPathComponent) else { return }
            act { $0.insert(text: text, lineBreaks: breaks) }
        } catch {
            presentError(error)
        }
    }

    // MARK: The menus' commands

    @objc func runCommand(_ sender: NSMenuItem) { saying { (sender as? CommandItem)?.command(self) } }

    /// The titles of the menu items that are dimmed as things are, kept until something changes: every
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
        if let title = state.title { item.title = title }
        return state.enabled && !dimmed.contains(item.title) && (!styling || item.definesStyles)
    }
}
