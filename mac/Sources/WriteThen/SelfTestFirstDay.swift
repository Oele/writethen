import AppKit
import Core

/// Where somebody stops who has never seen WriteThen before: a second window, a letter from Word and back to it, a word
/// that was found.
extension SelfTest {
    func firstDay() throws {
        icon()
        try windowsApart()
        try roomForAFile()
        try folderItCameFrom()
        try foundWord()
        try goesOnForWord()
        try savedInItsPlace()
        try whatWordHasNoPlaceFor()
        try wayBack()
        try outOfThePreview()
        try pageZero()
    }

    /// The Finder and the title bars have the icon from here, and not from the file itself.
    private func icon() {
        let icon = NSWorkspace.shared.icon(forFile: Bundle.main.bundlePath)
        let colours = { (size: Int, draw: (NSRect) -> Void) -> [CGFloat] in
            guard
                let image = NSBitmapImageRep(
                    bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4,
                    hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
            else { return [] }
            NSGraphicsContext.saveGraphicsState()
            defer { NSGraphicsContext.restoreGraphicsState() }
            NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: image)
            let place = NSRect(x: 0, y: 0, width: size, height: size)
            NSColor.white.setFill()
            place.fill()
            draw(place)
            return (0..<size * size).flatMap { n -> [CGFloat] in
                let colour = image.colorAt(x: n % size, y: n / size)
                return [colour?.redComponent ?? 0, colour?.greenComponent ?? 0, colour?.blueComponent ?? 0]
            }
        }
        for size in [16, 32] {
            let small = colours(size) { icon.draw(in: $0) }
            let large = colours(size) { icon.representations.max { $0.pixelsWide < $1.pixelsWide }?.draw(in: $0) }
            let apart = zip(small, large).reduce(0) { $0 + abs($1.0 - $1.1) } / CGFloat(max(small.count, 1))
            expect(apart < 0.2, "the icon in \(size) points is the large one: \(apart) apart")
        }
    }

    private func new(_ text: String) throws -> (Document, DocumentWindowController) {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        let controller = document.windowControllers.first as! DocumentWindowController
        type(text, in: controller)
        return (document, controller)
    }

    private func corner(_ controller: DocumentWindowController?) -> NSPoint {
        controller?.window.map { NSPoint(x: $0.frame.minX, y: $0.frame.maxY) } ?? .zero
    }

    /// No window hides another wholly.
    private func windowsApart() throws {
        let three = try ["One", "Two", "Three"].map(new)
        defer { three.forEach { $0.0.close() } }
        let corners = three.map { corner($0.1) }
        expect(Set(corners.map(NSStringFromPoint)).count == 3, "new windows show each other's title: \(corners)")
    }

    /// The empty window that the application began with goes when a file is opened; one with text stays.
    private func roomForAFile() throws {
        let (written, _) = try new("Kept")
        defer { written.close() }
        let (empty, _) = try new("")
        let file = folder.appendingPathComponent("first day.wn")
        try written.data(ofType: Document.writeNow).write(to: file)
        let opened = try Document(contentsOf: file, ofType: Document.writeNow)
        defer { opened.close() }
        NSDocumentController.shared.addDocument(opened)
        opened.makeWindowControllers()
        opened.showWindows()
        let there = NSDocumentController.shared.documents
        expect(!there.contains(empty) && there.contains(written), "a file takes the place of an empty window, and of no other")
    }

    private func save(_ document: Document, as format: Document.Format, _ name: String) -> Error? {
        var end: Error??
        document.save(to: folder.appendingPathComponent(name), ofType: format.rawValue, for: .saveAsOperation) { end = .some($0) }
        wait { end != nil }
        return end ?? nil
    }

    /// A letter of another program's is a new document, and Save begins in the folder that it came from.
    private func folderItCameFrom() throws {
        let (written, _) = try new("From another program")
        defer { written.close() }
        _ = save(written, as: .rtf, "from another.rtf")
        let letter = folder.appendingPathComponent("from another.rtf")
        let opened = try Document(contentsOf: letter, ofType: Document.Format.rtf.rawValue)
        opened.makeWindowControllers()
        defer { opened.close() }
        let panel = NSSavePanel()
        _ = opened.prepareSavePanel(panel)
        let place = panel.directoryURL?.resolvingSymlinksInPath().path
        expect(place == folder.resolvingSymlinksInPath().path, "Save goes to the folder it came from: \(place ?? "")")
        let mail = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Containers")
        expect(!Document.isOwn(mail), "but not to a program's own")
    }

    /// Find/Replace has the keyboard, and what it found has the colour of what is selected.
    private func foundWord() throws {
        let (document, controller) = try new("The word is here")
        defer { document.close() }
        let isOpen = Panels.find.isOpen
        Panels.find.open()
        Panels.find.fill("word", "", .find)
        wait()
        if controller.window?.isMainWindow == true, Panels.find.isInUse {
            expect(controller.page.isInFront, "a word that was found is seen while the panel has the keyboard")
        } else {
            print("      the program is not in front: \(NSApp.isActive)")
        }
        shot(controller.window, "first-day-found")
        if !isOpen { Panels.find.panel.close() }
    }

    /// A document goes on in the .docx that it is saved as; its .wn stays as it was. In Classic that is a copy.
    private func goesOnForWord() throws {
        let (document, controller) = try new("Saved for Word")
        defer { document.close() }
        expect(document.isDocumentEdited, "a letter that is not saved")
        let words = save(document, as: .text, "first day.txt")
        expect(Self.isCopy(words) && document.isDocumentEdited, "nor is it with its text alone")
        let rich = save(document, as: .rtf, "first day.rtf")
        expect(rich == nil && !document.isDocumentEdited && document.fileURL == nil, "saved as RTF, which has all of it")
        let another = try Document(contentsOf: folder.appendingPathComponent("first day.wn"), ofType: Document.writeNow)
        another.makeWindowControllers()
        another.close()
        expect(controller.window?.isVisible == true, "it keeps its window when another file is opened")
        type("!", in: controller)
        expect(document.isDocumentEdited, "and changed again")
        _ = save(document, as: .writeNow, "goes on.wn")
        let before = try Data(contentsOf: folder.appendingPathComponent("goes on.wn"))
        type("!", in: controller)
        let error = save(document, as: .word, "goes on.docx")
        let file = folder.appendingPathComponent("goes on.docx")
        let isItsFile = document.fileURL == file && document.fileType == Document.Format.word.rawValue
        expect(error == nil && isItsFile && !document.isDocumentEdited, "it goes on in the .docx: \(error?.localizedDescription ?? "")")
        let after = try Data(contentsOf: folder.appendingPathComponent("goes on.wn"))
        expect(after == before, "the first file is as it was")
        let first = try Data(contentsOf: file)
        type("!", in: controller)
        document.save(nil)
        wait { !document.isDocumentEdited }
        let second = try Data(contentsOf: file)
        expect(!document.isDocumentEdited && second != first && second.starts(with: Data("PK".utf8)), "Save updates it")
        controller.act { $0.undo() }
        expect(controller.session.text(lineBreaks: false).hasPrefix("Saved for Word"), "Undo is still there")

        Look.isClassic = true
        defer { Look.isClassic = false }
        let (other, _) = try new("Saved for Word")
        defer { other.close() }
        let copy = save(other, as: .word, "first day.docx")
        expect(Self.isCopy(copy) && other.isDocumentEdited && other.fileURL == nil, "in Classic it is a copy")
        let there = folder.appendingPathComponent("first day.docx")
        let made = try Document(contentsOf: there, ofType: Document.Format.word.rawValue)
        made.makeWindowControllers()
        defer { made.close() }
        expect(made.fileURL == nil && made.displayName == "first day (WN4)", "and opens as a new one: \(made.displayName ?? "")")
    }

    /// Opens a .docx as the Finder does, and puts away what is told of it.
    func ofWord(_ file: URL) throws -> (Document, DocumentWindowController, NSWindow)? {
        let document = try Document(contentsOf: file, ofType: Document.Format.word.rawValue)
        NSDocumentController.shared.addDocument(document)
        document.makeWindowControllers()
        document.showWindows()
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window,
            let sheet = sheet(on: window)
        else {
            expect(false, "\(file.lastPathComponent) opens, and what is left out is told")
            return nil
        }
        end(sheet, .alertFirstButtonReturn)
        return (document, controller, window)
    }

    /// Hears whether a document was saved, as macOS does that closes it.
    private final class Hears: NSObject {
        var saved: Bool?
        @objc func document(_ document: NSDocument, didSave: Bool, contextInfo: UnsafeMutableRawPointer?) { saved = didSave }
    }

    /// Save with another program's .docx: it asks before something of it is lost, once.
    private func savedInItsPlace() throws {
        let file = try commented("theirs")
        let before = try Data(contentsOf: file)
        guard let (document, controller, window) = try ofWord(file) else { return }
        defer { document.close() }
        expect(document.fileURL == file && !document.isDocumentEdited, "a document of Word has its file")
        type("Mine. ", in: controller)
        let asked = { (hears: Hears) -> NSWindow? in
            let heard = #selector(Hears.document(_:didSave:contextInfo:))
            document.save(withDelegate: hears, didSave: heard, contextInfo: nil)
            return self.sheet(on: window)
        }
        var hears = Hears()
        guard let question = asked(hears) else { return expect(false, "it asks what would be lost") }
        let said = question.contentView.map(texts) ?? []
        let (what, more) = (
            "WriteThen cannot save everything that is in “theirs.docx”.",
            "This would be lost or changed: 1 comment and the tracked changes. Save a copy to keep the file as it is."
        )
        expect(said.contains(what) && said.contains(more), "it asks what would be lost: \(said)")
        let named = { (name: String) in self.buttons(in: question.contentView).first { $0.title == name } }
        expect(named("Save a Copy")?.keyEquivalent == "\r" && named("Replace") != nil && named("Cancel") != nil, "a copy is what Return gives")
        picture(question.contentView, "first-day-word-lost")
        end(question, .alertThirdButtonReturn)
        let kept = try Data(contentsOf: file) == before
        expect(hears.saved == false && document.isDocumentEdited && kept, "Cancel saves nothing, and tells whoever closes it")

        // Save a Copy: macOS's own panel, with a name to begin with.
        hears = Hears()
        guard let again = asked(hears) else { return expect(false, "it asks again") }
        end(again, .alertFirstButtonReturn)
        wait { window.attachedSheet is NSSavePanel }
        let panel = window.attachedSheet as? NSSavePanel
        expect(panel?.nameFieldStringValue.hasPrefix("theirs copy") == true, "a name for the copy: \(panel?.nameFieldStringValue ?? "none")")
        shot(window, "first-day-word-copy")
        panel?.cancel(nil)
        wait { hears.saved != nil && window.attachedSheet == nil }
        expect(hears.saved == false && document.fileURL == file, "given up there it stays what it is")
        let error = save(document, as: .word, "theirs copy.docx")
        let copy = folder.appendingPathComponent("theirs copy.docx")
        expect(error == nil && document.fileURL == copy && !document.isDocumentEdited, "it goes on in the copy")
        expect(try Data(contentsOf: file) == before, "and the file is as it was")
        type("Mine. ", in: controller)
        document.save(nil)
        wait { !document.isDocumentEdited }
        expect(!document.isDocumentEdited && window.attachedSheet == nil, "where nothing more is asked")

        guard let (other, typed, shown) = try ofWord(file) else { return }
        defer { other.close() }
        type("Mine. ", in: typed)
        // In the other look it is still what it was when it was opened.
        Look.isClassic = true
        defer { Look.isClassic = false }
        other.save(nil)
        guard let last = sheet(on: shown) else { return expect(false, "it asks in Classic too") }
        let whole = last.contentView.map(texts) ?? []
        expect(whole.contains("\(what) \(more)"), "with the same words: \(whole)")
        picture(last.contentView, "first-day-word-lost-classic")
        end(last, NSApplication.ModalResponse(1))
        wait { !other.isDocumentEdited }
        let now = try Data(contentsOf: file)
        expect(other.fileURL == file && now != before && now.starts(with: Data("PK".utf8)), "Replace saves it there")
        type("Mine. ", in: typed)
        other.save(nil)
        wait { !other.isDocumentEdited }
        expect(!other.isDocumentEdited && shown.attachedSheet == nil, "and once is enough")
    }

    /// Before a document goes on in a .docx it is told what that cannot hold.
    private func whatWordHasNoPlaceFor() throws {
        let (document, controller) = try new("Wrapped")
        defer { document.close() }
        controller.act {
            var setup = $0.pageSetup
            setup.wrap = 30
            _ = $0.setPageSetup(setup)
        }
        var said: [String] = []
        let answered = { (answer: NSApplication.ModalResponse) -> Error? in
            said = []
            let timer = Timer(timeInterval: 0.2, repeats: true) { timer in
                guard let window = NSApp.modalWindow else { return }
                timer.invalidate()
                said = window.contentView.map(self.texts) ?? []
                NSApp.stopModal(withCode: answer)
            }
            RunLoop.main.add(timer, forMode: .common)
            defer { timer.invalidate() }
            return self.save(document, as: .word, "wrapped.docx")
        }
        let file = folder.appendingPathComponent("wrapped.docx")
        let given = answered(.alertThirdButtonReturn)
        expect(
            said.contains("“wrapped.docx” cannot hold everything that is in this document.")
                && said.contains { $0.contains("settings that only WriteThen has") }, "it asks before it goes on: \(said)")
        expect(Self.isCopy(given) && !FileManager.default.fileExists(atPath: file.path), "Cancel saves nothing")
        let copy = answered(.alertFirstButtonReturn)
        let isThere = FileManager.default.fileExists(atPath: file.path)
        expect(Self.isCopy(copy) && isThere && document.fileURL == nil && document.isDocumentEdited, "Save a Copy leaves it where it is")
        let error = answered(.alertSecondButtonReturn)
        expect(error == nil && document.fileURL == file && !document.isDocumentEdited, "Save Anyway goes on in it")
        type("!", in: controller)
        document.save(nil)
        wait { !document.isDocumentEdited }
        expect(!document.isDocumentEdited && controller.window?.attachedSheet == nil, "where it is not asked again")
    }

    /// Out of a note by the button above it and by Escape: the text is where it was in the window, with the insertion
    /// point behind the note's number.
    private func wayBack() throws {
        let (document, controller) = try new((1...60).map { "Line \($0)" }.joined(separator: "\r"))
        defer { document.close() }
        guard let window = controller.window else { return }
        controller.act { session in for _ in 1...8 { session.key("Up") } }
        choose("Format", "Insert New Footnote", in: controller)
        let bar = controller.wayBack
        let button = bar.button
        wait()
        let isThere = !bar.isHidden && bar.frame.height > 20
        expect(controller.shown.view == .footnotes && isThere, "a way back stands above a note: \(bar.frame)")
        expect(button.title == "Back to the Text" && button.isEnabled, "it is called \(button.title)")
        type("A note", in: controller)
        shot(window, "first-day-note")
        button.performClick(nil)
        wait()
        let place = { [controller.top, controller.shown.caret?.y ?? -1] }
        let there = place()
        let isGone = bar.isHidden && bar.frame.height == 0
        expect(controller.shown.view == .document && isGone, "it goes back, and is gone: \(bar.frame)")
        let (page, at) = (controller.page, controller.shown.caret.map(controller.page.inView))
        let isSeen = at.map { page.visibleRect.contains($0) } == true
        expect(window.firstResponder === page && isSeen, "the text has the keyboard, with the number in sight: \(there)")
        choose("View", "Footnote View", in: controller)
        wait()
        key("Escape", in: window)
        wait()
        expect(controller.shown.view == .document && place() == there, "Escape goes back too, to the same place: \(place())")
        type("!", in: controller)
        let line = controller.session.text(lineBreaks: false).split(separator: "\n").first { $0.contains("!") }
        expect(line?.hasPrefix("Line 52") == true && line?.hasSuffix("!") == true, "behind the number: \(line ?? "")")

        choose("Format", "Insert New Footer", in: controller)
        wait()
        expect(controller.shown.view == .headerfooter && !bar.isHidden, "a footer has it too")
        shot(window, "first-day-footer")
        Look.isClassic = true
        defer { Look.isClassic = false }
        wait()
        key("Escape", in: window)
        expect(controller.shown.view == .headerfooter && controller.wayBack.isHidden, "Classic has neither")
    }

    /// Escape closes Print Preview, by the way that a key comes to a window, and it goes with its document.
    private func outOfThePreview() throws {
        let (document, controller) = try new("On paper")
        defer { document.close() }
        for (sign, held) in [("Escape", NSEvent.ModifierFlags()), (".", .command)] {
            choose("File", "Print Preview", in: controller)
            wait { Preview.sheets != nil }
            guard let window = Preview.content?.window else { return expect(false, "Print Preview opens") }
            window.sendEvent(event(sign, nil, held, in: window))
            wait()
            expect(Preview.content == nil && !window.isVisible, "\(sign) closes it")
        }
        let (other, its) = try new("Closed under it")
        var setup = its.session.pageSetup
        setup.firstPage = 5
        its.act { self.expect($0.setPageSetup(setup), "a document that begins with page 5") }
        choose("File", "Print Preview", in: its)
        wait { Preview.sheets != nil }
        let places = Preview.sheets?.places ?? ""
        expect(places == "Page 5 of 5".said, "the numbers that are on the pages: \(places)")
        let window = Preview.content?.window
        other.close()
        wait()
        expect(Preview.content == nil && window?.isVisible == false, "it goes with its document")
    }

    /// Go to Page… goes to a title page with the number 0 too.
    private func pageZero() throws {
        let (document, controller) = try new((1...90).map { "Line \($0)" }.joined(separator: "\r"))
        defer { document.close() }
        var setup = controller.session.pageSetup
        setup.firstPage = 0
        controller.act { self.expect($0.setPageSetup(setup), "a document that begins with page 0") }
        wait()
        let below = controller.top
        choose("View", "Go to Page…", in: controller)
        guard let sheet = sheet(on: controller.window) else { return expect(false, "Go to Page… opens a sheet") }
        func fields(_ view: NSView) -> [NSTextField] {
            ((view as? NSTextField).map { [$0] } ?? []).filter(\.isEditable) + view.subviews.flatMap(fields)
        }
        let field = sheet.contentView.flatMap { fields($0).first }
        field?.integerValue = 0
        end(sheet, NSApplication.ModalResponse(1))
        expect(field != nil && below > 700 && controller.top < 50, "to page 0: from \(below) to \(controller.top)")
    }
}
