import AppKit
import Core
import UniformTypeIdentifiers

/// What another program drags over a document's text: a picture goes into it, where a mark shows that follows the
/// pointer, and any other file opens as a document.
struct Dragged {
    static let types: [NSPasteboard.PasteboardType] = [.fileURL, .png, .tiff]

    let pictures, documents: [URL]
    /// A picture that is no file, as one from a page in a browser.
    let isImage: Bool
    /// When the text was scrolled last for it.
    var scrolled: TimeInterval = 0

    init(_ board: NSPasteboard) {
        let files = board.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
        let isPicture = { (file: URL) in
            (try? file.resourceValues(forKeys: [.contentTypeKey]))?.contentType?.conforms(to: .image) == true
        }
        (pictures, documents) = (files.filter(isPicture), files.filter { !isPicture($0) })
        isImage = files.isEmpty && board.availableType(from: [.png, .tiff]) != nil
    }

    var holdsPicture: Bool { isImage || !pictures.isEmpty }
    var isEmpty: Bool { !holdsPicture && documents.isEmpty }
}

extension PageView {
    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation {
        dragged = Dragged(sender.draggingPasteboard)
        return follow(sender)
    }

    /// AppKit asks this over and over, also while the pointer stands still.
    override func draggingUpdated(_ sender: NSDraggingInfo) -> NSDragOperation {
        if dragged?.holdsPicture == true { scroll(along: sender) }
        return follow(sender)
    }

    override func draggingExited(_ sender: NSDraggingInfo?) { (dragged, landing) = (nil, nil) }
    override func draggingEnded(_ sender: NSDraggingInfo) { (dragged, landing) = (nil, nil) }
    override func prepareForDragOperation(_ sender: NSDraggingInfo) -> Bool { true }

    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        defer { (self.dragged, landing) = (nil, nil) }
        guard let dragged = self.dragged, let controller, !follow(sender).isEmpty else { return false }
        let image = dragged.isImage ? NSImage(pasteboard: sender.draggingPasteboard) : nil
        if dragged.isImage, image == nil { return false }
        let at = place(of: sender)
        unmarkText()
        // The other program waits for the answer, and what comes here may ask something first.
        DispatchQueue.main.async { controller.take(dragged, image, at: at) }
        return true
    }

    private func place(of sender: NSDraggingInfo) -> NSPoint { onPaper(convert(sender.draggingLocation, from: nil)) }

    /// Shows where a picture would go, and says whether anything here takes what is dragged: as with a click, nothing
    /// does under a dialog, and no picture goes on a header, footer or footnote of the pages.
    private func follow(_ sender: NSDraggingInfo) -> NSDragOperation {
        let isFree = window?.attachedSheet == nil && NSApp.modalWindow == nil
        let (at, holdsPicture) = (place(of: sender), dragged?.holdsPicture == true)
        let takesPicture = isFree && holdsPicture && controller?.styling == false
        landing = takesPicture ? controller?.session.insertion(x: at.x, y: at.y) : nil
        guard isFree, dragged?.isEmpty == false, !holdsPicture || landing != nil else { return [] }
        let offered = sender.draggingSourceOperationMask
        return offered.contains(.copy) ? .copy : offered.intersection(.generic)
    }

    /// Near the window's edges the text goes on, twenty times a second at the most.
    private func scroll(along sender: NSDraggingInfo) {
        let now = ProcessInfo.processInfo.systemUptime
        guard let seen = enclosingScrollView?.contentView.bounds, now - (dragged?.scrolled ?? now) > 0.05 else { return }
        let at = convert(sender.draggingLocation, from: nil)
        let step = { (at: Double, from: Double, to: Double) -> Double in at < from + 20 ? -18 : at > to - 20 ? 18 : 0 }
        let (aside, down) = (step(at.x, seen.minX, seen.maxX), step(at.y, seen.minY, seen.maxY))
        if (aside, down) == (0, 0) { return }
        dragged?.scrolled = now
        controller?.scroll(to: seen.minY + down)
        controller?.scroll(aside: aside)
    }
}

extension DocumentWindowController {
    /// What was let go over the text, `at` a place on the paper. The next picture goes behind the one before.
    func take(_ dragged: Dragged, _ image: NSImage?, at: NSPoint) {
        // Who drags something here goes on here.
        NSApp.activate(ignoringOtherApps: true)
        if dragged.holdsPicture {
            window?.makeKeyAndOrderFront(nil)
            window?.makeFirstResponder(page)
            act { $0.drop(x: at.x, y: at.y) }
        }
        image.map(insert)
        dragged.pictures.forEach(insert)
        for file in dragged.documents {
            NSDocumentController.shared.openDocument(withContentsOf: file, display: true) { _, _, error in
                if let error { NSApp.presentError(error) }
            }
        }
    }
}
