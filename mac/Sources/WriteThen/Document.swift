import AppKit
import Core
import UniformTypeIdentifiers

/// A WriteNow 4 document or one of Word, or an older one, a MacWrite document, an RTF or a text file opened as one.
/// (The name for Info.plist.)
@objc(WTDocument)
final class Document: NSDocument {
    static let writeNow = Format.writeNow.rawValue

    private(set) var session: Session

    override init() {
        session = Session(measurer: Fonts.shared)
        super.init()
        // The core has its own Undo.
        hasUndoManager = false
    }

    /// File ▸ New.
    convenience init(type typeName: String) throws {
        self.init()
        fileType = typeName
        session = DefaultDocument.session()
    }

    /// A new document with the letters of a merge.
    convenience init(_ letters: Session) throws {
        self.init()
        (fileType, session) = (Self.writeNow, letters)
    }

    /// Puts such a document in a window of its own.
    static func show(_ letters: Session) {
        do {
            let document = try Document(letters)
            NSDocumentController.shared.addDocument(document)
            document.makeWindowControllers()
            document.showWindows()
            // Nobody has saved them yet.
            document.controller?.act { _ in }
        } catch {
            NSApp.presentError(error)
        }
    }

    private var controller: DocumentWindowController? {
        windowControllers.first as? DocumentWindowController
    }

    /// The name of a document made from a text or RTF file or from a document of WriteNow 2.2 or older or of MacWrite,
    /// and in Classic from one of Word. It is a new document then, and the file stays as it was: Save asks where to
    /// put the document.
    private var madeName: String?
    /// That file.
    private var madeOf: URL?
    /// What the user is to know of what the document does not have of the file it was made from.
    private var leftOut: String?

    /// What the document is called that is made of an older one or of another program's, without the file's
    /// extension. WriteNow puts its version behind it (spec/file-format-2.md).
    private func nameMade(without ends: String...) -> String {
        let name = fileURL?.shownName ?? displayName ?? "Document"
        let end = ends.first { name.lowercased().hasSuffix($0) } ?? ""
        return name.dropLast(end.count) + (Look.isClassic ? " (WN4)" : "")
    }

    override var displayName: String! {
        get { fileURL == nil ? madeName ?? ownName ?? super.displayName : super.displayName }
        set { (ownName, super.displayName) = (nil, newValue) }
    }

    /// The name of a new document where AppKit's is that of one that came back: AppKit does not count those.
    private var ownName: String?

    /// "Untitled 2" if there is an "Untitled" already, or the first number after that which is free.
    private static func free(_ name: String, beside others: [String]) -> String {
        guard others.contains(name) else { return name }
        let words = name.split(separator: " ")
        let first = words.count > 1 && Int(words[words.count - 1]) != nil ? words.dropLast().joined(separator: " ") : name
        return (2...).lazy.map { "\(first) \($0)" }.first { !others.contains($0) } ?? name
    }

    /// A copy as RTF did for its file: there is nothing to save, and still it is a letter of somebody's.
    private var isCopied = false

    /// New, empty and without a question on it.
    private var isUntouched: Bool {
        fileURL == nil && madeName == nil && copy == nil && !isCopied && !session.changed
            && controller?.window?.attachedSheet == nil
    }

    override func makeWindowControllers() {
        // What is opened takes the place of the empty window that the application began with.
        if fileURL != nil {
            for case let other as Document in NSDocumentController.shared.documents where other !== self && other.isUntouched {
                other.close()
            }
        }
        if madeName != nil, let source = fileURL {
            NSDocumentController.shared.noteNewRecentDocumentURL(source)
            (madeOf, fileURL, fileType, fileModificationDate) = (source, nil, Self.writeNow, nil)
        }
        let back = autosavedContentsFileURL.map(takeBack)
        if fileURL == nil, madeName == nil, let name = displayName {
            let others = NSDocumentController.shared.documents.filter { $0 !== self }.compactMap(\.displayName)
            let free = Self.free(name, beside: others)
            if free != name { ownName = free }
        }
        let window = DocumentWindowController(session: session)
        addWindowController(window)
        window.putWhereItWas()
        // In Classic one made from an older document or another program's counts as changed: closing it asks.
        if session.changed { updateChangeCount(.changeDone) }
        // Its window is on the screen by then.
        if let back { DispatchQueue.main.async { self.tell(broughtBack: back) } }
        if let leftOut { DispatchQueue.main.async { self.tell(leftOut) } }
    }

    /// Nothing is saved before the user says so, as in WriteNow.
    override class var autosavesInPlace: Bool { false }

    override func data(ofType typeName: String) throws -> Data {
        for case let window as DocumentWindowController in windowControllers { window.tellWindow() }
        return switch Format(rawValue: typeName) {
        case .text: Data(session.text(lineBreaks: false).utf8)
        case .lines: Data(session.text(lineBreaks: true).utf8)
        case .macWrite:
            if let macWrite = session.macWriteFile { macWrite } else { throw refused }
        case .older:
            if let older = session.olderFile { older } else { throw refused }
        case .rtf: rtf
        case .word: word
        case .writeNow, nil: session.file
        }
    }

    private var rtf: Data {
        session.givePNGs(.document)
        return Data(session.rtf.utf8)
    }

    private var word: Data {
        session.givePNGs(.document)
        return session.wordFile
    }

    // MARK: Bringing back (Recovery)

    /// The copy that is kept of this document while it is changed.
    private(set) var copy: UnsavedCopy?

    /// AppKit asks for this a while after a change. Its own way would put the copy of a document that has a
    /// file beside that file.
    override func autosave(withImplicitCancellability cancellable: Bool, completionHandler: @escaping (Error?) -> Void) {
        for case let window as DocumentWindowController in windowControllers { window.tellWindow() }
        // What comes from now on is for the next time.
        super.updateChangeCount(.changeAutosaved)
        // The user can do nothing about a full disk that does not show when saving, and works on as before.
        guard session.changed, let document = session.unsavedCopy(),
            let copy = copy
                ?? (try? UnsavedCopy(
                    in: Recovery.folder, name: displayName, file: fileURL, read: fileModificationDate, ofWord: isOfWord))
        else { return completionHandler(nil) }
        self.copy = copy
        Recovery.disk.async {
            let done = (try? copy.keep(document.file)) != nil
            DispatchQueue.main.async {
                // So macOS knows it too, when it opens the windows of the last time again.
                if done, self.copy === copy { self.autosavedContentsFileURL = copy.url }
                completionHandler(nil)
            }
        }
    }

    /// The document was saved or given up.
    func forgetCopy() {
        guard let copy, !Recovery.isEnding else { return }
        copy.remove()
        (self.copy, autosavedContentsFileURL) = (nil, nil)
    }

    override func updateChangeCount(_ change: NSDocument.ChangeType) {
        super.updateChangeCount(change)
        if change == .changeCleared { forgetCopy() }
    }

    override func close() {
        forgetCopy()
        // NSDocument removes the file that this names, and a copy that is still there is to stay (Recovery.end).
        autosavedContentsFileURL = nil
        super.close()
    }

    /// This document was read from such a copy: it has the name, and its file if that is what it was. What to
    /// tell the user.
    private func takeBack(from url: URL) -> String {
        let made = UnsavedCopy.made(url) ?? Date()
        copy = UnsavedCopy.take(url)
        // One that belongs to another WriteThen is not to go when this document is saved.
        if copy != nil { UnsavedCopy.trying(url, true) } else { autosavedContentsFileURL = nil }
        let name = copy?.about.name ?? fileURL?.shownName ?? displayName ?? "Untitled".said
        var file = copy?.about.file?.same
        // A document has one window.
        if let there = file.flatMap(NSDocumentController.shared.document(for:)), there !== self { file = nil }
        let moved = file == nil && copy?.about.file != nil
        let attributes = file.flatMap { try? FileManager.default.attributesOfItem(atPath: $0.resolvingSymlinksInPath().path) }
        let isOfWord = copy?.about.isOfWord == true
        fileType = isOfWord ? Format.word.rawValue : Self.writeNow
        (fileURL, fileModificationDate) = (file, attributes?[.modificationDate] as? Date)
        if file == nil { madeName = name }
        let saved = file.flatMap { try? Data(contentsOf: $0) }
        if isOfWord, let docx = saved.flatMap({ RichText($0) }) {
            session.broughtBack(from: docx)
        } else {
            session.broughtBack(from: isOfWord ? nil : saved)
        }
        return UnsavedCopy.message(name, made: made, moved: moved)
    }

    private func tell(broughtBack message: String) {
        // That it is told shows that the document can be shown.
        if let copy { UnsavedCopy.trying(copy.url, false) }
        guard let window = windowControllers.first?.window else { return }
        // Who does not want it closes it, and is asked then: nothing goes by one wrong button.
        Question.ask(message, on: window)
        Voice.sayAtStart(message, in: window)
    }

    // MARK: Saving

    /// Why there is no copy.
    private var refused: CocoaError {
        CocoaError(.fileWriteUnknown, userInfo: [NSLocalizedDescriptionKey: session.saidOfCopy ?? "This document is too long.".said])
    }

    /// Tells what a copy does not have of the document, on its window if it is there still.
    private func tell(_ said: String) {
        if let window = controller?.window, window.isVisible {
            Question.ask(said, on: window)
        } else {
            _ = Question.ask(said, ["OK"])
        }
    }

    /// WriteNow's types in Save As…, in its order with Word behind them, by the names `data(ofType:)` gets.
    enum Format: String, CaseIterable {
        case writeNow = "org.writethen.writenow4"
        case text = "public.plain-text"
        case lines = "org.writethen.text-with-line-breaks"
        case macWrite = "org.writethen.macwrite"
        case older = "org.writethen.writenow2"
        case rtf = "public.rtf"
        case word = "org.openxmlformats.wordprocessingml.document"

        var title: String {
            switch self {
            case .writeNow: "WriteNow"
            case .text: "Text"
            case .lines: "Text with line breaks"
            case .macWrite: "MacWrite"
            case .older: "WriteNow 2.2"
            case .rtf: "RTF"
            case .word: "Word (.docx)"
            }
        }

        var type: UTType {
            switch self {
            // A document's bytes tell its version, so an old one has the same extension.
            case .writeNow, .older: UTType(exportedAs: Self.writeNow.rawValue)
            case .macWrite: UTType(importedAs: rawValue)
            case .text, .lines: .plainText
            case .rtf: .rtf
            // macOS itself knows it.
            case .word: UTType(rawValue) ?? .data
            }
        }
    }

    private var format = Format.writeNow
    private weak var savePanel: NSSavePanel?

    override var shouldRunSavePanelWithAccessoryView: Bool { false }
    override var fileTypeFromLastRunSavePanel: String? { format.rawValue }

    override func prepareSavePanel(_ panel: NSSavePanel) -> Bool {
        format = isOfWord && (makesCopy || !Look.isClassic) ? .word : .writeNow
        if makesCopy, let name = fileURL?.deletingPathExtension().lastPathComponent {
            panel.nameFieldStringValue = "\(name) copy".said
        }
        let types = Self.types(classic: Look.isClassic)
        types.selectItem(at: types.indexOfItem(withRepresentedObject: format.rawValue))
        (types.target, types.action) = (self, #selector(chooseFormat))
        savePanel = panel
        let row = NSStackView(views: [NSTextField(labelWithString: "Save as type:".said), types])
        row.edgeInsets = NSEdgeInsets(top: 10, left: 20, bottom: 10, right: 20)
        row.setFrameSize(row.fittingSize)
        panel.accessoryView = row
        panel.allowedContentTypes = [format.type]
        if fileURL == nil, let folder = madeOf?.deletingLastPathComponent(), Self.isOwn(folder) { panel.directoryURL = folder }
        if isLent { panel.directoryURL = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first }
        return true
    }

    /// Whether somebody keeps files in that folder.
    static func isOwn(_ folder: URL) -> Bool {
        !isOfPrograms(folder) && FileManager.default.isWritableFile(atPath: folder.path)
    }

    /// Whether programs alone keep files there: one for mail has what came with a letter in such a folder, where nobody
    /// finds a document again. iCloud Drive and its like are in the Library too.
    private static func isOfPrograms(_ folder: URL) -> Bool {
        let path = folder.resolvingSymlinksInPath().pathComponents
        let home = FileManager.default.homeDirectoryForCurrentUser.resolvingSymlinksInPath().pathComponents
        if path.starts(with: home + ["Library"]) {
            return !["Mobile Documents", "CloudStorage"].contains(path.dropFirst(home.count + 1).first)
        }
        // "/var" is a link to "/private/var", which not every path is told by.
        return path.drop { ["/", "private"].contains($0) }.starts(with: ["var", "folders"])
    }

    /// Where the user has put the document with Save.
    private var chosen: URL?
    /// It was opened out of a letter: Save asks where to put it, as with a new one.
    private var isLent: Bool {
        fileURL.map { $0 != chosen && Self.isOfPrograms($0.deletingLastPathComponent()) } == true
    }

    /// The kinds of file to choose from: WriteNow's list in Classic. In Modern the older ones stand last, below a line.
    static func types(classic: Bool) -> NSPopUpButton {
        let types = NSPopUpButton(frame: .zero, pullsDown: false)
        var kinds: [Format?] = Format.allCases
        if !classic { kinds = [.writeNow, .rtf, .word, .text, .lines, nil, .macWrite, .older] }
        for kind in kinds {
            guard let kind else {
                types.menu?.addItem(.separator())
                continue
            }
            let own = kind == .writeNow && !classic
            types.addItem(withTitle: (own ? "WriteThen (.wn, opens in WriteNow 4 too)" : kind.title).said)
            types.lastItem?.representedObject = kind.rawValue
        }
        return types
    }

    @objc private func chooseFormat(_ types: NSPopUpButton) {
        format = (types.selectedItem?.representedObject as? String).flatMap(Format.init) ?? .writeNow
        savePanel?.allowedContentTypes = [format.type]
    }

    /// Whether the document's own file is a .docx.
    private var isOfWord: Bool { fileType == Format.word.rawValue }
    /// The document is to go on in a copy of its .docx, which its user has yet to give a name.
    private var makesCopy = false

    /// What would be lost with a .docx as the document's own file, where its user does not know of it.
    private func lost(replaces: Bool) -> String? {
        _ = word
        return session.docxLost(replaces: replaces)
    }

    /// The question before that. With `replaces` something goes that is in the file `name`, else that is in the document.
    private func question(_ name: String, _ lost: String, replaces: Bool) -> (text: String, more: String, buttons: [String]) {
        if replaces {
            let more = "This would be lost or changed: \(lost). Save a copy to keep the file as it is."
            return ("WriteThen cannot save everything that is in “\(name)”.", more, ["Save a Copy", "Replace", "Cancel"])
        }
        let more = "This would be lost or changed: \(lost). Save a copy to go on in the document as it is."
        return ("“\(name)” cannot hold everything that is in this document.", more, ["Save a Copy", "Save Anyway", "Cancel"])
    }

    /// Save, also of a document that is closed or when WriteThen quits. Before something is lost from its .docx it asks:
    /// here, as macOS cannot show the save panel for the copy once it has begun to save.
    override func save(withDelegate delegate: Any?, didSave: Selector?, contextInfo: UnsafeMutableRawPointer?) {
        makesCopy = false
        if isLent {
            return runModalSavePanel(for: .saveAsOperation, delegate: delegate, didSave: didSave, contextInfo: contextInfo)
        }
        guard isOfWord, let name = fileURL?.shownName, let window = controller?.window, let lost = lost(replaces: true)
        else { return super.save(withDelegate: delegate, didSave: didSave, contextInfo: contextInfo) }
        let (text, more, buttons) = question(name, lost, replaces: true)
        Question.ask(text, more: more, buttons, on: window) { answer in
            switch answer {
            case 0:
                self.makesCopy = true
                self.runModalSavePanel(for: .saveAsOperation, delegate: delegate, didSave: didSave, contextInfo: contextInfo)
            case 1:
                self.session.docxAgreed(replaces: true)
                super.save(withDelegate: delegate, didSave: didSave, contextInfo: contextInfo)
            default:
                // Whoever closes it is told that it was not saved, as macOS does after Cancel in the save panel.
                typealias DidSave = @convention(c) (NSObject, Selector, NSDocument, Bool, UnsafeMutableRawPointer?) -> Void
                guard let delegate = delegate as? NSObject, let didSave, let method = delegate.method(for: didSave) else { return }
                unsafeBitCast(method, to: DidSave.self)(delegate, didSave, self, false, contextInfo)
            }
        }
    }

    override func saveAs(_ sender: Any?) {
        makesCopy = false
        super.saveAs(sender)
    }

    /// In a format that a document cannot go on in it saves a copy, as WriteNow does (X2): the document keeps its name and
    /// its changes stay unsaved. In Modern an RTF copy that has all of a document without a file will do for its file, and
    /// a document goes on in a .docx.
    override func save(
        to url: URL, ofType typeName: String, for operation: NSDocument.SaveOperationType,
        completionHandler: @escaping (Error?) -> Void
    ) {
        let made = Format(rawValue: typeName)
        let goesOn = made == .word && (operation == .saveOperation || makesCopy || !Look.isClassic)
        var copy = made.map { $0 != .writeNow && !goesOn } ?? false
        let isItsFile = url.standardizedFileURL == fileURL?.standardizedFileURL
        // Two windows with one file would each save over what the other has.
        let there = operation == .saveOperation ? nil : NSDocumentController.shared.document(for: url)
        let isAnothers = there != nil && there !== self
        if isAnothers || isItsFile && (copy || isOfWord && made != .word) {
            let message = "That document is currently in use. Save with a different name.".said
            return completionHandler(CocoaError(.fileWriteUnknown, userInfo: [NSLocalizedDescriptionKey: message]))
        }
        if goesOn, operation == .saveAsOperation, let lost = lost(replaces: isItsFile) {
            let (text, more, buttons) = question(url.shownName, lost, replaces: isItsFile)
            savePanel?.orderOut(nil)
            // What was asked just now, when a copy was chosen, is not asked again.
            switch makesCopy && !isItsFile ? 1 : Question.ask(text, more: more, buttons) {
            case 0 where isItsFile:
                // Once macOS is done with this one.
                RunLoop.main.perform {
                    self.makesCopy = true
                    self.runModalSavePanel(for: .saveAsOperation, delegate: nil, didSave: nil, contextInfo: nil)
                }
                return completionHandler(CocoaError(.userCancelled))
            case 0: copy = true
            case 1: session.docxAgreed(replaces: isItsFile)
            default: return completionHandler(CocoaError(.userCancelled))
            }
        }
        super.save(to: url, ofType: typeName, for: copy ? .saveToOperation : operation) { [weak self, session, copy] error in
            // Here and not in updateChangeCount(withToken:for:), which macOS does not call.
            if error == nil, !copy, operation != .saveToOperation, operation != .autosaveElsewhereOperation {
                if goesOn { session.markDocxSaved() } else { session.markSaved() }
                self?.makesCopy = false
                if operation == .saveAsOperation { self?.chosen = url }
                self?.forgetCopy()
            }
            // Of a .docx that a document goes on in it was asked.
            let tells = [.macWrite, .older, .word].contains(made) && !goesOn
            let said = error == nil && tells ? session.saidOfCopy : nil
            let hasAll = error == nil && said == nil && made == .rtf
            let isKept = hasAll && !Look.isClassic && self?.fileURL == nil
            if isKept {
                self?.isCopied = true
                session.markSaved()
                self?.updateChangeCount(.changeCleared)
            }
            // Else the document has not been saved. macOS would close one that was asked about on closing, and what the
            // copy lacks would be gone; of a cancelled save it says nothing, and leaves the document open.
            completionHandler(copy && !isKept ? error ?? CocoaError(.userCancelled) : error)
            // After the sheet of the save panel: this is one too.
            if let said { RunLoop.main.perform { self?.tell(said) } }
        }
    }

    override func fileNameExtension(
        forType typeName: String, saveOperation: NSDocument.SaveOperationType
    ) -> String? {
        Format(rawValue: typeName)?.type.preferredFilenameExtension
    }

    /// A MacWrite document gets its type and creator, by which the programs of an old Macintosh know it.
    override func fileAttributesToWrite(
        to url: URL, ofType typeName: String, for saveOperation: NSDocument.SaveOperationType,
        originalContentsURL absoluteOriginalContentsURL: URL?
    ) throws -> [String: Any] {
        var attributes = try super.fileAttributesToWrite(
            to: url, ofType: typeName, for: saveOperation, originalContentsURL: absoluteOriginalContentsURL)
        if Format(rawValue: typeName) == .macWrite {
            for (key, code) in [(FileAttributeKey.hfsTypeCode, "WORD"), (FileAttributeKey.hfsCreatorCode, "MACA")] {
                attributes[key.rawValue] = NSNumber(value: code.utf8.reduce(UInt32(0)) { $0 << 8 | UInt32($1) })
            }
        }
        return attributes
    }

    override class var writableTypes: [String] { Format.allCases.map(\.rawValue) }
    override func writableTypes(for operation: NSDocument.SaveOperationType) -> [String] { Self.writableTypes }

    override func read(from data: Data, ofType typeName: String) throws {
        if let opened = Session(document: data, measurer: Fonts.shared) {
            session = opened
            if Session.isOlder(data) { madeName = nameMade(without: ".wn", ".mw") }
        } else if let richText = RichText(data) {
            session = Session(richText, measurer: Fonts.shared)
            // In Modern a .docx is the document's own file, unless there is something else in it.
            if !Look.isClassic, Format(rawValue: typeName) == .word, data.starts(with: [0x50, 0x4b]) {
                session.ownDocx()
            } else {
                madeName = nameMade(without: ".rtf", ".docx")
            }
            leftOut = richText.said
        } else {
            let name = fileURL?.shownName ?? displayName ?? "Text"
            let text = try TextFile.text(data, of: name, for: .open)
            guard let breaks = TextFile.askLineBreaks(name, text) else { throw CocoaError(.userCancelled) }
            session = DefaultDocument.session(text: text, lineBreaks: breaks)
            madeName = (name as NSString).deletingPathExtension
        }
        controller?.show(session)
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
        let picture: (Int) -> DrawnPicture?
        if let controller {
            picture = { [weak controller] in controller?.picture($0) }
        } else {
            // The letters of a merge are printed without a window.
            picture = { [session] in DrawnPicture($0, of: session) }
        }
        let view = PrintedPages(printed, picture: picture)
        let operation = NSPrintOperation(view: view, printInfo: info)
        operation.jobTitle = displayName
        return operation
    }
}

extension URL {
    /// The file's name as the Finder shows it: where that has a slash, the disk has a colon.
    var shownName: String { lastPathComponent.replacingOccurrences(of: ":", with: "/") }
}

/// The pages for the printer, one below the other.
final class PrintedPages: NSView {
    private let printed: Printed
    private let picture: (Int) -> DrawnPicture?
    private let paper: NSSize

    init(_ printed: Printed, picture: @escaping (Int) -> DrawnPicture?) {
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

    /// The paper's own corner. AppKit would begin where the printer can print, a quarter of an inch from there.
    override func locationOfPrintRect(_ rect: NSRect) -> NSPoint { .zero }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        for n in printed.pages.indices where rectForPage(n + 1).intersects(dirty) {
            context.saveGState()
            context.translateBy(x: 0, y: paper.height * Double(n))
            context.scaleBy(x: printed.scale / 100, y: printed.scale / 100)
            Drawing(context: context, picture: picture).draw(printed.pages[n])
            context.restoreGState()
        }
    }
}

/// The two ways to read a text whose lines may have been broken by hand, each with a few of them.
final class LineEnds: NSStackView {
    private var buttons: [NSButton] = []

    init(_ lines: Session.LineBreaks) {
        super.init(frame: .zero)
        (orientation, alignment, spacing) = (.vertical, .leading, 8)
        let names = ["At the end of every line", "Only at an empty line, and the other lines go on"]
        for (n, name) in names.enumerated() {
            let button = Look.radioButton(name, self, #selector(pressed))
            button.state = (n == 1) == lines.likely ? .on : .off
            buttons.append(button)
            let sample = NSTextField(wrappingLabelWithString: lines.samples[n].joined(separator: "\n\n"))
            sample.maximumNumberOfLines = 9
            sample.textColor = .secondaryLabelColor
            sample.widthAnchor.constraint(equalToConstant: 380).isActive = true
            let indented = NSStackView(views: [sample])
            indented.edgeInsets = NSEdgeInsets(top: 0, left: 20, bottom: 8, right: 0)
            addArrangedSubview(button)
            addArrangedSubview(indented)
        }
    }

    required init?(coder: NSCoder) { nil }

    @objc private func pressed(_ sender: NSButton) { buttons.forEach { $0.state = $0 === sender ? .on : .off } }

    var byHand: Bool { buttons[1].state == .on }

    func ask(_ name: String) -> Bool? {
        Sheet("Where does a paragraph of “\(name)” end?", on: nil, [self]).runModal() == 1 ? byHand : nil
    }
}

/// A file of another program, of which WriteThen can say no more than what it is and what to do.
struct OtherKind: LocalizedError {
    let told: [String]
    var errorDescription: String? { told.first?.said }
    /// AppKit has a sentence of its own for a file that cannot be opened, and puts this behind it.
    var failureReason: String? { told.first?.said }
    var recoverySuggestion: String? { told.last?.said }
}

/// Text files, to open or to put in a document.
enum TextFile {
    /// The text of a file that is no document. An error that says what it is and what to do, if it is no text either.
    static func text(_ data: Data, of name: String, for use: Session.Use) throws -> String {
        if let told = Session.told(of: name, data, for: use) { throw OtherKind(told: told) }
        return Session.text(in: data) ?? ""
    }

    /// Whether the lines of the text file `name` were broken by hand; nil for Cancel. WriteNow asks it of every text; in
    /// Modern only of one that does not show it. (A variable for SelfTest.)
    static var askLineBreaks: (_ name: String, _ text: String) -> Bool? = { name, text in
        if !Look.isClassic, let lines = Session.lineBreaks(in: text) {
            return lines.byHand ?? LineEnds(lines).ask(name)
        }
        switch Question.ask("Does the text file “\(name)” have line breaks inserted?", ["No", "Yes", "Cancel"]) {
        case 0: return false
        case 1: return true
        default: return nil
        }
    }
}
