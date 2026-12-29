import AppKit
import Core

/// Edit ▸ Show Clipboard (spec/dialogs.md): a small window with what was copied last, in WriteThen
/// or in another program.
final class ClipboardWindow: ToolPanel {
    private let clip = ClipView()
    /// The pasteboard's count when the window looked last.
    private var count = -1
    private var looking: Timer?

    init() {
        let scroll = NSScrollView()
        scroll.documentView = clip
        (scroll.hasVerticalScroller, scroll.hasHorizontalScroller) = (true, true)
        Look.scrollBars(of: scroll)
        scroll.backgroundColor = .white
        super.init("Clipboard", scroll, size: NSSize(width: 476, height: 130))
        Look.addCorner(to: panel.contentView, of: scroll)
    }

    override func place(at document: NSRect) {
        panel.setFrameOrigin(NSPoint(x: document.minX + 14, y: document.minY + 14))
    }

    override func update() { look() }

    override func open() {
        look()
        super.open()
        watch()
    }

    override func reopen(at corner: NSPoint) {
        super.reopen(at: corner)
        watch()
    }

    private func watch() {
        // Nothing tells that something was copied in another program.
        looking?.invalidate()
        looking = Timer.scheduledTimer(withTimeInterval: 0.5, repeats: true) { [weak self] timer in
            guard let self else { return timer.invalidate() }
            // The panels are away while another program is in front, and come back with what was copied there.
            if self.isOpen { self.look() } else if NSApp.isActive { timer.invalidate() }
        }
    }

    /// The lines it shows (for SelfTest).
    var lines: [String] { (clip.shown?.lines ?? []).map { $0.pieces.map(\.text).joined() } }

    func look() {
        let board = NSPasteboard.general
        guard board.changeCount != count else { return }
        count = board.changeCount
        // Paste takes a picture's file as the picture.
        if let file = Dragged(board).pictures.first, let image = NSImage(contentsOf: file) { return clip.show(nil, image) }
        let holder = Session(measurer: Fonts.shared)
        _ = holder.take(board)
        let copied = holder.clipboardSession(measurer: Fonts.shared)
        clip.show(copied, copied == nil ? NSImage(pasteboard: board) : nil)
    }
}

/// The document made of what was copied, or a picture of another program.
private final class ClipView: KeyView {
    private(set) var shown: View?
    private var clip: Session?
    private var pages: [Int] = [] // that `shown` has the lines of
    private var image: NSImage?
    private var pictures: [Int: DrawnPicture] = [:]

    override var ring: NSRect { visibleRect }

    // What is drawn, as text. A picture of another program has none.
    override func isAccessibilityElement() -> Bool { shown != nil || image != nil }
    override func accessibilityRole() -> NSAccessibility.Role? { shown == nil ? .image : .staticText }
    override func accessibilityLabel() -> String? { shown == nil ? "Picture".said : nil }
    override func accessibilityValue() -> Any? { shown == nil ? nil : clip?.reading.text }

    func show(_ clip: Session?, _ image: NSImage?) {
        (self.clip, self.image, pictures) = (clip, image, [:])
        look(at: Double(enclosingScrollView?.contentView.bounds.height ?? 0), from: 0)
        if let shown {
            setFrameSize(NSSize(width: shown.size.width, height: shown.size.height))
            // The margins are less interesting than the text.
            let left = shown.lines.compactMap { $0.pieces.first?.x }.min() ?? 0
            scroll(NSPoint(x: max(left - 14, 0), y: max((shown.lines.first?.top ?? 0) - 4, 0)))
        } else {
            setFrameSize(image?.size ?? NSSize(width: 1, height: 1))
            scroll(NSPoint.zero)
        }
        needsDisplay = true
    }

    /// Asks the clip for what it has there: the core gives the pages in its window only.
    private func look(at height: Double, from top: Double) {
        clip?.setWindow(top: top, height: height)
        shown = clip?.view
        pages = shown?.pages(from: top, to: top + height) ?? []
    }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        if let shown, !Set(shown.pages(from: dirty.minY, to: dirty.maxY)).isSubset(of: pages) {
            look(at: dirty.height, from: dirty.minY)
        }
        if let shown {
            let drawing = Drawing(context: context) { [weak self] in self?.picture($0) }
            drawing.draw(shown, in: dirty, highlight: CGColor(gray: 0.8, alpha: 1), caret: nil)
        } else if let image {
            image.draw(
                in: bounds, from: NSRect.zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
        }
        drawRing()
    }

    private func picture(_ id: Int) -> DrawnPicture? {
        if let made = pictures[id] { return made }
        let picture = clip.flatMap { DrawnPicture(id, of: $0) }
        pictures[id] = picture
        return picture
    }
}
