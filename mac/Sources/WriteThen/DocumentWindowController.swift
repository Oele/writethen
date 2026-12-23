import AppKit
import Core
import UniformTypeIdentifiers

extension NSPasteboard.PasteboardType {
    /// Everything the core copied, for other documents of WriteThen.
    static let writeThen = NSPasteboard.PasteboardType("org.writethen.clipping")
}

/// A document's window: the ruler over the text, and its styles under it. Everything done to the
/// document goes through `act`, which then shows what the core says.
final class DocumentWindowController: NSWindowController, NSWindowDelegate, NSMenuItemValidation {
    private(set) var session: Session { didSet { session.set(Kept.preferences) } }
    private(set) var shown: View
    private(set) var format: Format
    let page = PageView(frame: .zero)
    private(set) var ruler = RulerBar(frame: .zero)
    private let scrollView = NSScrollView()
    private(set) lazy var styleBar = StyleBar(self)
    /// How far down the core knows the window to be.
    private var told = 0.0
    private var pictures: [Int: CGImage] = [:]
    /// The general pasteboard's count when this document last knew what was on it.
    private static var pasteboard: (count: Int, owner: ObjectIdentifier?) = (-1, nil)

    init(session: Session) {
        self.session = session
        session.setClock(Date())
        session.set(Kept.preferences)
        (shown, format) = (session.view, session.format)
        let window = NSWindow(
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

    private func refresh() {
        (shown, format) = (session.view, session.format)
        page.fit()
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
    private var styling = false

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

    /// The core lays out the headers, footers and notes of the pages in the window only.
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

    func picture(_ id: Int) -> CGImage? {
        if let made = pictures[id] { return made }
        guard let (pixels, width, height) = session.picture(id) else { return nil }
        let image = CGImage.of(pixels, width: width, height: height)
        pictures[id] = image
        return image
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
        guard Self.front === self else { return }
        // Its panels go with it; the next document's come when it is in front.
        Self.front = nil
        for panel in [Panels.style, Panels.table] as [ToolPanel] { panel.update() }
    }

    // MARK: The clipboard

    var hasSelection: Bool { !shown.highlight.isEmpty || shown.chosen != nil }

    /// Copies or cuts: the core keeps it for itself, and other documents and programs get it
    /// from the pasteboard.
    func copy(with key: String) {
        let some = hasSelection
        act { $0.key(key) }
        guard some, let everything = session.clipboard else { return }
        let board = NSPasteboard.general
        board.clearContents()
        board.setData(everything, forType: .writeThen)
        if let rtf = session.clipboardRTF { board.setData(Data(rtf.utf8), forType: .rtf) }
        if let text = session.clipboardText { board.setString(text, forType: .string) }
        Self.pasteboard = (board.changeCount, ObjectIdentifier(session))
    }

    func paste() {
        let board = NSPasteboard.general
        if Self.pasteboard.count != board.changeCount || Self.pasteboard.owner != ObjectIdentifier(session) {
            if let clipping = board.data(forType: .writeThen), session.setClipboard(clipping) {
            } else if let text = board.string(forType: .string) {
                session.setClipboard(text: text)
            } else if let image = NSImage(pasteboard: board) {
                return insert(image)
            } else {
                return NSSound.beep()
            }
        }
        act { $0.key("alt+v") }
    }

    // MARK: Inserting files

    /// Puts an image in the text as large as it is, or as wide as an empty page's text.
    private func insert(_ image: NSImage) {
        guard let source = image.cgImage(forProposedRect: nil, context: nil, hints: nil) else { return NSSound.beep() }
        let kept = min(1, 2000 / Double(max(source.width, source.height)))
        let (width, height) = (
            max(1, Int(Double(source.width) * kept)), max(1, Int(Double(source.height) * kept))
        )
        var pixels = Data(count: 4 * width * height)
        pixels.withUnsafeMutableBytes {
            let context = CGContext(
                data: $0.baseAddress, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 4 * width,
                space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            // The core's pictures lie on white paper.
            context?.setFillColor(CGColor(gray: 1, alpha: 1))
            context?.fill(CGRect(x: 0, y: 0, width: width, height: height))
            context?.draw(source, in: CGRect(x: 0, y: 0, width: width, height: height))
        }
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

    @objc func runCommand(_ sender: NSMenuItem) { (sender as? CommandItem)?.command(self) }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let item = item as? CommandItem else { return true }
        let state = item.state(for: self)
        item.state = state.checked ? .on : .off
        if let title = state.title { item.title = title }
        return state.enabled && (!styling || item.definesStyles)
    }
}
