import AppKit
import Core

/// A WriteNow 4 document, or a text file opened as one. (The name for Info.plist.)
@objc(WTDocument)
final class Document: NSDocument {
    static let writeNow = "org.writethen.writenow4"

    private(set) var session: Session

    override init() {
        session = Session(measurer: Fonts.shared)
        super.init()
        // The core has its own Undo.
        hasUndoManager = false
    }

    private var controller: DocumentWindowController? {
        windowControllers.first as? DocumentWindowController
    }

    override func makeWindowControllers() {
        addWindowController(DocumentWindowController(session: session))
    }

    /// Nothing is saved before the user says so, as in WriteNow.
    override class var autosavesInPlace: Bool { false }

    override func data(ofType typeName: String) throws -> Data { session.file }

    override func read(from data: Data, ofType typeName: String) throws {
        if let opened = Session(document: data, measurer: Fonts.shared) {
            session = opened
        } else if let text = TextFile.text(data), typeName != Self.writeNow || fileURL == nil {
            let name = fileURL?.lastPathComponent ?? displayName ?? "Text"
            guard let breaks = TextFile.askLineBreaks(name) else { throw CocoaError(.userCancelled) }
            session = Session(text: text, lineBreaks: breaks, measurer: Fonts.shared)
        } else {
            throw CocoaError(.fileReadCorruptFile)
        }
        controller?.show(session)
    }

    override func updateChangeCount(withToken token: Any, for operation: NSDocument.SaveOperationType) {
        super.updateChangeCount(withToken: token, for: operation)
        if operation == .saveOperation || operation == .saveAsOperation { session.markSaved() }
    }

    // MARK: Printing

    /// The printed pages on paper of the document's own size.
    private func paper(_ printed: Printed, from settings: NSPrintInfo) -> NSPrintInfo {
        let info = settings.copy() as! NSPrintInfo
        let scale = printed.scale / 100
        let size = NSSize(width: printed.paper[0] * scale, height: printed.paper[1] * scale)
        info.orientation = size.width > size.height ? .landscape : .portrait
        info.paperSize = size
        (info.topMargin, info.bottomMargin, info.leftMargin, info.rightMargin) = (0, 0, 0, 0)
        (info.isHorizontallyCentered, info.isVerticallyCentered) = (false, false)
        (info.horizontalPagination, info.verticalPagination) = (.clip, .clip)
        return info
    }

    override func printOperation(withSettings settings: [NSPrintInfo.AttributeKey: Any]) throws -> NSPrintOperation {
        session.setClock(Date())
        let printed = session.printed
        let info = paper(printed, from: printInfo)
        info.dictionary().addEntries(from: settings)
        let view = PrintedPages(printed) { [weak controller] in controller?.picture($0) }
        let operation = NSPrintOperation(view: view, printInfo: info)
        operation.jobTitle = displayName
        return operation
    }
}

/// The pages for the printer, one below the other.
final class PrintedPages: NSView {
    private let printed: Printed
    private let picture: (Int) -> CGImage?
    private let paper: NSSize

    init(_ printed: Printed, picture: @escaping (Int) -> CGImage?) {
        (self.printed, self.picture) = (printed, picture)
        let scale = printed.scale / 100
        paper = NSSize(width: printed.paper[0] * scale, height: printed.paper[1] * scale)
        super.init(frame: NSRect(x: 0, y: 0, width: paper.width, height: paper.height * Double(printed.pages.count)))
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }

    override func knowsPageRange(_ range: NSRangePointer) -> Bool {
        range.pointee = NSRange(location: 1, length: printed.pages.count)
        return true
    }

    override func rectForPage(_ page: Int) -> NSRect {
        NSRect(x: 0, y: paper.height * Double(page - 1), width: paper.width, height: paper.height)
    }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        for (n, page) in printed.pages.enumerated() where rectForPage(n + 1).intersects(dirty) {
            context.saveGState()
            context.translateBy(x: 0, y: paper.height * Double(n))
            context.scaleBy(x: printed.scale / 100, y: printed.scale / 100)
            Drawing(context: context, picture: picture).draw(page)
            context.restoreGState()
        }
    }
}

/// Text files, to open or to put in a document.
enum TextFile {
    /// Its text, in UTF-8 or else Mac OS Roman; nil for a file with other bytes in it.
    static func text(_ data: Data) -> String? {
        let plain = data.allSatisfy { $0 >= 32 || [9, 10, 12, 13].contains($0) }
        guard plain else { return nil }
        return String(data: data, encoding: .utf8) ?? String(data: data, encoding: .macOSRoman)
    }

    /// WriteNow's question about a text file; nil for Cancel.
    static func askLineBreaks(_ name: String) -> Bool? {
        let alert = NSAlert()
        alert.messageText = "Does the text file “\(name)” have line breaks inserted?"
        for title in ["No", "Yes", "Cancel"] { alert.addButton(withTitle: title) }
        switch alert.runModal() {
        case .alertFirstButtonReturn: return false
        case .alertSecondButtonReturn: return true
        default: return nil
        }
    }
}
