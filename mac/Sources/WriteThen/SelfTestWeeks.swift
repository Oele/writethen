import AppKit
import Core

/// What somebody meets in the first weeks: a letter that came with a message, files of an old Macintosh, a picture from
/// a browser, and a page seen before it is printed.
extension SelfTest {
    func firstWeeks() throws {
        try settingsAlone()
        try cameWithALetter()
        try namesWithASlash()
        try oldNames()
        try pictureOfAPage()
        try previewFollows()
        try overAnother()
    }

    private func fresh(_ text: String) throws -> (Document, DocumentWindowController) {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        let controller = document.windowControllers.first as! DocumentWindowController
        type(text, in: controller)
        return (document, controller)
    }

    /// Opens a file by the way of the Finder and of File ▸ Open….
    private func open(_ file: URL) -> (Document, DocumentWindowController)? {
        var end: Error??
        var opened: Document?
        NSDocumentController.shared.openDocument(withContentsOf: file, display: true) { document, _, error in
            (opened, end) = (document as? Document, .some(error))
        }
        wait { end != nil }
        guard let opened, let controller = opened.windowControllers.first as? DocumentWindowController else {
            expect(false, "\(file.lastPathComponent) opens: \(String(describing: end))")
            return nil
        }
        return (opened, controller)
    }

    /// A folder of this test's own, empty.
    private func place(_ name: String) throws -> URL {
        let place = folder.appendingPathComponent(name, isDirectory: true)
        try? FileManager.default.removeItem(at: place)
        try FileManager.default.createDirectory(at: place, withIntermediateDirectories: true)
        return place
    }

    /// Does something that may put a message in the middle of the screen: what it says. It is answered with its last button.
    private func said(_ work: () -> Void) -> [String] {
        var said: [String] = []
        let timer = Timer(timeInterval: 0.2, repeats: true) { _ in
            guard let window = NSApp.modalWindow else { return }
            said += window.contentView.map(self.texts) ?? []
            NSApp.stopModal(withCode: .alertThirdButtonReturn)
        }
        RunLoop.main.add(timer, forMode: .common)
        defer { timer.invalidate() }
        work()
        wait()
        return said
    }

    /// The preferences are there also while no document is open.
    private func settingsAlone() throws {
        func all(_ menu: NSMenu) -> [NSMenuItem] { menu.items.flatMap { [$0] + ($0.submenu.map(all) ?? []) } }
        let items = NSApp.mainMenu.map(all) ?? []
        for name in ["Settings…", "WriteThen Preferences…"] {
            guard let item = items.first(where: { ($0 as? CommandItem)?.name == name }), let action = item.action else {
                expect(false, "\(name) is in the menus")
                continue
            }
            let delegate = NSApp.delegate as? NSObject
            let isOn = (delegate as? NSMenuItemValidation)?.validateMenuItem(item) == true && delegate?.responds(to: action) == true
            expect(isOn, "\(name) can be chosen without a document")
            guard isOn else { continue }
            let texts = said { _ = delegate?.perform(action, with: item) }
            expect(texts.contains("WriteThen Preferences"), "and opens: \(texts)")
        }
        let other = items.first { ($0 as? CommandItem)?.name == "Page Setup…" }
        let isOff = other.flatMap { (NSApp.delegate as? NSMenuItemValidation)?.validateMenuItem($0) } != true
        expect(isOff, "what is about a document cannot")
    }

    /// Opened out of a message, a file lies in a folder where nobody finds it again: Save asks where to put it.
    private func cameWithALetter() throws {
        let place = FileManager.default.temporaryDirectory.appendingPathComponent("With a letter", isDirectory: true)
        try? FileManager.default.removeItem(at: place)
        try FileManager.default.createDirectory(at: place, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: place) }
        let (written, _) = try fresh("Came with a letter")
        defer { written.close() }
        for format in [Document.Format.writeNow, .word] {
            let file = place.appendingPathComponent("invitation." + (format == .word ? "docx" : "wn"))
            try written.data(ofType: format.rawValue).write(to: file)
            let before = try Data(contentsOf: file)
            guard let (document, controller) = open(file) else { continue }
            defer { document.close() }
            type("Mine. ", in: controller)
            document.save(nil)
            wait { controller.window?.attachedSheet != nil || !document.isDocumentEdited }
            wait()
            let panel = controller.window?.attachedSheet as? NSSavePanel
            let there = panel?.directoryURL?.resolvingSymlinksInPath().path ?? ""
            expect(panel != nil, "\(file.lastPathComponent) of a message: Save asks where to put it")
            expect(there.hasSuffix("/Documents"), "among the user's documents: \(there)")
            let name = panel?.nameFieldStringValue ?? ""
            expect(name.hasPrefix("invitation") && !name.contains("copy"), "with its name: \(name)")
            panel?.cancel(nil)
            wait { controller.window?.attachedSheet == nil }
            expect(try Data(contentsOf: file) == before && document.isDocumentEdited, "and until then nothing is saved")
            // Once it has a place it goes on there.
            let kept = try self.place("letters kept").appendingPathComponent(file.lastPathComponent)
            var end: Error??
            document.save(to: kept, ofType: format.rawValue, for: .saveAsOperation) { end = .some($0) }
            wait { end != nil }
            type("More. ", in: controller)
            document.save(nil)
            wait { !document.isDocumentEdited }
            expect(!document.isDocumentEdited && document.fileURL == kept, "saved elsewhere it stays there")
        }
    }

    /// The Finder shows a slash in a name, and the disk has a colon for it.
    private func namesWithASlash() throws {
        let place = try place("slashes")
        // GitHub stores no pictures of a run beside such a name.
        defer { try? FileManager.default.removeItem(at: place) }
        let (written, _) = try fresh("With a date in its name")
        defer { written.close() }
        for (format, end) in [(Document.Format.rtf, "rtf"), (.text, "txt"), (.older, "wn")] {
            let file = place.appendingPathComponent("brief 26:12.\(end)")
            try written.data(ofType: format.rawValue).write(to: file)
            let question = TextFile.askLineBreaks
            var asked: String?
            TextFile.askLineBreaks = { name, _ in
                asked = name
                return false
            }
            defer { TextFile.askLineBreaks = question }
            guard let (document, _) = open(file) else { continue }
            defer { document.close() }
            expect(document.displayName == "brief 26/12", "a name with a slash: \(document.displayName ?? "") of \(end)")
            expect(asked.map { $0 == "brief 26/12.txt" } ?? (format != .text), "also in a question: \(asked ?? "")")
        }
        // The save panel begins with that name, and the disk gets a colon again.
        guard let (document, controller) = open(place.appendingPathComponent("brief 26:12.rtf")) else { return }
        defer { document.close() }
        document.save(nil)
        wait { controller.window?.attachedSheet is NSSavePanel }
        for _ in 0..<2 { wait() }
        let panel = controller.window?.attachedSheet as? NSSavePanel
        let name = panel?.url?.lastPathComponent ?? "no panel"
        expect(name.hasPrefix("brief 26:12"), "Save gives it that name: \(name), \(panel?.nameFieldStringValue ?? "")")
        panel?.cancel(nil)
        wait { controller.window?.attachedSheet == nil }
    }

    /// A document of an old Macintosh has no extension, or what looks like one: it is saved in its place all the same.
    private func oldNames() throws {
        let place = try place("old names")
        let (written, _) = try fresh("From an old Macintosh")
        defer { written.close() }
        for name in ["Letter", "Report 3.5"] {
            let file = place.appendingPathComponent(name)
            try written.data(ofType: Document.writeNow).write(to: file)
            let before = try Data(contentsOf: file)
            guard let (document, controller) = open(file) else { continue }
            defer { document.close() }
            type("Now. ", in: controller)
            document.save(nil)
            wait { controller.window?.attachedSheet != nil || !document.isDocumentEdited }
            expect(try Data(contentsOf: file) != before && !document.isDocumentEdited, "“\(name)” is saved in its place")
            let there = try FileManager.default.contentsOfDirectory(atPath: place.path).filter { $0.hasPrefix(name) }
            expect(there == [name] && document.fileURL?.lastPathComponent == name, "with the name it has: \(there)")
        }
    }

    /// A browser puts the address of a picture beside it as text.
    private func pictureOfAPage() throws {
        let (document, controller) = try fresh("")
        defer { document.close() }
        let image = NSImage(size: NSSize(width: 40, height: 30), flipped: false) {
            NSColor.red.setFill()
            $0.fill()
            return true
        }
        let pictures = { controller.shown.lines.flatMap(\.pieces).filter { $0.graphic != nil }.count }
        let text = { controller.session.text(lineBreaks: false).trimmingCharacters(in: .whitespacesAndNewlines) }
        let board = NSPasteboard.general
        let address = "https://example.org/a%20picture.png"
        let put = { (picture: Bool, text: String) in
            board.clearContents()
            let item = NSPasteboardItem()
            if picture, let tiff = image.tiffRepresentation { item.setData(tiff, forType: .tiff) }
            item.setString(address, forType: .URL)
            item.setString(text, forType: .string)
            board.writeObjects([item])
        }
        for shown in [address, "https://example.org/a picture.png"] {
            put(true, shown)
            let before = pictures()
            controller.paste()
            expect(pictures() == before + 1 && !text().contains("example"), "a picture of a page is pasted: \(text())")
            Panels.clipboard.look()
            expect(Panels.clipboard.lines.isEmpty, "and shown on the Clipboard: \(Panels.clipboard.lines)")
        }
        let before = pictures()
        put(false, address)
        controller.paste()
        expect(pictures() == before && text().contains(address), "an address is pasted as text: \(text())")
        put(true, "Words of a table")
        controller.paste()
        expect(pictures() == before && text().contains("Words of a table"), "and so is text with a picture of it: \(text())")
    }

    /// Print Preview shows what was typed after it was opened, and Print… can be chosen in it.
    private func previewFollows() throws {
        let (document, controller) = try fresh("One page")
        defer { document.close() }
        choose("File", "Print Preview", in: controller)
        wait { Preview.sheets != nil }
        defer { Preview.end() }
        guard let sheets = Preview.sheets, let window = Preview.content?.window else { return expect(false, "Print Preview opens") }
        expect(sheets.places == "Page 1 of 1", "a page: \(sheets.places)")
        let prints = #selector(NSDocument.printDocument(_:))
        var next: NSResponder? = window.firstResponder
        while let there = next, !there.responds(to: prints) { next = there.nextResponder }
        expect(next != nil || window.windowController?.responds(to: prints) == true, "Print… can be chosen while it is in front")
        type((1...60).map { "\rLine \($0)" }.joined(), in: controller)
        wait { sheets.places != "Page 1 of 1" }
        expect(sheets.places == "Page 1 of 2", "typed on, it has another page: \(sheets.places)")
        sheets.click(0, at: 0.5, across: 0.5)
        expect(sheets.whole == 0, "a page at full size")
        controller.act { session in ["alt+a", "BackSpace"].forEach { session.key($0) } }
        wait { sheets.places == "Page 1 of 1" }
        expect(sheets.places == "Page 1 of 1", "and all deleted, one: \(sheets.places)")
    }

    /// Two windows have never one file: each would save over what the other has.
    private func overAnother() throws {
        let place = try place("two")
        let files = ["one.wn", "two.wn"].map { place.appendingPathComponent($0) }
        let (written, _) = try fresh("The first")
        defer { written.close() }
        for file in files { try written.data(ofType: Document.writeNow).write(to: file) }
        let before = try Data(contentsOf: files[0])
        guard let (one, _) = open(files[0]), let (two, controller) = open(files[1]) else { return }
        defer { [one, two].forEach { $0.close() } }
        type("The second. ", in: controller)
        var saved: Error??
        two.save(to: files[0], ofType: Document.writeNow, for: .saveAsOperation) { saved = .some($0) }
        wait { saved != nil }
        let told = (saved ?? nil)?.localizedDescription ?? "nothing"
        expect(told == "That document is currently in use. Save with a different name.", "over an open document: \(told)")
        expect(try Data(contentsOf: files[0]) == before && two.fileURL == files[1] && two.isDocumentEdited, "both stay as they are")
        two.save(nil)
        wait { !two.isDocumentEdited }
        expect(!two.isDocumentEdited, "and in its own file it is saved")
    }
}
