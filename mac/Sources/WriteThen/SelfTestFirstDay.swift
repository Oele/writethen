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
        try copyForWord()
        try wayBack()
        try outOfThePreview()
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
        let (written, _) = try new("From Word")
        defer { written.close() }
        _ = save(written, as: .word, "from word.docx")
        let letter = folder.appendingPathComponent("from word.docx")
        let opened = try Document(contentsOf: letter, ofType: Document.Format.word.rawValue)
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

    /// Whoever has saved a letter for Word has saved it: closing it asks nothing, until something is changed.
    private func copyForWord() throws {
        let (document, controller) = try new("Saved for Word")
        defer { document.close() }
        expect(document.isDocumentEdited, "a letter that is not saved")
        let words = save(document, as: .text, "first day.txt")
        expect(Self.isCopy(words) && document.isDocumentEdited, "nor is it with its text alone")
        let error = save(document, as: .word, "first day.docx")
        let isSaved = !document.isDocumentEdited && document.fileURL == nil
        expect(error == nil && isSaved, "saved for Word: \(error?.localizedDescription ?? "")")
        let another = try Document(contentsOf: folder.appendingPathComponent("first day.wn"), ofType: Document.writeNow)
        another.makeWindowControllers()
        another.close()
        expect(controller.window?.isVisible == true, "it keeps its window when another file is opened")
        type("!", in: controller)
        expect(document.isDocumentEdited, "and changed again")
        Look.isClassic = true
        defer { Look.isClassic = false }
        let copy = save(document, as: .word, "first day.docx")
        expect(Self.isCopy(copy) && document.isDocumentEdited, "in Classic it is a copy")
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

    /// Escape closes Print Preview, by the way that a key comes to a window.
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
    }
}
