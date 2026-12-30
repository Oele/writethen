import AppKit
import Core

/// Tries the application out as a user would, on machines nobody sits at: it writes a letter with
/// key events and menu items, saves it, opens it again and prints it to PDF, with a picture
/// after every step. Ends with status 1 if anything is not as it should be.
final class SelfTest {
    let folder: URL
    private var wrong = 0
    /// What a screen reader found in the windows so far (SelfTestWays.swift).
    var names = ""

    /// The whole path: what is dragged has to have one.
    init(_ folder: URL) { self.folder = folder.absoluteURL }

    /// What a save says that made a copy and leaves the document unsaved.
    static func isCopy(_ error: Error?) -> Bool { (error as? CocoaError)?.code == .userCancelled }

    func expect(_ right: Bool, _ what: String) {
        print("\(right ? "ok   " : "WRONG") \(what)")
        if !right { wrong += 1 }
    }

    func run() {
        NSApp.activate(ignoringOtherApps: true)
        do {
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            // Not the one of whoever runs this, and none left by a run before.
            DefaultDocument.file = folder.appendingPathComponent("default/WriteThen Default Document.wn")
            try? DefaultDocument.restore()
            Recovery.folder = folder.appendingPathComponent("unsaved", isDirectory: true)
            try? FileManager.default.removeItem(at: Recovery.folder)
            // Here alone; what whoever runs this has chosen stays.
            Look.isClassic = false
            // US Letter and inches, wherever this Mac is.
            Kept.region = "US"
            let zoom = Kept.zoom
            Kept.zoom = .percent(100)
            defer { Kept.zoom = zoom }
            WordLists.own = folder.appendingPathComponent("default/Own Words.txt")
            try? WordLists.removeOwn()
            let language = WordLists.chosen
            WordLists.chosen = nil
            defer { WordLists.chosen = language }
            if !Self.books.isEmpty {
                try speed(Self.books)
                exit(0)
            }
            widths()
            try letter()
        } catch {
            expect(false, "no error: \(error)")
        }
        print(wrong == 0 ? "all right" : "\(wrong) wrong")
        exit(wrong == 0 ? 0 : 1)
    }

    /// Text is drawn as wide as the core laid it out: its characters' widths together.
    private func widths() {
        // With characters that are several for Unicode: a family, a flag, a skin tone, an accent.
        let text = "Two of the AWAY fjords, “fifty-five” — WAVE. To Yé 👨\u{200d}👩\u{200d}👧 🇳🇱 👍🏽 x\u{301}"
        for name in Fonts.classic + ["No Such Font"] {
            for style: FontStyle in [[], .bold, .italic, [.bold, .italic], .outline, .shadow, .condense, .extend] {
                let key = FontKey(name: name, size: 12, style: style)
                let sum = text.reduce(0) { $0 + Fonts.shared.width(of: $1, in: key) }
                let drawn = Fonts.shared.line(text, key).width
                if abs(sum - drawn) > 0.5 { expect(false, "\(name) \(style.rawValue): \(sum) laid out, \(drawn) drawn") }
                // Each a point further from the next, and all of them a twentieth wider before that.
                let wider = Fonts.shared.line(text, key, spread: 1, wide: 1.05).width - Double(text.count)
                if abs(sum * 1.05 - wider) > 0.5 { expect(false, "\(name) \(style.rawValue): \(wider) drawn wider") }
            }
            let reach = Fonts.shared.reach(of: FontKey(name: name, size: 12, style: []))
            print("      \(name): \(Fonts.shared.face(FontKey(name: name, size: 12, style: [])).font.fontName), \(reach)")
        }
    }

    private func letter() throws {
        let documents = NSDocumentController.shared
        let document = try documents.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else {
            return expect(false, "a document has a window")
        }
        // As large as the first one ever, whatever size macOS has kept from a run before.
        controller.window?.setContentSize(NSSize(width: 660, height: 720))
        type("Dear reader,\r\rThis letter was written in ", in: controller)
        choose("Style", "Bold", in: controller)
        type("WriteThen", in: controller)
        choose("Style", "Bold", in: controller)
        type(" on a Mac. It goes on until the line is full, and wraps to the next one.\r", in: controller)
        controller.ruler.act?({ $0.align(2) })
        choose("Size", "24 Point", in: controller)
        type("In the middle\r", in: controller)
        controller.ruler.act?({ $0.align(0) })
        choose("Size", "12 Point", in: controller)
        for style in ["Italic", "Outline", "Shadow", "Strike Thru"] {
            choose("Style", style, in: controller)
            type(style + " ", in: controller)
            choose("Style", "Plain Text", in: controller)
        }
        type("\r", in: controller)
        let lines = words(controller.shown)
        expect(lines.first == "Dear reader,", "typing shows: \(lines)")
        // As high as in WriteNow, which has it 28; the font of macOS reaches over 30.
        let large = zip(lines, controller.shown.lines).first { $0.0 == "In the middle" }?.1.height ?? 0
        expect(large == 28, "a line of Geneva in 24 points: \(large)")
        expect(controller.shown.lines[2].pieces.contains { $0.text == "WriteThen" && $0.style == .bold }, "bold")
        expect(document.isDocumentEdited, "the document has changed")
        expect(controller.session.undoItem == "Undo Typing", "Undo has a name")
        picture(controller, "1-letter")

        controller.session.insertTable(format: 5, columns: 3, rows: 3)
        controller.act { _ in }
        for cell in ["Heading", "One", "Two", "Three"] { type(cell + "\t", in: controller) }
        let page = controller.page
        page.scroll(.zero)
        let blank = page.bitmapImageRepForCachingDisplay(in: page.bounds)
        blank.map { page.cacheDisplay(in: page.bounds, to: $0) }
        choose("View", "Show Invisibles", in: controller)
        picture(controller, "2-table")
        if let blank, let signs = page.bitmapImageRepForCachingDisplay(in: page.bounds) {
            page.cacheDisplay(in: page.bounds, to: signs)
            let scale = Double(signs.pixelsWide) / page.bounds.width
            // The first line has a space and the paragraph's end, each at its place in the line.
            let line = controller.shown.lines[0]
            for sign in line.invisibles ?? [] {
                let place = page.inView(Rect(x: sign.x, y: line.top + sign.y, width: sign.width, height: sign.height))
                let columns = Int(place.minX * scale)..<Int(place.maxX * scale)
                let rows = Int(place.minY * scale)..<Int(place.maxY * scale)
                let drawn = rows.contains { y in columns.contains { signs.colorAt(x: $0, y: y) != blank.colorAt(x: $0, y: y) } }
                expect(drawn, "a sign for a \(sign.kind) in the first line")
            }
            expect(line.invisibles?.count == 2, "two signs in the first line")
            // Along the first cell of the table, and below the paragraph after it.
            let waves = controller.shown.guides.filter { $0.kind == .from || $0.kind == .to }
            expect(waves.map(\.kind) == [.from, .to], "the table is kept with the paragraph after it")
            let drawn = waves.allSatisfy { wave in
                let place = page.inView(wave.dots[0])
                let (x, y) = (Int(place.midX * scale), Int(place.midY * scale))
                return signs.colorAt(x: x, y: y) != blank.colorAt(x: x, y: y)
            }
            expect(drawn, "points in the first cell and below that paragraph")
        }
        choose("View", "Hide Invisibles", in: controller)

        // The mouse: a double click takes the word, and a copy goes to other programs.
        let first = controller.shown.lines[0]
        click(x: first.pieces[0].x + 4, y: first.top + 8, count: 2, in: controller)
        controller.copy(with: "alt+c")
        expect(NSPasteboard.general.string(forType: .string) == "Dear", "copied a word")
        picture(controller, "3-selected")
        choose("Edit", "Show Clipboard", in: controller)
        expect(Panels.clipboard.isOpen && Panels.clipboard.lines == ["Dear"], "the Clipboard: \(Panels.clipboard.lines)")
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString("from\nelsewhere", forType: .string)
        Panels.clipboard.look()
        expect(Panels.clipboard.lines == ["from", "elsewhere"], "copied elsewhere: \(Panels.clipboard.lines)")
        picture(Panels.clipboard.panel.contentView, "3-clipboard")
        choose("Edit", "Hide Clipboard", in: controller)
        expect(!Panels.clipboard.isOpen, "Hide Clipboard")
        controller.copy(with: "alt+c")
        click(x: first.pieces[0].x + 45, y: first.top + 8, count: 2, in: controller)
        controller.copy(with: "alt+c")
        expect(NSPasteboard.general.string(forType: .string) == "reader", "copied another word")
        click(x: first.pieces[0].x + 4, y: first.top + 8, count: 2, in: controller)
        controller.copy(with: "alt+c")
        let raised = { controller.shown.lines[0].pieces[0].vertical }
        choose("Style", "Superscript", in: controller)
        expect(raised() > 1, "Superscript from the menu: \(raised()) points up")
        expect(controller.format.vertical > 0, "and checked in the menu")
        choose("Style", "No Superscript or Subscript", in: controller)
        expect(raised() == 0, "None puts it back")
        let side = { raised() > 0 ? 1 : raised() < 0 ? -1 : 0 }
        for wanted in [-1, 0] {
            choose("Style", "Subscript", in: controller)
            expect(side() == wanted, "Subscript, and chosen again it puts the text back: \(raised())")
        }
        for (key, wanted) in [("alt+l", -1), ("alt+h", 1), ("alt+h", 0)] {
            controller.act { $0.key(key) }
            expect(side() == wanted && abs(raised()) != 1, "\(key) does what the menu does: \(raised())")
        }

        let copy = folder.appendingPathComponent("letter.txt")
        var saved = false
        document.save(to: copy, ofType: Document.Format.text.rawValue, for: .saveAsOperation) { error in
            self.expect(Self.isCopy(error), "saved as text: \(error?.localizedDescription ?? "")")
            saved = true
        }
        wait { saved }
        let text = (try? String(contentsOf: copy, encoding: .utf8)) ?? ""
        expect(text.hasPrefix("Dear reader,\n"), "the text: \(text.prefix(40))")
        expect(document.fileURL == nil && document.isDocumentEdited, "a copy as text leaves the document unsaved")
        let panel = NSSavePanel()
        expect(document.prepareSavePanel(panel) && panel.accessoryView != nil, "the save panel has the types")

        let file = folder.appendingPathComponent("letter.wn")
        try document.data(ofType: Document.writeNow).write(to: file)
        let again = try Document(contentsOf: file, ofType: Document.writeNow)
        again.makeWindowControllers()
        documents.addDocument(again)
        again.showWindows()
        guard let other = again.windowControllers.first as? DocumentWindowController else { return }
        expect(words(other.shown) == words(controller.shown), "the file opens as it was saved")
        expect(!again.isDocumentEdited, "an opened document has not changed")
        expect(
            other.shown.highlight.count == 1 && other.shown.highlight == controller.shown.highlight,
            "with the word selected that was: \(other.shown.highlight)")
        toStart(other)
        type("X", in: other)
        other.paste()
        expect(other.shown.lines[0].pieces.map(\.text).joined().hasPrefix("X"), "typed at the start")
        expect(words(other.shown)[0].contains("Dear"), "pasted from another document: \(words(other.shown)[0])")

        let old = folder.appendingPathComponent("old letter.wn")
        let edited = document.isDocumentEdited
        saved = false
        let kinds = { (classic: Bool) in Document.types(classic: classic).itemArray.map { $0.isSeparatorItem ? "-" : $0.title } }
        expect(
            kinds(false) == [
                "WriteThen (.wn, opens in WriteNow 4 too)", "RTF", "Word (.docx)", "Text", "Text with line breaks", "-", "MacWrite",
                "WriteNow 2.2",
            ], "the kinds of file: \(kinds(false))")
        expect(kinds(true).first == "WriteNow" && !kinds(true).contains("-"), "and WriteNow's in Classic: \(kinds(true))")
        document.save(to: old, ofType: Document.Format.older.rawValue, for: .saveAsOperation) { error in
            self.expect(Self.isCopy(error), "saved as WriteNow 2.2: \(error?.localizedDescription ?? "")")
            saved = true
        }
        wait { saved }
        expect(document.fileURL != old && document.isDocumentEdited == edited, "which is a copy")
        let renewed = try Document(contentsOf: old, ofType: Document.writeNow)
        renewed.makeWindowControllers()
        expect(
            renewed.fileURL == nil && !renewed.isDocumentEdited && renewed.displayName == "old letter",
            "a WriteNow 2.2 document opens as a new one: \(renewed.displayName ?? "")")
        if let window = renewed.windowControllers.first as? DocumentWindowController {
            // The table's cells are paragraphs now: the format has no tables.
            let text = { (c: DocumentWindowController) in
                c.session.text(lineBreaks: false).split(whereSeparator: \.isWhitespace).map(String.init)
            }
            expect(text(window) == text(controller), "with the same words: \(text(window))")
        }

        try asksFirst()
        try columns()
        try joinedCells()
        try bands()
        try dimmed()
        try richText(document, controller)
        try word(document, controller)
        try macWrite()
        goingBack(again, other, file)
        try whereItWas(folder.appendingPathComponent("long.wn"))
        try startingWith(other)

        let question = TextFile.askLineBreaks
        TextFile.askLineBreaks = { _, _ in false }
        let opened = try Document(contentsOf: copy, ofType: Document.Format.text.rawValue)
        TextFile.askLineBreaks = question
        opened.makeWindowControllers()
        expect(
            opened.fileURL == nil && opened.fileType == Document.writeNow && opened.displayName == "letter",
            "a text file opens as a new document: \(opened.displayName ?? "")")
        try ofAnotherProgram()
        dates()
        lineEnds()
        let named = folder.appendingPathComponent("letter from text.wn")
        saved = false
        opened.save(to: named, ofType: Document.writeNow, for: .saveOperation) { error in
            self.expect(error == nil, "which can be saved: \(error?.localizedDescription ?? "")")
            saved = true
        }
        let end = Date(timeIntervalSinceNow: 10)
        while !saved, Date() < end { RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.05)) }
        expect(FileManager.default.fileExists(atPath: named.path), "and is there: \(opened.displayName ?? "")")
        opened.close()

        dialogs(controller)
        newVersions(controller)
        try guide(controller)
        classic(controller)
        looks(controller)
        inDutch(controller)
        for look in [false, true] {
            Look.isClassic = look
            try withoutMouse()
        }
        fromOutside()
        colours()
        inTheDark(controller)
        try windows(controller)
        try preferences()
        try symbols()
        try justified()
        try longText()
        try leaders()
        try clusters()
        try textInPictures()
        try placesOnPaper()
        linesOfCells()
        try newYork()
        try fractionalWidths()
        try zoom()
        try opening()
        try typingDown()
        try toolsByThePage()
        try heldDrag()
        try paragraphSpace()
        for look in [true, false] {
            Look.isClassic = look
            try dropping()
            try pointerMenu()
            try textInput()
            try manySteps()
            try madeOfAFile()
        }
        try merging()
        try recovering()
        try firstDay()
        try firstWeeks()
        controller.comeToFront()

        let pdf = folder.appendingPathComponent("letter.pdf")
        let settings: [NSPrintInfo.AttributeKey: Any] = [.jobDisposition: NSPrintInfo.JobDisposition.save, .jobSavingURL: pdf]
        let operation = try document.printOperation(withSettings: settings)
        (operation.showsPrintPanel, operation.showsProgressPanel) = (false, false)
        expect(operation.run(), "printed")
        expect(FileManager.default.fileExists(atPath: pdf.path), "a PDF")
        try menus(controller)
        try windowsOfTheMac()
    }

    /// The sheets and the panels, each opened from its menu item, with a picture.
    private func dialogs(_ controller: DocumentWindowController) {
        controller.comeToFront()
        let kept = Kept.preferences
        Kept.preferences = Preferences(straightQuotes: true, centimetres: true)
        expect(controller.format.ruler.ticks == 5, "a ruler in centimetres")
        picture(controller, "4-centimetres")
        Kept.preferences = kept
        expect(controller.format.ruler.ticks == (kept.centimetres ? 5 : 8), "and as it was")
        controller.act { $0.key("Left") }
        controller.act { $0.setColour(Colour(red: 0xaaaa, green: 0, blue: 0)) }
        let swatches = Swatches(controller.session.palette())
        expect(swatches.told.name == "Dark Red", "the palette shows the colour there is: \(swatches.told.name)")
        swatches.point(at: NSPoint(x: swatches.place(11).midX, y: swatches.place(11).midY))
        expect(swatches.told.name == "Red", "and the one under the pointer: \(swatches.told.name)")
        swatches.point(at: nil)
        expect(swatches.told.name == "Dark Red", "while it is there")
        controller.act { $0.key("alt+z") }
        sheets(controller, "4-sheet")

        choose("Edit", "Find/Replace…", in: controller)
        expect(Panels.find.isOpen, "the Find/Replace window")
        Panels.find.fill("reader", "friend", .replaceAll)
        expect(words(controller.shown).first?.hasPrefix("Dear friend") == true, "replaced: \(words(controller.shown)[0])")
        picture(Panels.find.panel.contentView, "5-find")
        expect(controller.shown.alert != nil, "says how many: \(controller.shown.alert ?? "")")
        if let sheet = sheet(on: controller.window) {
            picture(sheet.contentView, "5-alert")
            end(sheet, .alertFirstButtonReturn)
        }
        expect(controller.shown.alert == nil, "the alert has been answered")
        pasteSigns()

        controller.act { $0.key("Home") }
        choose("Edit", "Check Spelling…", in: controller)
        expect(Panels.spelling.isOpen, "the Check Spelling window")
        Panels.spelling.run(.check)
        let spelling = controller.session.spellingState
        expect(!spelling.guesses.isEmpty || spelling.message?.isEmpty == false, "a word checked: \(spelling)")
        ownWords(controller)
        picture(Panels.spelling.panel.contentView, "5-spelling")
        Panels.spelling.removeWords()
        expect(WordLists.name == nil, "Remove takes it away")
        checkInDutch(controller)
        withoutADocument(beside: controller)
        controller.comeToFront()
        Panels.spelling.panel.close()

        cancelStyles(controller)
        controller.act { $0.newParagraphStyle() }
        expect(Panels.style.isOpen, "the Paragraph Style dialog")
        choose("Style", "Italic", in: controller)
        controller.act { $0.nameStyle("Quotation") }
        controller.act { $0.chooseInStyle(key: 0xe5) }
        picture(Panels.style.panel.contentView, "6-style")
        controller.act { $0.key("Return") }
        expect(!Panels.style.isOpen, "the style is defined")
        expect(controller.session.styles.paragraph.contains { $0.name == "Quotation" }, "and in the list")
        let bar = controller.styleBar
        wait { !bar.isHidden }
        wait()
        expect(!bar.isHidden && bar.titles == ["Quotation", "No Character Style"], "and at the bottom of the window: \(bar.titles)")
        picture(controller, "6-style-bar")
        choose("Custom", "Edit/Delete Style…", in: controller)
        expect(Panels.style.isOpen, "the list of styles")
        picture(Panels.style.panel.contentView, "6-styles")
        controller.act { $0.styleList(.cancel) }
        // Another base for a style that is there: any but itself.
        let quotation = controller.session.styles.paragraph.first { $0.name == "Quotation" }?.number ?? 0
        controller.act { $0.openStyle(quotation) }
        let bases = Panels.style.bases
        expect(bases.contains { $0.hasSuffix("Header Style") } && !bases.contains("Quotation"), "its bases: \(bases)")
        controller.act { $0.chooseInStyle(base: 1) }
        expect(controller.session.styles.dialog?.based_on == 1, "it can be based on Body Style")
        picture(Panels.style.panel.contentView, "6-style-base")
        controller.act { $0.key("alt+period") }
        styleKeys(controller)
        undoElsewhere(controller)
        steps(controller)

        controller.act { $0.insertTable(format: 1, columns: 2, rows: 2) }
        expect(Panels.table.isOpen, "the table palette")
        picture(Panels.table.panel.contentView, "7-palette")
        controller.act { $0.key("alt+z") }

        choose("File", "Print Preview", in: controller)
        wait()
        picture(Preview.content, "8-preview")
        preview(controller)
    }

    /// The styles' dialogs have no box to close them, but Escape, ⌘. and ⌘W are their Cancel, in Modern as well, where
    /// ⌘. is Superscript's in the text.
    private func cancelStyles(_ controller: DocumentWindowController) {
        let before = controller.session.styles.paragraph.count
        let dialogs: [(String, (Session) -> Void)] = [
            ("Paragraph Style", { $0.newParagraphStyle() }), ("Character Style", { $0.newCharacterStyle() }),
            ("Edit/Delete Style", { $0.openStyleList() }),
        ]
        let panel = Panels.style.panel
        for (name, open) in dialogs {
            controller.act(open)
            expect(Panels.style.isOpen, "\(name) opens")
            // A name's field takes the keyboard anywhere, AppKit's list only in the window in front: where nobody sits
            // there is none.
            let (has, isList) = (panel.firstResponder, controller.session.styles.list != nil)
            let isRight = isList ? has is NSTableView || !panel.isKeyWindow : has is NSText
            expect(isRight, "\(name) has the keyboard: \(has?.className ?? "none")")
            key("Escape", in: panel)
            expect(!Panels.style.isOpen, "\(name): Escape cancels it")
            for sign in [".", "w"] {
                controller.act(open)
                expect(Panels.style.isOpen, "\(name) opens again")
                expect(panel.performKeyEquivalent(with: event(sign, nil, .command, in: panel)), "\(name): ⌘\(sign) is taken")
                expect(!Panels.style.isOpen, "\(name): and cancels it")
            }
        }
        expect(controller.session.styles.paragraph.count == before, "and no style is made")
        expect(controller.window?.isVisible == true, "and the document stays")
    }

    private func sheets(_ controller: DocumentWindowController, _ name: String) {
        let sheets = [
            ("File", "Page Setup…"), ("File", "WriteThen Preferences…"), ("Edit", "Count…"),
            ("Format", "Insert Date/Time…"), ("Format", "Insert Horizontal Line…"), ("Size", "Other…"), ("Style", "Color…"),
        ]
        for (n, (menu, title)) in sheets.enumerated() {
            choose(menu, title, in: controller)
            guard let sheet = sheet(on: controller.window) else {
                expect(false, "\(title) opens a sheet")
                continue
            }
            picture(sheet.contentView, "\(name)\(n + 1)")
            end(sheet, NSApplication.ModalResponse(0))
        }
    }

    /// Look & Feel ▸ Classic in all that is open, and Modern again as it was.
    private func classic(_ controller: DocumentWindowController) {
        let (kept, inFront) = (Kept.classic, Look.isInFront)
        // No window comes to the front where nobody sits.
        Look.isInFront = { _ in true }
        defer { Look.isInFront = inFront }
        let whole = { (window: NSWindow?) in window?.contentView?.superview }
        let look = {
            controller.window?.makeKeyAndOrderFront(nil)
            let line = controller.shown.lines[0]
            self.click(x: line.pieces[0].x + 4, y: line.top + 8, count: 2, in: controller)
            self.wait()
            controller.act { _ in }
        }
        Panels.find.open()
        look()
        let before = pixels(controller.window?.contentView)
        let text = words(controller.shown)
        Look.isClassic = true
        look()
        expect(words(controller.shown) == text, "Classic has the same lines")
        expect(Panels.find.isOpen, "and the panel is still open")
        picture(whole(controller.window), "classic-1-letter")
        shot(controller.window, "classic-shot-letter")
        shot(Panels.find.panel, "classic-shot-find")
        pasteSigns()
        scrollBar(controller)
        fields()
        controller.act { $0.key("Left") }
        choose("Format", "Insert New Header", in: controller)
        picture(whole(controller.window), "classic-1-header")
        controller.act { $0.key("alt+z") }
        choose("View", "Document View", in: controller)
        sheets(controller, "classic-2-sheet")
        choose("File", "Save As Default Document…", in: controller)
        if let sheet = sheet(on: controller.window) {
            picture(sheet.contentView, "classic-2-question")
            shot(sheet, "classic-shot-question")
            end(sheet, NSApplication.ModalResponse(1))
        } else {
            expect(false, "a question in Classic")
        }

        picture(whole(Panels.find.panel), "classic-3-find")
        Panels.find.panel.close()
        choose("Edit", "Show Clipboard", in: controller)
        picture(whole(Panels.clipboard.panel), "classic-3-clipboard")
        choose("Edit", "Hide Clipboard", in: controller)
        choose("Edit", "Check Spelling…", in: controller)
        Panels.spelling.run(.check)
        picture(whole(Panels.spelling.panel), "classic-3-spelling")
        checkInDutch(controller)
        Panels.spelling.panel.close()
        controller.act { $0.newParagraphStyle() }
        picture(whole(Panels.style.panel), "classic-3-style")
        controller.act { $0.key("alt+period") }
        choose("Custom", "Edit/Delete Style…", in: controller)
        wait()
        picture(whole(Panels.style.panel), "classic-3-styles")
        controller.act { $0.styleList(.cancel) }
        controller.act { $0.insertTable(format: 1, columns: 2, rows: 2) }
        expect(Panels.table.isOpen, "the table palette in Classic")
        picture(whole(Panels.table.panel), "classic-3-palette")
        controller.act { $0.key("alt+z") }

        choose("File", "Print Preview", in: controller)
        wait()
        picture(Preview.content?.superview, "classic-4-preview")
        shot(Preview.content?.window, "classic-shot-preview")
        if let sheets = Preview.sheets {
            (sheets.view, sheets.facing) = (.many, true)
            sheets.lay()
            picture(Preview.content?.superview, "classic-4-spreads")
        }
        Look.isClassic = false
        wait()
        picture(Preview.content, "classic-5-modern-preview")
        Preview.end()
        Panels.find.open()
        look()
        expect(pixels(controller.window?.contentView) == before, "Modern is as it was")
        picture(controller, "classic-5-modern")
        Panels.find.panel.close()
        expect(Kept.classic == kept, "the setting itself has not been touched")
    }

    /// Classic's scroll bar moves the window by itself: its arrows, the box and the room beside that.
    private func scrollBar(_ controller: DocumentWindowController) {
        guard let bar = controller.page.enclosingScrollView?.verticalScroller else { return }
        /// The mouse button goes down at the first place, and up at the last.
        func press(_ places: Double...) {
            let event = { (kind: NSEvent.EventType, y: Double) in
                NSEvent.mouseEvent(
                    with: kind, location: bar.convert(NSPoint(x: 8, y: y), to: nil), modifierFlags: [], timestamp: 0,
                    windowNumber: bar.window?.windowNumber ?? 0, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
            }
            for y in places.dropFirst() { NSApp.postEvent(event(.leftMouseDragged, y), atStart: false) }
            NSApp.postEvent(event(.leftMouseUp, places.last!), atStart: false)
            bar.mouseDown(with: event(.leftMouseDown, places[0]))
        }
        let (start, end) = (controller.top, Double(bar.bounds.height))
        controller.scroll(to: 0)
        press(end - 8)
        expect(controller.top == 10, "an arrow: \(controller.top)")
        press(8)
        expect(controller.top == 0, "and back: \(controller.top)")
        press(24, end * 2)
        let window = controller.page.enclosingScrollView?.contentView.bounds.height ?? 0
        let most = Double(controller.page.frame.height - window)
        expect(most > 0 && abs(controller.top - most) < 1, "the box, to the end of \(most): \(controller.top)")
        press(18)
        expect(controller.top < most, "the room above it: \(controller.top)")
        controller.scroll(to: start)
    }

    /// The words in a field of Classic stay where they are when it gets the keyboard.
    private func fields() {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 200, height: 60), styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        for alignment in [NSTextAlignment.left, .right] {
            let field = Look.field("Ag 12")
            field.alignment = alignment
            field.frame = NSRect(x: 20, y: 20, width: 100, height: 22)
            window.contentView?.addSubview(field)
            let before = ink(field)
            window.makeFirstResponder(field)
            let editor = field.currentEditor() as? NSTextView
            expect(editor?.selectedTextAttributes[.backgroundColor] as? NSColor == .black, "a black selection")
            editor?.selectedRange = NSRange(location: 0, length: 0)
            editor?.insertionPointColor = .white
            expect(before.contains(true) && ink(field) == before, "the words of a field stay: \(alignment.rawValue)")
            field.removeFromSuperview()
        }
    }

    /// Where a view is dark, without its edge: a field's frame is thicker while it is typed in.
    private func ink(_ view: NSView) -> [Bool] {
        guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { return [] }
        view.cacheDisplay(in: view.bounds, to: image)
        let edge = 2 * image.pixelsHigh / Int(view.bounds.height)
        return (edge..<image.pixelsHigh - edge).flatMap { y in
            (edge..<image.pixelsWide - edge).map { x in
                (image.colorAt(x: x, y: y)?.usingColorSpace(.deviceGray)?.whiteComponent ?? 1) < 0.5
            }
        }
    }

    /// A window as the screen has it, where the system lets a program take that.
    func shot(_ window: NSWindow?, _ name: String) {
        guard let window else { return }
        let file = folder.appendingPathComponent("\(name).png").path
        let take = try? Process.run(
            URL(fileURLWithPath: "/usr/sbin/screencapture"), arguments: ["-x", "-o", "-l\(window.windowNumber)", file])
        wait { take?.isRunning != true }
    }

    /// The screen with a menu open, which holds everything up until it closes.
    private func opened(_ menu: NSMenu?, _ name: String) {
        guard let menu else { return expect(false, "a menu for \(name)") }
        let file = folder.appendingPathComponent("\(name).png").path
        let timer = Timer(timeInterval: 1, repeats: false) { _ in
            let take = try? Process.run(URL(fileURLWithPath: "/usr/sbin/screencapture"), arguments: ["-x", file])
            take?.waitUntilExit()
            menu.cancelTracking()
        }
        RunLoop.main.add(timer, forMode: .common)
        menu.popUp(positioning: nil, at: NSPoint(x: 60, y: (NSScreen.main?.frame.height ?? 700) - 60), in: nil)
    }

    /// What a view shows, to compare.
    private func pixels(_ view: NSView?) -> Data? {
        guard let view, let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { return nil }
        view.layoutSubtreeIfNeeded()
        view.cacheDisplay(in: view.bounds, to: image)
        return image.tiffRepresentation
    }

    /// The pop-up with the languages in Check Spelling: the words are looked up in the list of the one chosen.
    private func checkInDutch(_ controller: DocumentWindowController) {
        toStart(controller)
        type("Those fiets wiell ", in: controller)
        let word = {
            controller.act { $0.key("alt+c") }
            return controller.session.clipboardText ?? ""
        }
        let check = {
            self.toStart(controller)
            Panels.spelling.run(.check)
            return word()
        }
        guard let popUp = Panels.spelling.panel.contentView.flatMap({ find(NSPopUpButton.self, in: $0) }) else {
            return expect(false, "a pop-up with the languages")
        }
        let choose = { (name: String) in
            popUp.selectItem(withTitle: name)
            popUp.sendAction(popUp.action, to: popUp.target)
        }
        expect(popUp.itemTitles == ["Automatic", "English", "Nederlands"], "the languages: \(popUp.itemTitles)")
        expect(popUp.titleOfSelectedItem == "Automatic", "nothing is chosen: \(popUp.titleOfSelectedItem ?? "")")
        choose("English")
        expect(check() == "fiets", "a Dutch word is not in the English list: \(word())")
        choose("Nederlands")
        let state = controller.session.spellingState
        expect(word() == "fiets" && state.guesses.first == "fiets" && state.dimmed == 1, "it is in the Dutch one: \(state)")
        expect(WordLists.chosen == "nl" && popUp.titleOfSelectedItem == "Nederlands", "which is kept: \(WordLists.chosen ?? "")")
        expect(check() == "Those", "an English word is not: \(word())")
        Panels.spelling.run(.check)
        expect(word() == "wiell" && controller.session.spellingState.guesses.contains("wiel"), "guesses in Dutch: \(controller.session.spellingState)")
        let content = Panels.spelling.panel.contentView
        picture(Look.isClassic ? content?.superview : content, Look.isClassic ? "classic-3-dutch" : "5-dutch")
        choose("English")
        expect(check() == "fiets", "English again: \(word())")
        toStart(controller)
        for _ in "Those fiets wiell " { controller.act { $0.key("Delete") } }
        choose("Automatic")
        eachInItsLanguage(controller, check: check)
    }

    /// The words in Check Spelling go with the document that they were for; what is learned there counts in the others.
    private func withoutADocument(beside other: DocumentWindowController) {
        let document = Document()
        document.makeWindowControllers()
        document.showWindows()
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        controller.comeToFront()
        type("A lettr ", in: controller)
        toStart(controller)
        Panels.spelling.run(.check)
        func buttons(in view: NSView?) -> [String] {
            (view as? NSButton).map { [$0.title] } ?? (view?.subviews ?? []).flatMap { buttons(in: $0) }
        }
        let guess = controller.session.spellingState.guesses.last ?? ""
        let titles = { buttons(in: Panels.spelling.panel.contentView) }
        expect(!guess.isEmpty && titles().contains(guess), "Check Spelling has a guess: \(guess) in \(titles())")
        Panels.spelling.run(.learn)
        expect(other.session.learnedWords.contains("lettr"), "the other document knows it too: \(other.session.learnedWords)")
        Panels.spelling.run(.forget)
        expect(!other.session.learnedWords.contains("lettr"), "and has forgotten it: \(other.session.learnedWords)")
        Panels.spelling.run(.check)
        document.close()
        expect(Panels.spelling.isOpen && !titles().contains(guess), "and without the document none: \(titles())")
    }

    /// Without a choice a paragraph is checked in the language that it is in, also one written while the window is open.
    private func eachInItsLanguage(_ controller: DocumentWindowController, check: () -> String) {
        let texts = ["The rain came down and the wind was colld.", "De regen kwam naar beneden en de wind was kouwd."]
        toStart(controller)
        for text in texts {
            type(text, in: controller)
            controller.act { $0.key("Return") }
        }
        expect(check() == "colld", "a wrong word in the English one")
        expect(controller.session.spellingState.guesses.contains("cold"), "with English guesses: \(controller.session.spellingState)")
        Panels.spelling.run(.check)
        expect(controller.session.spellingState.guesses.contains("koud"), "and in the Dutch one: \(controller.session.spellingState)")
        toStart(controller)
        for _ in texts.joined() + "12" { controller.act { $0.key("Delete") } }
    }

    /// Load… in Check Spelling: a list of the user's beside those of the languages.
    private func ownWords(_ controller: DocumentWindowController) {
        toStart(controller)
        type("Zork ", in: controller)
        let unknown = {
            NSPasteboard.general.clearContents()
            self.toStart(controller)
            Panels.spelling.run(.check)
            controller.copy(with: "alt+c")
            return NSPasteboard.general.string(forType: .string) ?? ""
        }
        expect(unknown() == "Zork", "a word that is not in the list")
        let list = folder.appendingPathComponent("words.txt")
        try? "zork\r\nfiets\r\n".write(to: list, atomically: true, encoding: .utf8)
        Panels.spelling.loadWords(list)
        expect(WordLists.name == "words.txt", "a list of the user's: \(WordLists.name ?? "none")")
        expect(unknown() != "Zork", "which has it: \(unknown())")
        toStart(controller)
        for _ in "Zork " { controller.act { $0.key("Delete") } }
    }

    /// Clean Up Windows… and Send Window Behind, with one more document.
    private func windows(_ controller: DocumentWindowController) throws {
        controller.window?.makeKeyAndOrderFront(nil)
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let front = document.windowControllers.first as? DocumentWindowController, let window = front.window else { return }
        window.makeKeyAndOrderFront(nil)
        wait { Windows.all.first === window }
        let before = Windows.all
        expect(before.count > 1 && before.first === window, "the new window is in front of \(before.count - 1) others")
        choose("Window", "Send Window Behind", in: front)
        wait { Windows.all.last === window }
        expect(Windows.all.last === window && Windows.all.first === before[1], "Send Window Behind")
        window.makeKeyAndOrderFront(nil)
        for (classic, name) in [(true, "classic-2-windows"), (false, "9-windows")] {
            Look.isClassic = classic
            choose("Window", "Clean Up Windows…", in: front)
            wait { window.attachedSheet != nil }
            wait()
            picture(window.attachedSheet?.contentView, name)
            guard classic, let sheet = window.attachedSheet else { continue }
            window.endSheet(sheet, returnCode: NSApplication.ModalResponse(0))
            wait { window.attachedSheet == nil }
        }
        func press(_ name: String, in view: NSView?) {
            for view in view?.subviews ?? [] {
                if let button = view as? NSButton, button.toolTip == name { button.performClick(nil) } else { press(name, in: view) }
            }
        }
        press("Beside each other", in: window.attachedSheet?.contentView)
        wait { window.attachedSheet == nil }
        wait()
        let frames = Windows.all.map(\.frame)
        expect(Windows.all.first === window && frames.count == before.count, "the same window is in front")
        expect(frames[0].maxX <= frames[1].minX && frames[0].width == frames[1].width, "beside each other: \(frames.prefix(2))")
        document.close()
    }

    /// The signs of the Symbol font and of Zapf Dingbats.
    private func symbols() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        for (font, text) in [("Symbol", "Symbol: a ≥ b, fj"), ("Zapf Dingbats", " 4 ln")] {
            controller.act { $0.setFont(font) }
            type(text, in: controller)
        }
        wait()
        let shown = words(controller.session.view).joined()
        expect(shown == "Σψμβολ: α ≥ β, \u{3d5}\u{3c6} ✔ ●■", "Symbol and Zapf Dingbats: \(shown)")
        let widths = ["Symbol", "Zapf Dingbats"].map { Fonts.shared.width(of: $0 == "Symbol" ? "α" : "✔", in: FontKey(name: $0, size: 12, style: [])) }
        expect(widths.allSatisfy { $0 > 3 && $0 < 14 }, "their widths: \(widths)")
        picture(controller, "9-symbols")
        document.close()
    }

    /// A MacWrite document made here (spec/macwrite.md): opened, put in, its styles taken over, and saved
    /// as MacWrite.
    private func macWrite() throws {
        func words(_ numbers: Int...) -> Data {
            Data(numbers.flatMap { [UInt8(truncatingIfNeeded: $0 >> 8), UInt8(truncatingIfNeeded: $0)] })
        }
        /// A paragraph's height and what the file has of it: a text in runs of a style and a font.
        func text(_ runs: (letters: String, style: Int, font: Int)...) -> (Int, Data) {
            let letters = Data(runs.map(\.letters).joined().utf8)
            var formats = Data()
            var at = 0
            for run in runs {
                formats += words(at, 14 << 8 | run.style, run.font)
                at += run.letters.utf8.count
            }
            var body = words(letters.count)
            body += letters
            body += Data(count: letters.count % 2)
            body += words(formats.count)
            return (16, body + formats)
        }
        let ruler = (0, words(80, 480, 0, 0, 80) + Data(count: 24))
        let empty = [ruler, text(("", 0, 3))]
        let main = [ruler, text(("Dear ", 0, 3), ("Ann", 1, 20), (",\r", 0, 3)), text(("hello", 0, 3))]
        var file = words(6, main.count, 2, 2, 0, 255, 255 << 8, 0, 1) + Data(count: 22)
        file += words(3, 0, 72, 80, 0, 0, 752, 640, -36, -20, 756, 660) + Data(count: 96 + 3 * 46)
        for (place, paragraphs) in [(160, empty), (206, empty), (252, main)] {
            var entries = Data()
            for (height, body) in paragraphs {
                entries += words(height, 0, 0, 0, 0, file.count, body.count, 0)
                file += body
            }
            file.replaceSubrange(place + 14..<place + 16, with: words(file.count))
            file.replaceSubrange(place + 24..<place + 36, with: words(-14, 0, -14, 0, -14, 0))
            file += entries
        }
        let url = folder.appendingPathComponent("macwrite letter")
        try file.write(to: url)
        let document = try Document(contentsOf: url, ofType: "public.data")
        document.makeWindowControllers()
        expect(
            document.fileURL == nil && document.fileType == Document.writeNow && !document.isDocumentEdited
                && document.displayName == "macwrite letter",
            "a MacWrite document opens as a new one: \(document.displayName ?? "")")
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        document.showWindows()
        let shown = { controller.shown.lines.map { $0.pieces.map(\.text).joined() } }
        expect(shown() == ["Dear Ann,", "hello"], "with its text: \(shown())")
        let bold = controller.shown.lines.flatMap(\.pieces).filter { $0.style == .bold }
        expect(bold.map(\.text) == ["Ann"] && bold[0].font == "Times" && bold[0].size == 14, "and its looks: \(bold)")
        picture(controller, "3-macwrite")
        controller.act { $0.key("alt+a") }
        var done = [false, false]
        controller.act { done = [$0.insert(file: file), $0.importStyles(from: file)] }
        expect(done == [true, true] && shown() == ["Dear Ann,", "hello"], "put in the place of itself: \(shown())")
        expect((try? Data(contentsOf: url)) == file, "the file is as it was")
        let copy = folder.appendingPathComponent("macwrite copy.mw")
        var saved = false
        document.save(to: copy, ofType: Document.Format.macWrite.rawValue, for: .saveAsOperation) { error in
            self.expect(Self.isCopy(error), "saved as MacWrite: \(error?.localizedDescription ?? "")")
            saved = true
        }
        wait { saved }
        expect(document.fileURL == nil && document.isDocumentEdited, "which is a copy")
        let attributes = try FileManager.default.attributesOfItem(atPath: copy.path)
        let codes = [FileAttributeKey.hfsTypeCode, .hfsCreatorCode].map { (attributes[$0] as? NSNumber)?.uint32Value }
        expect(codes == [0x574f_5244, 0x4d41_4341], "of the type WORD and the creator MACA: \(codes)")
        let again = try Document(contentsOf: copy, ofType: "public.data")
        again.makeWindowControllers()
        expect(again.displayName == "macwrite copy", "it opens as a new document: \(again.displayName ?? "")")
        if let window = again.windowControllers.first as? DocumentWindowController {
            let pieces = window.shown.lines.flatMap(\.pieces)
            expect(
                pieces.map(\.text).joined() == "Dear Ann,hello"
                    && pieces.filter { $0.style == .bold && $0.font == "Times" && $0.size == 14 }.map(\.text) == ["Ann"],
                "with its text and its looks: \(pieces)")
        }
        try saysWhatIsLost(document, controller)
        document.close()
    }

    /// A copy with question marks for what MacWrite does not have, and one that is too long for it.
    private func saysWhatIsLost(_ document: Document, _ controller: DocumentWindowController) throws {
        guard let window = controller.window else { return }
        expect(window.attachedSheet == nil, "nothing is said of a copy that has everything")
        controller.act { $0.type("→ 👍🏽 ") }
        let copy = folder.appendingPathComponent("macwrite lost.mw")
        document.save(to: copy, ofType: Document.Format.macWrite.rawValue, for: .saveAsOperation) { error in
            self.expect(Self.isCopy(error), "saved with question marks: \(error?.localizedDescription ?? "")")
        }
        wait { window.attachedSheet != nil }
        let said =
            "2 characters that MacWrite does not have became question marks in the copy. The document itself has not changed."
        expect(document.session.saidOfCopy == said, "it says so: \(document.session.saidOfCopy ?? "")")
        if let sheet = window.attachedSheet {
            picture(sheet.contentView, "3-macwrite-lost")
            end(sheet, .alertFirstButtonReturn)
        }
        expect(window.attachedSheet == nil, "once")
        expect(try Data(contentsOf: copy).range(of: Data("? ? ".utf8)) != nil, "the question marks are there")
        controller.act { $0.type(String(repeating: "\r", count: 4100)) }
        do {
            _ = try document.data(ofType: Document.Format.macWrite.rawValue)
            expect(false, "a document of 4100 paragraphs is too long")
        } catch {
            expect(
                error.localizedDescription.hasPrefix("This document is too long for MacWrite"),
                "a document that is too long: \(error.localizedDescription)")
        }
    }

    /// The Find/Replace panel's fields write a pasted tab, return and ^ with signs (spec/find.md).
    private func pasteSigns() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString("a\tb\nc^", forType: .string)
        let pasted = Panels.find.paste()
        expect(pasted == "a^Tb^Rc^^", "a tab and a return pasted into a field: \(pasted)")
    }

    /// The letter as an RTF file and back, and RTF of another program, with a picture, pasted.
    private func richText(_ letter: Document, _ written: DocumentWindowController) throws {
        let words = { (c: DocumentWindowController) in
            c.session.text(lineBreaks: false).split(whereSeparator: \.isWhitespace).map(String.init)
        }
        let file = folder.appendingPathComponent("letter.rtf")
        let bytes = try letter.data(ofType: Document.Format.rtf.rawValue)
        try bytes.write(to: file)
        let document = try Document(contentsOf: file, ofType: Document.Format.rtf.rawValue)
        document.makeWindowControllers()
        expect(
            document.fileURL == nil && document.fileType == Document.writeNow && !document.isDocumentEdited
                && document.displayName == "letter",
            "an RTF file opens as a new document: \(document.displayName ?? "")")
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        document.showWindows()
        expect(words(controller) == words(written), "with the same words: \(words(controller))")
        let bold = controller.shown.lines.flatMap(\.pieces).filter { $0.style == .bold }.map(\.text)
        expect(bold.contains("WriteThen"), "and their looks: \(bold)")
        picture(controller, "3-rtf")

        let image = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: 40, pixelsHigh: 20, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
            isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
        let hex = (image?.representation(using: .png, properties: [:]) ?? Data()).map { String(format: "%02x", $0) }.joined()
        let copied = """
            {\\rtf1\\ansi\\ansicpg1252{\\fonttbl{\\f0\\fswiss Helvetica;}}\\f0\\fs28 plain {\\b caf\\'e9}\
            {\\pict\\pngblip\\picwgoal800\\pichgoal400 \(hex)}}
            """
        let board = NSPasteboard.general
        board.clearContents()
        board.setData(Data(copied.utf8), forType: .rtf)
        board.setString("plain café", forType: .string)
        toStart(controller)
        controller.paste()
        let pieces = controller.shown.lines[0].pieces
        expect(
            pieces.prefix(2).map(\.text) == ["plain ", "café"] && pieces[0].font == "Helvetica" && pieces[1].style == .bold,
            "pasted with its formats: \(pieces.map(\.text))")
        let frames = pieces.compactMap(\.graphic?.frame)
        expect(
            frames.count == 1 && frames[0][3] - frames[0][1] == 40 && frames[0][2] - frames[0][0] == 20,
            "and its picture: \(frames)")
        expect((try? Data(contentsOf: file)) == bytes, "the RTF file is as it was")
        document.close()
        written.comeToFront()
    }

    /// What is made of a file of another kind has nothing to save before something is changed in it, but in Classic.
    private func madeOfAFile() throws {
        let document = try Document(contentsOf: folder.appendingPathComponent("letter.rtf"), ofType: Document.Format.rtf.rawValue)
        document.makeWindowControllers()
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        let classic = Look.isClassic
        expect(
            document.displayName == (classic ? "letter (WN4)" : "letter") && document.isDocumentEdited == classic,
            "made of an RTF file: \(document.displayName ?? ""), changed: \(document.isDocumentEdited)")
        document.showWindows()
        type("x", in: controller)
        expect(
            document.isDocumentEdited && controller.session.revertItem == (classic ? .saved : .none),
            "changed, and was never saved: \(controller.session.revertItem)")
        document.close()
    }

    /// The letter as a document of Word and back, beside what macOS reads and writes of these, and what is told of one
    /// that is not there as a whole.
    private func word(_ letter: Document, _ written: DocumentWindowController) throws {
        let kind = Document.Format.word.rawValue
        let words = { (text: String) in text.split(whereSeparator: \.isWhitespace).map(String.init) }
        let text = { (c: DocumentWindowController) in words(c.session.text(lineBreaks: false)) }
        let file = folder.appendingPathComponent("letter.docx")
        // The letter does not go on in it: see `goesOnForWord`.
        try letter.data(ofType: kind).write(to: file)
        let bytes = try Data(contentsOf: file)
        let options: [NSAttributedString.DocumentReadingOptionKey: Any] = [.documentType: NSAttributedString.DocumentType.officeOpenXML]
        let seen = try NSAttributedString(data: bytes, options: options, documentAttributes: nil)
        let missing = Set(text(written)).subtracting(words(seen.string))
        expect(missing.isEmpty, "macOS reads all of its words: \(missing)")

        let document = try Document(contentsOf: file, ofType: kind)
        document.makeWindowControllers()
        expect(
            document.fileURL == file && document.fileType == kind && !document.isDocumentEdited,
            "a document of Word opens as what it is: \(document.displayName ?? ""), \(document.fileType ?? "")")
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        document.showWindows()
        expect(text(controller) == text(written), "with the same words: \(text(controller))")
        let bold = controller.shown.lines.flatMap(\.pieces).filter { $0.style == .bold }.map(\.text)
        expect(bold.contains("WriteThen"), "and their looks: \(bold)")
        picture(controller, "3-word")

        let plain = NSMutableAttributedString(string: "By macOS, ", attributes: [.font: NSFont(name: "Helvetica", size: 14)!])
        plain.append(NSAttributedString(string: "café", attributes: [.font: NSFont(name: "Helvetica-Bold", size: 14)!]))
        let all = NSRange(location: 0, length: plain.length)
        let theirs = folder.appendingPathComponent("macos.docx")
        try plain.data(from: all, documentAttributes: [.documentType: NSAttributedString.DocumentType.officeOpenXML]).write(to: theirs)
        toStart(controller)
        controller.insert(theirs)
        let pieces = controller.shown.lines[0].pieces
        expect(
            pieces.prefix(2).map(\.text) == ["By macOS, ", "café"] && pieces[0].font == "Helvetica" && pieces[1].style == .bold,
            "one that macOS wrote, put in: \(pieces.map(\.text))")
        expect(controller.window?.attachedSheet == nil, "nothing is told of it")

        controller.insert(try commented())
        wait { controller.window?.attachedSheet != nil }
        let told = "WriteThen left out 1 comment and the text that was marked as deleted."
        if let window = controller.window, let sheet = window.attachedSheet {
            let said = sheet.contentView.map(texts) ?? []
            expect(said.contains(told), "what is left out is told: \(said)")
            picture(sheet.contentView, "3-word-told")
            window.endSheet(sheet, returnCode: .alertFirstButtonReturn)
            wait { window.attachedSheet == nil }
        } else {
            expect(false, "what is left out is told")
        }
        expect((try? Data(contentsOf: file)) == bytes, "the file is as it was")
        document.close()
        written.comeToFront()
    }

    /// The labels in a view.
    func texts(_ view: NSView) -> [String] {
        ((view as? NSTextField).map { [$0.stringValue] } ?? []) + view.subviews.flatMap(texts)
    }

    /// A document of Word with a comment and a word that was taken out.
    func commented(_ name: String = "commented") throws -> URL {
        let parts = folder.appendingPathComponent("word parts")
        try FileManager.default.createDirectory(at: parts.appendingPathComponent("word"), withIntermediateDirectories: true)
        let text = """
            <w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p>\
            <w:r><w:t>Kept</w:t><w:commentReference w:id="0"/></w:r>\
            <w:del w:id="1" w:author="Ann"><w:r><w:delText>gone</w:delText></w:r></w:del></w:p></w:body></w:document>
            """
        try Data("<Types/>".utf8).write(to: parts.appendingPathComponent("[Content_Types].xml"))
        try Data(text.utf8).write(to: parts.appendingPathComponent("word/document.xml"))
        let file = folder.appendingPathComponent("\(name).docx")
        // The program would put it in what is there.
        try? FileManager.default.removeItem(at: file)
        let zip = Process()
        (zip.executableURL, zip.currentDirectoryURL) = (URL(fileURLWithPath: "/usr/bin/zip"), parts)
        zip.arguments = ["-q", "-r", file.path, "."]
        try zip.run()
        zip.waitUntilExit()
        return file
    }

    /// The preferences about changes by hand and the pointer.
    private func preferences() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        let before = (Kept.preferences, Kept.thickPointer)
        choose("Style", "Bold", in: controller)
        type("Alpha", in: controller)
        for drops in [false, true] {
            Kept.thickPointer = drops
            Kept.preferences.dropsChanges = drops
            choose("Custom", "Edit/Delete Style…", in: controller)
            controller.act { $0.styleList(.edit) }
            controller.act { $0.key("Return") }
            let bold = controller.shown.lines[0].pieces[0].style == .bold
            expect(!Panels.style.isOpen && bold != drops, "an edited style \(drops ? "takes back" : "leaves") what was changed by hand")
        }
        (Kept.thickPointer, Kept.preferences) = (before.1, before.0)
        document.close()
    }

    /// The words of a justified line stand apart until the right margin, on the screen itself.
    private func justified() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        controller.act {
            $0.type(String(repeating: "The quick brown fox jumps over the lazy dog, and the dog does not mind. ", count: 4))
            $0.key("alt+a")
            $0.key("alt+u")
            $0.key("Home")
        }
        let ragged = inkEnds(controller)
        controller.ruler.act?({ $0.align(1) })
        let ends = inkEnds(controller)
        let right = controller.format.ruler.right
        expect(ragged.count >= 4 && ragged.dropLast().contains { $0 < right - 6 }, "lines of their own length: \(ragged)")
        expect(ends.dropLast().allSatisfy { abs($0 - right) <= 8 }, "justified to \(right): \(ends)")
        expect(ends.last == ragged.last, "but the last line")
        picture(controller, "4-justified")
        document.close()
    }

    /// What a letter makes the application do in a long text, counted and not timed (SelfTestSpeed.swift): the lines that
    /// are as they were are drawn and not made again, and a copy of the document waits for its turn, not who types.
    private func longText() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        let page = controller.page
        let draw = {
            guard let bitmap = page.bitmapImageRepForCachingDisplay(in: page.visibleRect) else { return }
            page.cacheDisplay(in: page.visibleRect, to: bitmap)
        }
        controller.act { $0.type((1...400).map { "Line \($0)\r" }.joined()) }
        type("ab", in: controller)
        draw()
        let before = Fonts.shared.made
        type("c", in: controller)
        draw()
        let (made, lines) = (Fonts.shared.made - before, controller.shown.lines.count)
        expect((1...2).contains(made) && lines > 40, "a letter makes \(made) line of the \(lines) that show")
        Recovery.disk.suspend()
        var isKept = false
        document.autosave(withImplicitCancellability: false) { _ in isKept = true }
        type("d", in: controller)
        expect(!isKept && words(controller.shown).last == "abcd", "typed before the copy is made")
        Recovery.disk.resume()
        wait { isKept }
        let copy = document.copy.flatMap { try? Data(contentsOf: $0.url) }.flatMap { Session(document: $0, measurer: Fonts.shared) }
        expect(copy?.text(lineBreaks: false).hasSuffix("Line 400\nabc") == true, "which is of the time it was asked for")
        document.close()
    }

    /// A character typed before the Tab key is let go fills that tab's room (spec/keyboard.md).
    private func leaders() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        type("\t\tSoup", in: controller)
        // At their own times, however fast the computer is.
        send(.keyDown, "", .tab, at: 1000, in: controller)
        send(.keyDown, ".", nil, at: 1000.25, in: controller)
        send(.keyUp, ".", nil, at: 1000.3, in: controller)
        send(.keyUp, "", .tab, in: controller)
        type("2.", in: controller)
        let pieces = controller.shown.lines[0].pieces
        expect(pieces.first?.text == "Soup" && pieces.last?.text == "2.", "typed: \(pieces.map(\.text))")
        let dots = pieces.dropFirst().dropLast()
        expect(!dots.isEmpty && dots.allSatisfy { $0.text == "." }, "with a leader: \(dots.map(\.x))")
        type("\r", in: controller)
        send(.keyDown, "", .tab, at: 2000, in: controller)
        send(.keyDown, "H", nil, at: 2000.15, in: controller)
        send(.keyUp, "H", nil, at: 2000.2, in: controller)
        send(.keyUp, "", .tab, in: controller)
        expect(controller.shown.lines[1].pieces.map(\.text) == ["H"], "typed fast, a letter is no leader")
        picture(controller, "4-leader")
        document.close()
    }

    /// What a reader sees as one character though it is several for Unicode is one for the keys, and has
    /// the room it is drawn in.
    private func clusters() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        for one in ["👨\u{200d}👩\u{200d}👧", "🇳🇱", "👍🏽", "❤\u{fe0f}", "x\u{301}"] {
            controller.act {
                $0.key("alt+a")
                $0.type("a\(one)b")
                $0.key("Left")
                $0.key("BackSpace")
            }
            expect(words(controller.shown) == ["ab"], "Delete takes \(one) whole: \(words(controller.shown))")
            controller.act {
                $0.key("alt+a")
                $0.type(one)
                $0.setStyle(.bold)
                $0.type("b")
                $0.setStyle(.plain)
            }
            let pieces = controller.shown.lines[0].pieces
            guard pieces.map(\.text) == [one, "b"] else {
                expect(false, "\(one) and a bold b: \(pieces.map(\.text))")
                continue
            }
            let drawn = Fonts.shared.line(one, pieces[0].fontKey).width
            let room = pieces[1].x - pieces[0].x
            // A stretch in another format starts on a whole point.
            expect(abs(room - drawn) < 1, "\(one) has a room of \(room) and is drawn \(drawn) wide")
        }
        // As the Finder gives names: a letter and its accent, for which there is one character.
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString("Ame\u{301}lie", forType: .string)
        controller.act { $0.key("alt+a") }
        controller.paste()
        let name = words(controller.shown)[0]
        expect(name.unicodeScalars.count == 6 && name == "Amélie", "pasted with one character for é: \(name)")
        picture(controller, "4-clusters")
        document.close()
    }

    /// A QuickDraw picture with text (spec/pictures.md): one drawn over in part, one turned to white on black; and
    /// one with a photograph of QuickTime's. In the window, scaled, and on paper.
    private func textInPictures() throws {
        let words = { (all: [Int]) in all.flatMap { [UInt8($0 >> 8 & 255), UInt8($0 & 255)] } }
        let says = { (y: Int, x: Int, text: String) in [0x28] + words([y, x]) + [UInt8(text.utf8.count)] + Array(text.utf8) }
        let frame = words([0, 0, 0, 80, 160]) + [0x11, 1, 0x0d] + words([24])
        let first = says(30, 10, "HHHHHH") + [0x32] + words([8, 30, 34, 160])
        let second = says(70, 10, "HHHHHH") + [0x33] + words([48, 0, 76, 160])
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        controller.act { self.expect($0.insert(file: Data(frame + first + second + [0xff])), "a picture with text") }
        guard let line = controller.shown.lines.first, let piece = line.pieces.first, piece.graphic != nil else {
            return expect(false, "the picture is in the text")
        }
        // How much is dark of a rectangle of the picture, which a bitmap has from `corner` on.
        let dark = { (image: NSBitmapImageRep, corner: CGPoint, scale: Double, part: CGRect) -> Double in
            let rows = Int((corner.y + part.minY) * scale)..<Int((corner.y + part.maxY) * scale)
            let columns = Int((corner.x + part.minX) * scale)..<Int((corner.x + part.maxX) * scale)
            let isDark = { (x: Int, y: Int) in
                guard let color = image.colorAt(x: x, y: y)?.usingColorSpace(.deviceGray) else { return false }
                return color.alphaComponent > 0.5 && color.whiteComponent < 0.5
            }
            let inked = rows.map { y in columns.filter { isDark($0, y) }.count }
            return Double(inked.reduce(0, +)) / Double(rows.count * columns.count)
        }
        let check = { (image: NSBitmapImageRep, corner: CGPoint, scale: Double, place: String) in
            let parts = [
                CGRect(x: 8, y: 10, width: 20, height: 24), CGRect(x: 32, y: 10, width: 100, height: 24),
                CGRect(x: 135, y: 50, width: 20, height: 20), CGRect(x: 10, y: 52, width: 60, height: 18),
            ]
            let inks = parts.map { dark(image, corner, scale, $0) }
            self.expect(
                (0.1..<0.9).contains(inks[0]) && inks[1] == 0 && inks[2] == 1 && (0.4..<0.95).contains(inks[3]),
                "its text \(place): a letter, nothing, black, and white letters on black: \(inks)")
        }
        let page = controller.page
        let corner = page.inView(NSPoint(x: piece.x, y: line.top + line.baseline - 80))
        if let image = page.bitmapImageRepForCachingDisplay(in: page.bounds) {
            page.cacheDisplay(in: page.bounds, to: image)
            check(image, corner, Double(image.pixelsWide) / page.bounds.width, "in the window")
        }
        picture(controller, "4-picture-text")

        if let image = try paper(document, "picture"), let printed = document.session.printed.pages.first?.lines.first {
            check(image, CGPoint(x: printed.pieces[0].x, y: printed.top + printed.baseline - 80), 2, "on paper")
        }

        // Alone on the clipboard it is a picture for other programs, sharper than the screen as it has text.
        controller.act { $0.key("alt+a") }
        controller.copy(with: "alt+c")
        let board = NSPasteboard.general
        if let png = board.data(forType: .png), let image = NSBitmapImageRep(data: png) {
            expect(
                (image.pixelsWide, image.pixelsHigh) == (640, 320) && image.size == CGSize(width: 160, height: 80),
                "copied as a PNG file: \(image.pixelsWide) by \(image.pixelsHigh) for \(image.size)")
            check(image, .zero, 4, "on the clipboard")
            try png.write(to: folder.appendingPathComponent("4-copied.png"))
        } else {
            expect(false, "a picture copied alone is on the clipboard as PNG")
        }
        let text = board.data(forType: .rtfd).flatMap { NSAttributedString(rtfd: $0, documentAttributes: nil) }
        expect(
            text.map { $0.containsAttachments(in: NSRange(location: 0, length: $0.length)) } == true,
            "and for TextEdit as a text with a picture")
        let rtf = board.data(forType: .rtf).map { String(decoding: $0, as: UTF8.self) } ?? ""
        expect(rtf.contains("\\pngblip") && rtf.contains("\\macpict"), "and in RTF as both")
        controller.act { $0.key("Right") }
        controller.paste()
        let copies = controller.shown.lines.flatMap(\.pieces).compactMap(\.graphic?.id)
        expect(copies.count == 2 && copies[0] == copies[1], "and pasted it is the same: \(copies)")

        // Among words TextEdit gets a text with both; a text without pictures is RTF as before.
        controller.act {
            $0.type(" and words")
            $0.key("alt+a")
        }
        controller.copy(with: "alt+c")
        if let mixed = board.data(forType: .rtfd).flatMap({ NSAttributedString(rtfd: $0, documentAttributes: nil) }) {
            var sizes: [CGSize] = []
            mixed.enumerateAttribute(.attachment, in: NSRange(location: 0, length: mixed.length)) { attachment, _, _ in
                let data = (attachment as? NSTextAttachment)?.fileWrapper?.regularFileContents
                if let image = data.flatMap(NSBitmapImageRep.init(data:)) { sizes.append(image.size) }
            }
            let said = mixed.string.trimmingCharacters(in: .newlines)
            expect(
                sizes == [CGSize(width: 160, height: 80), CGSize(width: 160, height: 80)] && said == "\u{fffc}\u{fffc} and words",
                "among words for TextEdit too: \(sizes), \(said.debugDescription)")
        } else {
            expect(false, "a text with pictures is on the clipboard as RTFD")
        }
        controller.act {
            $0.key("Right")
            $0.key("shift+super+Left")
        }
        controller.copy(with: "alt+c")
        expect(board.data(forType: .rtfd) == nil && board.string(forType: .string) == "words", "words alone are no package")
        controller.act { $0.key("Right") }

        // A photograph of 80 by 60, and what stands in for it.
        guard let photo = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: 80, pixelsHigh: 60, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
            isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0), let bytes = photo.bitmapData
        else { return }
        for y in 0..<60 {
            for x in 0..<320 { bytes[y * photo.bytesPerRow + x] = x < 160 && x % 4 < 3 ? 0 : 255 }
        }
        let jpeg = [UInt8](photo.representation(using: .jpeg, properties: [.compressionFactor: 0.9]) ?? Data())
        let long = { (n: Int) in words([n >> 16, n & 0xffff]) }
        let zeros = { [UInt8](repeating: 0, count: $0) }
        let matrix = [1, 0, 0, 0, 1, 0, 0, 0, 0x4000].flatMap { words([$0, 0]) }
        let head = zeros(2) + matrix + zeros(4 + 8 + 2) + words([0, 0, 60, 80]) + zeros(8)
        let image = long(86) + Array("jpeg".utf8) + zeros(24) + words([80, 60]) + zeros(50)
        var body = head + image + jpeg
        let length = body.count
        if length % 2 == 1 { body.append(0) }
        let instead = words([0x28, 40, 5]) + [5] + Array("HHHHH".utf8)
        let after = words([7, 174, instead.count]) + instead + words([0xff])
        let start = words([0, 0, 0, 60, 80, 0x11, 0x2ff, 0xc00]) + zeros(24)
        controller.act { $0.key("alt+a") }
        controller.act { self.expect($0.insert(file: Data(start + words([0x8200]) + long(length) + body + after)), "a photograph") }
        if let place = controller.shown.lines.first, let bitmap = page.bitmapImageRepForCachingDisplay(in: page.bounds) {
            page.cacheDisplay(in: page.bounds, to: bitmap)
            let corner = page.inView(NSPoint(x: piece.x, y: place.top + place.baseline - 60))
            let scale = Double(bitmap.pixelsWide) / page.bounds.width
            let halves = [CGRect(x: 2, y: 2, width: 34, height: 56), CGRect(x: 44, y: 2, width: 34, height: 56)]
            let inks = halves.map { dark(bitmap, corner, scale, $0) }
            expect(inks == [1, 0], "its halves, and nothing over them: \(inks)")
        }
        picture(controller, "4-photograph")
        document.close()
    }

    /// The first page as it is printed, with two pixels to the point; the PDF stays in the folder.
    private func paper(_ document: Document, _ name: String) throws -> NSBitmapImageRep? {
        let pdf = folder.appendingPathComponent(name + ".pdf")
        let settings: [NSPrintInfo.AttributeKey: Any] = [.jobDisposition: NSPrintInfo.JobDisposition.save, .jobSavingURL: pdf]
        let operation = try document.printOperation(withSettings: settings)
        (operation.showsPrintPanel, operation.showsProgressPanel) = (false, false)
        expect(operation.run(), "printed: \(name)")
        guard let sheet = CGPDFDocument(pdf as CFURL)?.page(at: 1) else { return nil }
        let lies = sheet.rotationAngle % 180 != 0
        let box = sheet.getBoxRect(.mediaBox)
        let size = lies ? CGSize(width: box.height, height: box.width) : box.size
        let rep = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: 2 * Int(size.width), pixelsHigh: 2 * Int(size.height), bitsPerSample: 8,
            samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
        guard let image = rep, let context = NSGraphicsContext(bitmapImageRep: image)?.cgContext else { return nil }
        context.setFillColor(CGColor(gray: 1, alpha: 1))
        context.fill(CGRect(x: 0, y: 0, width: image.pixelsWide, height: image.pixelsHigh))
        context.scaleBy(x: 2, y: 2)
        context.concatenate(sheet.getDrawingTransform(.mediaBox, rect: CGRect(origin: .zero, size: size), rotate: 0, preserveAspectRatio: true))
        context.drawPDFPage(sheet)
        context.flush()
        return image
    }

    /// A line is on paper where the core has it: on paper that stands or lies, and reduced.
    private func placesOnPaper() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        controller.act { $0.type("HHHH") }
        let upright = controller.session.pageSetup
        var (across, small) = (upright, upright)
        (across.paperWidth, across.paperHeight) = (upright.paperHeight, upright.paperWidth)
        small.scale = 50
        for (name, setup) in [("upright", upright), ("across", across), ("small", small)] {
            var taken = false
            controller.act { taken = $0.setPageSetup(setup) }
            let printed = document.session.printed
            let scale = printed.scale / 100
            guard taken, let line = printed.pages.first?.lines.first(where: { $0.pieces.contains { $0.text == "HHHH" } }),
                let image = try paper(document, "place " + name), let bytes = image.bitmapData
            else {
                expect(false, "a page \(name)")
                continue
            }
            // The left end and the foot of its ink.
            var (left, foot) = (Int.max, 0)
            for y in 0..<image.pixelsHigh {
                for x in 0..<image.pixelsWide where bytes[y * image.bytesPerRow + 4 * x] < 128 { (left, foot) = (min(left, x), y + 1) }
            }
            let size = [image.pixelsWide / 2, image.pixelsHigh / 2]
            let ink = [Double(left) / 2, Double(foot) / 2]
            let place = [line.pieces[0].x * scale, (line.top + line.baseline) * scale]
            expect(size == printed.paper.map { Int(($0 * scale).rounded()) }, "the paper's size \(name): \(size)")
            expect(zip(ink, place).allSatisfy { abs($0 - $1) < 2 }, "a line's place on paper \(name): \(ink) for \(place)")
        }
        document.close()
    }

    /// A line that only the upper of two cells has is there on paper, though the lower one covers its place. A document
    /// of Word may have it so: WriteThen's own commands give both cells the line between them.
    private func linesOfCells() {
        let rep = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: 50, pixelsHigh: 41, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
            isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
        guard let image = rep, let context = NSGraphicsContext(bitmapImageRep: image)?.cgContext, let bytes = image.bitmapData
        else { return expect(false, "a picture of two cells") }
        let white = Colour(red: 65535, green: 65535, blue: 65535)
        let line = Rect(x: 0, y: 20, width: 50, height: 1)
        let upper = Printed.Box(Rect(x: 0, y: 0, width: 50, height: 21), fill: white, rules: [line])
        let lower = Printed.Box(Rect(x: 0, y: 20, width: 50, height: 21), fill: white)
        Drawing(context: context, picture: { _ in nil }).draw([upper, lower])
        context.flush()
        // Rows as far from the middle on both sides, whichever of them is the first.
        let inks = [10, 20, 30].map { bytes[$0 * image.bytesPerRow + 4 * 25] }
        expect(inks == [255, 0, 255], "the line that only the upper of two cells has: \(inks)")
    }

    /// New York, whose place another font takes: larger, so that its letters need not stand far apart, on lines as
    /// high as before; and bold letters, drawn a little wider.
    private func newYork() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        let text = "We have been busy here. John has finished painting the kitchen. "
        for size in [12, 14, 18] {
            controller.act {
                $0.setFont("New York")
                $0.setSize(size)
                for bold in [false, true] {
                    $0.setStyle(bold ? .bold : .plain)
                    $0.type(text)
                }
                $0.setStyle(.plain)
                $0.type("\r")
            }
        }
        for piece in controller.shown.lines.flatMap(\.pieces) where piece.text.count > 20 {
            let (word, bold) = (piece.spread[0], piece.style.contains(.bold))
            let font = Fonts.shared.face(piece.fontKey).font
            let name = "New York \(piece.size)\(bold ? " bold" : ""), \(font.fontName) \(font.pointSize)"
            expect(font.pointSize > CGFloat(piece.size) && font.pointSize <= 1.2 * CGFloat(piece.size), "\(name) is larger")
            expect(abs(word.by) < 0.35 && (bold ? 1...1.08 : 1...1).contains(word.wide), "\(name): \(word.by) apart, \(word.wide) times as wide")
        }
        expect(controller.shown.lines[0].height == 16, "a line of New York 12 is \(controller.shown.lines[0].height) high")
        picture(controller, "4-new-york")
        document.close()
    }

    /// Page Setup's Fractional Widths, off and on: a row of bars shows that characters are drawn, clicked and
    /// printed where they are laid out. In WriteNow a bar is 14 points wide in Courier 24.
    private func fractionalWidths() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        controller.act {
            $0.setFont("Courier")
            $0.setSize(24)
            $0.type(String(repeating: "|", count: 30) + "\r")
        }
        guard let key = controller.shown.lines.first?.pieces.first?.fontKey else { return expect(false, "a row of bars") }
        let wide = Fonts.shared.width(of: "|", in: key)
        expect(abs(wide - 14) > 0.1, "the font's own bar is \(wide) points wide")
        expect(!controller.session.pageSetup.fractional, "Fractional Widths is off in a new document")
        for (on, step) in [(false, 14), (true, wide)] {
            var setup = controller.session.pageSetup
            setup.fractional = on
            controller.act { self.expect($0.setPageSetup(setup), "Fractional Widths \(on ? "on" : "off")") }
            guard let line = controller.shown.lines.first, let piece = line.pieces.first else { return }
            // The ink of a bar is in the middle of its room.
            let (ink, room) = (inkEnds(controller)[0], piece.x + 30 * step - step / 2)
            expect(abs(ink - room) < 2, "the last of 30 bars is drawn at \(ink), laid out at \(room)")
            controller.act { $0.click(x: piece.x + 20 * step - 1, y: line.top + 8, count: 1) }
            let caret = controller.shown.caret?.x ?? 0
            expect(abs(caret - piece.x - 20 * step) < 0.01, "a click after bar 20 puts the insertion point at \(caret)")
            controller.act { $0.extend(x: piece.x + 25 * step + 1, y: line.top + 8) }
            let chosen = controller.shown.highlight.first?.width ?? 0
            expect(abs(chosen - 5 * step) < 0.01, "five bars chosen are \(chosen) wide")
            picture(controller, on ? "4-bars-fractional" : "4-bars")
            guard let row = document.session.printed.pages.first?.lines.first(where: { $0.pieces.first?.text.hasPrefix("||") == true }),
                let image = try paper(document, on ? "bars fractional" : "bars"), let bytes = image.bitmapData
            else { return expect(false, "bars on paper") }
            let y = Int(2 * (row.top + row.baseline - 4))
            let last = (0..<image.pixelsWide).last { bytes[y * image.bytesPerRow + 4 * $0] < 128 } ?? 0
            let (printed, there) = (Double(last) / 2, row.pieces[0].x + 30 * step - step / 2)
            expect(abs(printed - there) < 2, "on paper at \(printed), laid out at \(there)")
        }
        document.close()
    }

    /// Where the ink of each line in the window ends, in points from the paper's left edge.
    func inkEnds(_ controller: DocumentWindowController) -> [Double] {
        let page = controller.page
        guard let image = page.bitmapImageRepForCachingDisplay(in: page.bounds) else { return [] }
        page.cacheDisplay(in: page.bounds, to: image)
        let scale = Double(image.pixelsWide) / page.bounds.width
        let place = page.inView(controller.shown.pages[0])
        let paper = Int(place.minX * scale)..<Int(place.maxX * scale)
        // Where it is smaller than on paper a letter's stem is less than a dot wide, and grey.
        let light = 1 - 0.6 * min(page.zoom, 1)
        return controller.shown.lines.map { line in
            let place = page.inView(Rect(x: 0, y: line.top, width: 1, height: line.height))
            let rows = Int(place.minY * scale)..<Int(place.maxY * scale)
            let ink = paper.last { x in
                rows.contains { y in (image.colorAt(x: x, y: y)?.usingColorSpace(.deviceGray)?.whiteComponent ?? 1) < light }
            }
            return (((Double(ink ?? paper.lowerBound) / scale) - page.paperLeft) / page.zoom).rounded()
        }
    }

    /// A letter with the Merge Helper, and three records merged with it.
    private func merging() throws {
        let people = folder.appendingPathComponent("people.txt")
        try "Name\tCity\nAnn\tParis\nBob\tRome\nCarla\tOslo".write(to: people, atomically: true, encoding: .utf8)
        let kept = (TextFile.askLineBreaks, Merging.choose, Merging.ask, Merging.goOn)
        defer { (TextFile.askLineBreaks, Merging.choose, Merging.ask, Merging.goOn) = kept }
        TextFile.askLineBreaks = { _, _ in false }
        var asked: [String] = []
        Merging.choose = { asked.append($0); return people }
        Merging.ask = { asked.append($0); return $1 + "!" }
        Merging.goOn = { asked.append($0); return true }

        let documents = NSDocumentController.shared
        let document = try documents.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        controller.comeToFront()
        type("Dear ", in: controller)
        controller.act { $0.key("alt+Left") }
        choose("File", "Merge Helper", in: controller)
        expect(Panels.merge.isOpen, "the Merge Helper")
        expect(asked == ["Select the Data Document:"], "asks for the data document: \(asked)")
        expect(controller.session.dataCommand == "people.txt", "and puts its name in the letter")
        controller.act { $0.key("alt+Right") }
        Panels.merge.insert(field: 0)
        Panels.merge.insert(command: 3)
        let text = { (c: DocumentWindowController) in c.session.text(lineBreaks: false) }
        expect(text(controller) == "«DATA people.txt»Dear «name»«ASK fieldname =?message»", "a letter: \(text(controller))")
        picture(Panels.merge.panel.contentView, "9-helper")
        picture(controller, "9-letter")
        Panels.merge.panel.close()

        choose("File", "Merge…", in: controller)
        guard let sheet = sheet(on: controller.window) else { return expect(false, "Merge… opens a sheet") }
        picture(sheet.contentView, "9-merge")
        let range = MergeRange()
        range.fill(from: 2, to: 3)
        expect(range.chosen == (2, 3), "a range of records")
        asked = []
        let before = documents.documents
        // New Document.
        end(sheet, NSApplication.ModalResponse(1))
        wait { documents.documents.contains { !before.contains($0) } }
        expect(asked == ["message", "message", "message"], "a question for each letter: \(asked)")
        let letters = documents.documents.first { !before.contains($0) } as? Document
        guard let merged = letters?.windowControllers.first as? DocumentWindowController else {
            return expect(false, "the letters have a window")
        }
        expect(text(merged) == "Dear Ann\nDear Bob\nDear Carla", "the letters: \(text(merged))")
        expect(merged.shown.pages.count == 3 && letters?.isDocumentEdited == true, "on three pages, not saved yet")
        picture(merged, "9-letters")
        // To its end and through the preview: pages are out of sight there, above and below.
        merged.comeToFront()
        merged.act { $0.key("End") }
        wait { merged.shown.scroll > merged.shown.pages[1].y }
        expect(merged.shown.scroll > merged.shown.pages[1].y, "at the last page: \(merged.shown.scroll)")
        choose("File", "Print Preview", in: merged)
        wait { Preview.sheets != nil }
        wait()
        guard let sheets = Preview.sheets else { return expect(false, "Print Preview of three pages") }
        for view in [Session.PreviewView.many, .one] {
            sheets.view = view
            sheets.lay()
            wait()
        }
        sheets.click(0, at: 0.5, across: 0.5)
        wait()
        picture(Preview.content, "9-preview")
        Preview.end()

        let pdf = folder.appendingPathComponent("letters.pdf")
        let settings: [NSPrintInfo.AttributeKey: Any] = [.jobDisposition: NSPrintInfo.JobDisposition.save, .jobSavingURL: pdf]
        expect(Merging.run(controller, from: 3, to: 2) == nil, "nothing to merge from 3 to 2")
        guard let firstTwo = Merging.run(controller, from: nil, to: 2) else { return expect(false, "a merge to 2") }
        let printed = try Document(firstTwo.letters)
        let operation = try printed.printOperation(withSettings: settings)
        (operation.showsPrintPanel, operation.showsProgressPanel) = (false, false)
        expect(operation.run() && FileManager.default.fileExists(atPath: pdf.path), "letters printed without a window")
        letters?.close()
        document.close()
    }

    /// Print Preview's views and tools.
    private func preview(_ controller: DocumentWindowController) {
        guard let sheets = Preview.sheets else { return expect(false, "Print Preview opens") }
        expect(sheets.shown?.pages.count == 1 && sheets.whole == nil, "the preview opens with one page")
        (sheets.view, sheets.facing) = (.many, true)
        sheets.lay()
        expect(sheets.shown?.pages.count == controller.session.printed.pages.count, "all pages as spreads")
        expect(sheets.shown?.blanks.isEmpty == false, "an empty half beside page 1")
        picture(Preview.content, "8-spreads")
        sheets.click(0, at: 1, across: 0.5)
        expect(sheets.whole == 0, "the magnifier shows a page at full size")
        let clip = sheets.enclosingScrollView?.contentView.bounds ?? .zero
        expect(abs(clip.maxY - sheets.frame.height) < 1, "with the place clicked in sight: \(clip)")
        picture(Preview.content, "8-magnified")
        sheets.click(0, at: 0.5, across: 0.5)
        expect(sheets.whole == nil, "and back")
        sheets.tool = .go
        let before = controller.session.selectionPage
        sheets.click(0, at: 0.5, across: 0.5)
        expect(Preview.content == nil, "the third tool goes back to the document")
        expect(controller.session.selectionPage == before, "with the insertion point where it was")
    }

    /// Lets the windows do what they do in time of their own.
    func wait() { RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.5)) }

    /// Waits until something is done, ten seconds at most.
    func wait(until done: () -> Bool) {
        let limit = Date(timeIntervalSinceNow: 10)
        while !done(), Date() < limit { RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.05)) }
    }

    /// The sheet of a window, once it is there and has come down.
    func sheet(on window: NSWindow?) -> NSWindow? {
        wait { window?.attachedSheet != nil }
        wait()
        return window?.attachedSheet
    }

    /// Answers a sheet, and waits until it is gone and what was asked for is done.
    func end(_ sheet: NSWindow, _ answer: NSApplication.ModalResponse) {
        let window = sheet.sheetParent
        window?.endSheet(sheet, returnCode: answer)
        wait { window?.attachedSheet !== sheet }
        wait()
    }

    /// The Font menu waits for no font: the names are there at once, and in their own letters when all fonts have been
    /// looked at, which another thread does.
    private func fontNames() {
        let new = FontNames()
        let (names, first) = (new.others, new.title("Courier"))
        expect(names.count > 9 && first == nil, "\(names.count) names while no font has been looked at")
        var isDone = false
        FontNames.shared.look { isDone = true }
        wait { isDone }
        guard let menu = MainMenu.shared.bar.item(withTitle: "Font")?.submenu else { return expect(false, "a Font menu") }
        let faces = Fonts.shared.count
        let from = DispatchTime.now().uptimeNanoseconds
        menu.delegate?.menuNeedsUpdate?(menu)
        print("The Font menu was filled in \((DispatchTime.now().uptimeNanoseconds - from) / 1_000_000) ms")
        let own = menu.items.filter { $0.attributedTitle != nil }.count
        expect(menu.items.count == names.count + 10 && own > names.count / 2, "\(own) of \(menu.items.count) names in their own letters")
        expect(Fonts.shared.count == faces, "no font was made for that")
    }

    /// Every menu, as text: what is in it and what is off.
    private func menus(_ controller: DocumentWindowController) throws {
        fontNames()
        // Without a window in front most of them are off.
        controller.window?.makeKeyAndOrderFront(nil)
        var out = ""
        func list(_ menu: NSMenu, _ depth: Int) {
            menu.delegate?.menuNeedsUpdate?(menu)
            menu.update()
            for item in menu.items {
                let key = item.keyEquivalent.isEmpty ? "" : "  \(item.keyEquivalentModifierMask.contains(.shift) ? "⇧" : "")⌘\(item.keyEquivalent)"
                let state = (item.state == .on ? "✓ " : "") + (item.isEnabled ? "" : "(off) ")
                out += String(repeating: "  ", count: depth) + (item.isSeparatorItem ? "-" : state + item.title + key) + "\n"
                if let sub = item.submenu, sub.title != "Services" { list(sub, depth + 1) }
            }
        }
        list(MainMenu.shared.bar, 0)
        try out.write(to: folder.appendingPathComponent("menus.txt"), atomically: true, encoding: .utf8)
        let (fonts, style) = (MainMenu.shared.bar.item(withTitle: "Font")?.submenu, MainMenu.shared.bar.item(withTitle: "Style")?.submenu)
        let items = (style?.items ?? []) + (style?.item(withTitle: "Underline")?.submenu?.items ?? []) + (fonts?.items.prefix(9) ?? [])
        expect(items.filter { $0.attributedTitle != nil }.count == 23, "23 titles look as what they do")
        let signs = (fonts?.items ?? []).filter { ["Webdings", "Wingdings", "Wingdings 2", "Wingdings 3"].contains($0.title) }
        let unread = signs.filter { $0.attributedTitle != nil }.map(\.title)
        expect(unread.isEmpty, "the names of \(signs.count) fonts of signs can be read: \(unread)")
        let plain = (fonts?.items ?? []).filter { $0 is CommandItem && $0.attributedTitle == nil }.map(\.title)
        print("Fonts of signs: \(plain.joined(separator: ", "))")
        // Started from a command line the program is not in front, and most items are off, until it has
        // opened a menu.
        opened(style, "menu-off")
        wait()
        opened(style, "menu-style")
        opened(style?.item(withTitle: "Underline")?.submenu, "menu-underline")
        opened(fonts, "menu-font")
        let off = fonts?.items.filter { !$0.isEnabled && !$0.isSeparatorItem }.count
        expect(off == 0, "the Font menu can be used: \(off ?? -1) off, the program in front: \(NSApp.isActive)")
        keysOfToday(controller)
        try commandsOfToday()
        try textKeys()
        try findingAgain()
    }

    /// What a script says in the guide's page.
    func askGuide(_ script: String) -> Any? {
        var (answer, isDone): (Any?, Bool) = (nil, false)
        Guide.shared.page.evaluateJavaScript(script) { (answer, isDone) = ($0, true); _ = $1 }
        wait { isDone }
        return answer
    }

    func pictureOfGuide(_ name: String) {
        var image: NSImage?
        Guide.shared.page.takeSnapshot(with: nil) { taken, _ in image = taken }
        wait { image != nil }
        let bitmap = image?.tiffRepresentation.flatMap { NSBitmapImageRep(data: $0) }
        let png = bitmap?.representation(using: .png, properties: [:])
        expect((try? png?.write(to: folder.appendingPathComponent("\(name).png"))) != nil, "a picture of the guide: \(name)")
    }

    /// The guide speaks of every command here, with the key it has, and opens from Help.
    private func guide(_ controller: DocumentWindowController) throws {
        guard let folder = Guide.folder else { return expect(false, "the application has a folder for the guide") }
        let names = try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.hasSuffix(".html") }
        let read = { (name: String) in try String(contentsOf: folder.appendingPathComponent(name), encoding: .utf8) }
        let bold = try names.filter { $0 != "keys.html" }.flatMap { try read($0).components(separatedBy: "<b>").dropFirst() }
        let named = Set(bold.compactMap { $0.components(separatedBy: "</b>").first?.components(separatedBy: " ▸ ").last })
        let table = try read("keys.html").components(separatedBy: "<!-- end of keys -->")[0].split(separator: "\n")
        var there: [String: String] = [:]
        var unnamed: [String] = []
        func look(_ menu: NSMenu, _ above: String) {
            // These two are filled for the window in front, which a program from a command line may not have.
            let isStyles = ["Paragraph Styles", "Character Styles"].contains(menu.title)
            let items = isStyles
                ? MainMenu.shared.styleItems(controller.session.styles, paragraphs: menu.title == "Paragraph Styles") : menu.items
            for item in items where !item.isSeparatorItem && !item.isHidden {
                if let sub = item.submenu {
                    if sub.title != "Services" { look(sub, item.title + " ▸ ") }
                    continue
                }
                // Their names go with the document; Quit has the program's name on a Mac alone.
                let changing = [
                    #selector(PageView.undo): "Undo", #selector(PageView.redo): "Redo",
                    #selector(NSApplication.terminate): "Quit",
                ]
                let title = item.action.flatMap { changing[$0] } ?? item.title
                if !item.keyEquivalent.isEmpty, item.keyEquivalentModifierMask.isSubset(of: [.command, .shift]) {
                    let shift = item.keyEquivalentModifierMask.contains(.shift) ? "⇧" : ""
                    there[above + title] = shift + "⌘" + item.keyEquivalent.uppercased()
                }
                // The system adds some of its own, and fonts, sizes and styles have names enough.
                let isOwn = item is CommandItem && !isStyles && menu.title != "Font"
                if isOwn, !title.hasSuffix(" Point"), !named.contains(title) { unnamed.append(title) }
            }
        }
        // The panels that a step before has used give some items another name, which has the same key.
        let other = ["Back to the Text": "Document View", "Find Next": "Find/Replace…", "Check Next": "Check Spelling…", "Text to Table…": "Insert Table…",
                     "Hide Markers": "Show Markers", "Hide Invisibles": "Show Invisibles"]
        for name in ["Classic", "Modern"] {
            Look.isClassic = name == "Classic"
            // The rows of the table that pictures.sh made from the page's menus: a key, the command, and the look that
            // it is for, if the key is not the same in both.
            var (keys, elsewhere): ([String: String], Set<String>) = ([:], [])
            for row in table where row.hasPrefix("<tr") && row.contains("><td><kbd") {
                let parts = row.replacingOccurrences(of: "<[^>]*>", with: "\t", options: .regularExpression)
                    .split(separator: "\t").map(String.init)
                if parts.count > 2, parts[2] != name { elsewhere.insert(parts[1]) } else { keys[parts[1]] = parts[0] }
            }
            expect(keys.count > 30, "\(name): \(keys.count) keys in the guide")
            (there, unnamed) = ([:], [])
            MainMenu.shared.bar.items.compactMap(\.submenu).forEach { look($0, "") }
            // One of the sizes in the title bar has a key too.
            controller.popUps.zoom.menu.map(controller.popUps.menuNeedsUpdate)
            for item in controller.popUps.zoom.menu?.items ?? [] where !item.keyEquivalent.isEmpty {
                there[item.title] = "⌘" + item.keyEquivalent
            }
            expect(unnamed.isEmpty, "\(name): commands that the guide does not name: \(unnamed)")
            let found = Dictionary(there.map { (other[$0.key] ?? $0.key, $0.value) }, uniquingKeysWith: { first, _ in first })
            let wrong = keys.filter { found[$0.key] != $0.value }.map { "\($0.key) \($0.value), here \(found[$0.key] ?? "none")" }
            expect(wrong.isEmpty, "\(name): keys that are others in the guide: \(wrong)")
            let more = elsewhere.filter { keys[$0] == nil && found[$0] != nil }
            expect(more.isEmpty, "\(name): keys that the guide has for the other look only: \(more)")
        }

        let guide = Guide.shared
        var visited: [URL] = []
        let browse = guide.browse
        guide.browse = { visited.append($0) }
        defer { guide.browse = browse }
        let item = MainMenu.shared.bar.item(withTitle: "Help")?.submenu?.items.first { $0.title == "WriteThen Guide" }
        guard let item, let action = item.action else { return expect(false, "Help has the guide") }
        let open = { _ = NSApp.sendAction(action, to: item.target, from: item) }
        open()
        wait { guide.window.title == "WriteThen Guide" && !guide.page.isLoading && guide.page.title == "WriteThen Guide" }
        expect(guide.window.isVisible && guide.page.title == "WriteThen Guide", "the guide opens: \(guide.page.title ?? "")")
        let run = askGuide
        _ = run("document.querySelector('nav a[href=\"tables.html\"]').click()")
        wait { guide.window.title.hasPrefix("Tables") }
        expect(guide.window.title == "Tables – WriteThen Guide", "its pages: \(guide.window.title)")
        expect(run("document.images[0].naturalWidth > 0") as? Bool == true, "its pictures")
        let hasSigns = run("[...document.querySelectorAll('kbd')].some((key) => key.textContent === '⇧Tab')")
        expect(hasSigns as? Bool == true, "a Mac's keys")
        pictureOfGuide("guide")
        // Closed and opened again it is where it was; a link to elsewhere is for the browser.
        guide.window.performClose(nil)
        expect(!guide.window.isVisible, "it closes")
        open()
        expect(guide.window.isVisible && guide.page.title?.hasPrefix("Tables") == true, "and opens where it was")
        _ = run("document.querySelector('nav a[href=\"writenow.html\"]').click()")
        wait { guide.window.title.hasPrefix("What") || guide.page.url?.lastPathComponent == "writenow.html" && !guide.page.isLoading }
        _ = run("document.querySelector('a[href^=\"https:\"]').click()")
        wait { !visited.isEmpty }
        expect(visited.first?.host == "github.com", "a link to elsewhere: \(visited)")
        expect(guide.page.url?.lastPathComponent == "writenow.html", "and the guide stays")
        // A panel floats above the documents, and not above the guide.
        let panel = Panels.clipboard.panel
        let isOver = { (one: NSWindow, other: NSWindow) in
            let all = (NSWindow.windowNumbers(options: []) ?? []).map(\.intValue)
            let places = [one, other].compactMap { all.firstIndex(of: $0.windowNumber) }
            return places.count == 2 && places[0] < places[1]
        }
        // Here another program may have come in front, and then macOS tells no window that it has the keyboard.
        func tell(_ name: Notification.Name) {
            NSApp.activate(ignoringOtherApps: true)
            let window = guide.window
            let isDone = { window.isKeyWindow == (name == NSWindow.didBecomeKeyNotification) }
            wait(until: isDone)
            if NSApp.isActive, isDone() { return }
            print("      the program is not in front, so the guide is told")
            NotificationCenter.default.post(name: name, object: window)
        }
        controller.window?.makeKeyAndOrderFront(nil)
        Panels.clipboard.open()
        wait { controller.window.map { isOver(panel, $0) } == true }
        expect(isOver(panel, guide.window), "the panel floats while the document is in front")
        open()
        tell(NSWindow.didBecomeKeyNotification)
        wait { isOver(guide.window, panel) }
        expect(panel.isVisible && isOver(guide.window, panel), "and is under the guide while that is")
        controller.window?.makeKeyAndOrderFront(nil)
        tell(NSWindow.didResignKeyNotification)
        wait { isOver(panel, guide.window) }
        expect(isOver(panel, guide.window), "and floats again")
        panel.performClose(nil)
        guide.window.close()
        controller.window?.makeKeyAndOrderFront(nil)
        controller.comeToFront()
    }

    // MARK: Hands and eyes

    private func words(_ view: View) -> [String] {
        view.lines.map { $0.pieces.map(\.text).joined() }
    }

    /// File ▸ Revert to Saved and Revert to Backup, with a document that was changed after it was opened.
    private func goingBack(_ document: Document, _ controller: DocumentWindowController, _ file: URL) {
        let changed = words(controller.shown)
        choose("File", "Revert to Saved", in: controller)
        let opened = words(controller.shown)
        expect(opened != changed && !document.isDocumentEdited, "Revert to Saved: \(opened[0])")
        expect(controller.session.revertItem == .none, "no backup in a file of WriteThen")
        toStart(controller)
        type("Once more: ", in: controller)
        save(document, to: file)
        expect(!document.isDocumentEdited && controller.session.revertItem == .backup, "saved again")
        press("Left", .leftArrow, in: controller)
        expect(!document.isDocumentEdited, "and still saved after a key that changes nothing")
        choose("File", "Revert to Backup", in: controller)
        expect(words(controller.shown) == opened && document.isDocumentEdited, "Revert to Backup: \(words(controller.shown)[0])")
        controller.act { $0.key("alt+z") }
        expect(words(controller.shown)[0].hasPrefix("Once more: "), "and back: \(words(controller.shown)[0])")
        expect(!document.isDocumentEdited, "which is what was saved")
        expect(controller.session.revertItem == .backup, "the backup is still there")
    }

    /// To the start: Home only scrolls, and ⌘↑ goes to the first line and from there to its start.
    private func toStart(_ controller: DocumentWindowController) {
        controller.act {
            $0.key("Home")
            $0.key("alt+Up")
            $0.key("alt+Up")
        }
    }

    /// A document opens with its window where it was, also when that was only scrolled before saving, and
    /// with the insertion point where it was.
    private func whereItWas(_ file: URL) throws {
        func shown(_ document: Document) -> DocumentWindowController? {
            document.makeWindowControllers()
            document.showWindows()
            return document.windowControllers.first as? DocumentWindowController
        }
        let document = Document()
        guard let window = shown(document) else { return expect(false, "a window") }
        defer { document.close() }
        window.act { $0.type((1...150).map { "Line \($0)" }.joined(separator: "\r")) }
        window.scroll(to: 700)
        wait()
        try document.data(ofType: Document.writeNow).write(to: file)
        let again = try Document(contentsOf: file, ofType: Document.writeNow)
        guard let other = shown(again) else { return expect(false, "a window") }
        defer { again.close() }
        wait { abs(other.top - 700) < 1 }
        expect(abs(window.top - 700) < 1 && abs(other.top - window.top) < 1, "it opens where it was: \(other.top)")
        type("!", in: other)
        expect(words(other.shown).last == "Line 150!", "and typing goes on there: \(words(other.shown).last ?? "")")
        try placeOnScreen(file, other)
        let old = file.deletingLastPathComponent().appendingPathComponent("old long.wn")
        window.scroll(to: 700)
        try document.data(ofType: Document.Format.older.rawValue).write(to: old)
        let older = try Document(contentsOf: old, ofType: Document.writeNow)
        guard let third = shown(older) else { return expect(false, "a window") }
        defer { older.close() }
        wait { abs(third.top - 700) < 1 }
        expect(abs(third.top - 700) < 1, "one of WriteNow 2.2 too: \(third.top)")
        onlyTheWindow(window)
    }

    /// A file's window opens at the place on the screen it had, as large as it was, and in sight.
    private func placeOnScreen(_ file: URL, _ first: DocumentWindowController) throws {
        guard let screen = NSScreen.main?.visibleFrame else { return expect(false, "a screen") }
        func opened() throws -> (Document, NSRect) {
            let document = try Document(contentsOf: file, ofType: Document.writeNow)
            document.makeWindowControllers()
            document.showWindows()
            wait()
            return (document, document.windowControllers.first?.window?.frame ?? .zero)
        }
        let place = NSRect(x: screen.minX + 37, y: screen.minY + 41, width: 503, height: 407)
        first.window?.setFrame(place, display: true)
        wait()
        let (beside, below) = try opened()
        expect(below.size == place.size && below.minX > place.minX, "a file's window is not on another one: \(below)")
        beside.close()
        first.window?.setFrame(place, display: true)
        first.keepPlace()
        first.window?.orderOut(nil)
        let (second, there) = try opened()
        expect(there == place, "a file's window is where it was: \(there)")
        second.close()
        let (third, still) = try opened()
        expect(still == place, "and once more: \(still)")
        third.close()
        // As on a screen that is no longer there.
        Kept.keep("5000 4000 503 407 4000 3000 1920 1080 ", of: file)
        let (fourth, inSight) = try opened()
        expect(screen.contains(inSight) && inSight.size == place.size, "on another screen it is in sight: \(inSight)")
        fourth.close()
        first.window?.orderFront(nil)
    }

    /// The core gives what the pages in the window have: others come as it is scrolled, and what is selected
    /// need not be among them.
    private func onlyTheWindow(_ window: DocumentWindowController) {
        window.scroll(to: 0)
        wait { words(window.shown).first == "Line 1" }
        let first = words(window.shown)
        expect(first.first == "Line 1" && !first.contains("Line 150"), "the first pages' lines: \(first.count)")
        window.scroll(to: .infinity)
        wait { words(window.shown).last == "Line 150" }
        let last = words(window.shown)
        expect(last.last == "Line 150" && !last.contains("Line 1"), "scrolled, the last ones': \(last.count)")
        guard let line = window.shown.lines.last, let piece = line.pieces.first else { return }
        // In the middle of the number: with the font's own widths that begins some 30 points from the line's.
        click(x: piece.x + 40, y: line.top + 8, count: 2, in: window)
        window.scroll(to: 0)
        wait { window.shown.highlight.isEmpty }
        expect(window.hasSelection && window.shown.highlight.isEmpty, "selected outside the window")
        window.copy(with: "alt+c")
        let copied = NSPasteboard.general.string(forType: .string)
        expect(copied == "150", "and copied: \(copied ?? "nothing")")
        reading(window)
    }

    /// The text for a screen reader, which finds nothing in what is drawn.
    private func reading(_ window: DocumentWindowController) {
        let page = window.page
        let text = { page.accessibilityValue() as? String ?? "" }
        expect(page.accessibilityRole() == .textArea && page.accessibilitySelectedText() == "150", "the selection is read")
        expect(text().hasSuffix("Line 150") && !text().contains("Line 1\n"), "the page with it is read: \(text().prefix(20))")
        window.scroll(to: 0)
        wait { words(window.shown).first == "Line 1" }
        // ⌘↑ would go back to the page with the selection first.
        if let line = window.shown.lines.first, let piece = line.pieces.first {
            click(x: piece.x + 1, y: line.top + 8, count: 1, in: window)
        }
        expect(text().hasPrefix("Line 1\nLine 2\n"), "and the first page, line by line: \(text().prefix(20))")
        expect(page.accessibilitySelectedTextRange() == NSRange(location: 0, length: 0), "with the insertion point")
        let second = page.accessibilityRange(forLine: 1)
        expect(page.accessibilityString(for: second) == "Line 2\n" && page.accessibilityLine(for: 7) == 1, "its second line")
        page.setAccessibilitySelectedTextRange(NSRange(location: 7, length: 4))
        wait { page.accessibilitySelectedText() == "Line" }
        expect(page.accessibilitySelectedText() == "Line" && window.hasSelection, "selected by a reader")
        guard let place = window.shown.highlight.first, let screen = page.window else { return }
        let onScreen = screen.convertToScreen(page.convert(page.inView(place), to: nil))
        let given = page.accessibilityFrame(for: NSRange(location: 7, length: 4))
        expect(abs(given.minX - onScreen.minX) < 1 && abs(given.minY - onScreen.minY) < 1, "and where that is: \(given)")
        // A reader goes on without taking the selection along.
        let next = page.accessibilityFrame(for: NSRange(location: 14, length: 4))
        expect((-8..<1).contains(next.maxY - given.minY) && abs(next.width - given.width) < 1, "the word below it: \(next)")
        let under = page.accessibilityRange(for: NSPoint(x: next.minX + 1, y: next.midY))
        expect(under == NSRange(location: 14, length: 1), "and the letter at a place: \(under)")
        expect(page.isAccessibilitySelectorAllowed(#selector(NSAccessibilityProtocol.setAccessibilityValue(_:))), "a text to type in")
        readingOn(window)
    }

    /// Whoever listens gets more than the page, as reading aloud ends where the text does.
    private func readingOn(_ window: DocumentWindowController) {
        let page = window.page
        let listens = Voice.isOn
        Voice.isOn = { true }
        defer { Voice.isOn = listens }
        window.act { $0.key("document-start") }
        let text = { page.accessibilityValue() as? String ?? "" }
        expect(text().hasPrefix("Line 1\n") && text().hasSuffix("Line 150"), "all pages are read: \(text().suffix(20))")
        guard let at = text().range(of: "Line 120").map({ text()[..<$0.lowerBound].utf16.count }) else { return }
        let said = Voice.said
        page.setAccessibilitySelectedTextRange(NSRange(location: at, length: 0))
        wait { page.accessibilitySelectedTextRange().location == at }
        expect(page.place != "Page 1" && Voice.said == said, "the reader goes on without a word between: \(page.place), \(Voice.said)")
        expect(page.accessibilityInsertionPointLineNumber() == 119, "in its line: \(page.accessibilityInsertionPointLineNumber())")
        window.act { $0.key("document-start") }
        expect(Voice.said == "Page 1, Line 1", "by a key the place is said with its line: \(Voice.said)")
        // What a program that types for somebody puts there takes the place of only what is another text.
        page.setAccessibilityValue(text().replacingOccurrences(of: "Line 2\n", with: "Line two\n"))
        wait { text().contains("Line two\n") }
        expect(text().hasPrefix("Line 1\nLine two\nLine 3\n"), "another text for a line: \(text().prefix(24))")
        window.undo()
        expect(text().hasPrefix("Line 1\nLine 2\nLine 3\n"), "which is one step: \(text().prefix(24))")
    }

    /// What is said of a file that WriteThen cannot read.
    private func ofAnotherProgram() throws {
        let file = folder.appendingPathComponent("minutes.docx")
        try Data([0x50, 0x4b, 3, 4, 20, 0] + "word/document.xml".utf8).write(to: file)
        var told: [String?]?
        NSDocumentController.shared.openDocument(withContentsOf: file, display: true) { document, _, error in
            told = [document?.displayName, error?.localizedDescription, (error as NSError?)?.localizedRecoverySuggestion]
        }
        wait { told != nil }
        let right = told?[0] == nil && told?[1]?.contains("is a document of Word that cannot be read") == true && told?[2]?.contains("another copy") == true
        expect(right, "a damaged document of Word: \(told ?? [])")
    }

    /// What is asked of a text file, only where its lines do not tell whether they were broken by hand.
    private func lineEnds() {
        expect(TextFile.askLineBreaks("list.txt", "Milk\nBread\nApples") == false, "a list is not asked about")
        let note = "This is the first line of a note, which goes on in\nthe second."
        guard let lines = Session.lineBreaks(in: note) else { return expect(false, "the lines of a text") }
        let ends = LineEnds(lines)
        expect(lines.byHand == nil && ends.byHand, "a note is, and the likelier is chosen: \(lines)")
        ends.arrangedSubviews.compactMap { $0 as? NSButton }.first?.performClick(nil)
        expect(!ends.byHand, "and the other can be")
        ends.setFrameSize(ends.fittingSize)
        picture(ends, "12-line-ends")
    }

    /// Insert Date/Time… in Modern puts in the form that is chosen, and has that one first the next time.
    private func dates() {
        let (key, session, now) = ("DateForm", Session(measurer: Fonts.shared), Date())
        let kept = UserDefaults.standard.string(forKey: key)
        defer { UserDefaults.standard.set(kept, forKey: key) }
        UserDefaults.standard.removeObject(forKey: key)
        let buttons = { (choice: DateChoice) in choice.arrangedSubviews.compactMap { $0 as? NSButton } }
        // What the window showed last was an hour ago.
        session.setClock(now.addingTimeInterval(-3600))
        let choice = DateChoice(session, now: now)
        let forms = buttons(choice).map(\.title)
        expect(forms.count == 6 && buttons(choice)[0].state == .on, "the forms of a date: \(forms)")
        let minutes = [forms[3], forms[5]].map { $0.split(separator: ":").last?.prefix(2) }
        let hours = [forms[3], forms[5]].map { Int($0.split(separator: ":")[0]).map { $0 % 12 } }
        expect(minutes[0] == minutes[1] && hours[0] == hours[1], "the text and the marker have the same time: \(forms)")
        buttons(choice)[2].performClick(nil)
        choice.insert(in: session)
        expect(session.text(lineBreaks: false) == forms[2], "a date as text: \(session.text(lineBreaks: false))")
        expect(buttons(DateChoice(session)).first?.title == forms[2], "and that form comes first")
        UserDefaults.standard.set("short", forKey: key)
        expect(buttons(DateChoice(session)).first?.state == .on, "one that an older WriteThen has kept is not missed")
    }

    /// File ▸ Save As Default Document, a new document after it, and the way back.
    private func startingWith(_ controller: DocumentWindowController) throws {
        func made() throws -> [String] {
            let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
            defer { document.close() }
            guard let window = document.windowControllers.first as? DocumentWindowController else { return [] }
            expect(!document.isDocumentEdited && document.fileURL == nil, "a new document has no changes and no file")
            type("X", in: window)
            return words(window.shown)
        }
        func answer(_ code: NSApplication.ModalResponse) {
            choose("File", "Save As Default Document…", in: controller)
            guard let sheet = sheet(on: controller.window) else {
                return expect(false, "Save As Default Document asks")
            }
            end(sheet, code)
        }
        toStart(controller)
        let text = words(controller.shown)
        answer(.alertFirstButtonReturn)
        expect(try made() == ["X"], "Cancel keeps no default document")
        answer(.alertSecondButtonReturn)
        let after = try made()
        expect(after.first == "X" + text[0] && after.count == text.count, "a new document after it: \(after)")
        answer(.alertThirdButtonReturn)
        expect(try made() == ["X"], "Begin Empty Again")
        try paperOfTheRegion()
    }

    /// A new document and a text file's are on the paper that people have here, with their margins.
    private func paperOfTheRegion() throws {
        func margins(_ session: Session) -> [Double] {
            let (setup, ruler) = (session.pageSetup, session.format.ruler)
            return [setup.paperWidth, setup.paperHeight, ruler.left, ruler.right]
        }
        expect(margins(DefaultDocument.session()) == [612, 792, 72, 540], "US Letter: \(margins(DefaultDocument.session()))")
        let kept = Kept.preferences
        var usual = kept
        usual.centimetres = false
        Kept.preferences = usual
        Kept.region = "NL"
        defer { (Kept.region, Kept.preferences) = ("US", kept) }
        expect(Kept.preferences.centimetres, "and centimetres elsewhere")
        for session in [DefaultDocument.session(), DefaultDocument.session(text: "One\nTwo", lineBreaks: false)] {
            expect(margins(session) == [595, 842, 70, 524], "A4: \(margins(session))")
        }
    }

    /// The copy that is kept of a changed document, and what comes of one that a program left that was
    /// killed. One run cannot kill itself: it puts the same files there, which nobody holds.
    private func recovering() throws {
        let (documents, files) = (NSDocumentController.shared, FileManager.default)
        documents.autosavingDelay = 0.5
        defer { documents.autosavingDelay = Recovery.delay }
        let place = folder.appendingPathComponent("recovering", isDirectory: true)
        try? files.removeItem(at: place)
        try files.createDirectory(at: place, withIntermediateDirectories: true)
        let file = place.appendingPathComponent("unsaved.wn")
        let written = Session(measurer: Fonts.shared)
        written.type("As it was saved.")
        try written.file.write(to: file)
        let before = try Data(contentsOf: file)

        let document = try Document(contentsOf: file, ofType: Document.writeNow)
        document.makeWindowControllers()
        documents.addDocument(document)
        document.showWindows()
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        wait()
        expect(document.copy == nil, "a document without changes has no copy")
        toStart(controller)
        type("Not saved. ", in: controller)
        wait { document.autosavedContentsFileURL != nil }
        guard let copy = document.copy, copy.url == document.autosavedContentsFileURL else {
            return expect(false, "a changed document has a copy")
        }
        let modes = try [Recovery.folder, copy.url].map { try files.attributesOfItem(atPath: $0.path)[.posixPermissions] as? Int }
        expect(modes == [0o700, 0o600], "a copy, for the user alone: \(modes)")
        expect(try Data(contentsOf: file) == before && files.contentsOfDirectory(atPath: place.path) == ["unsaved.wn"], "the file is as it was, and alone")
        expect(document.isDocumentEdited && controller.session.revertItem == .saved, "the document is still a changed one")
        let known = copy.url.deletingPathExtension().appendingPathExtension("json")
        let (left, about) = (try Data(contentsOf: copy.url), try Data(contentsOf: known))
        type("More. ", in: controller)
        wait { (try? Data(contentsOf: copy.url)) != left }
        expect(try Data(contentsOf: copy.url) != left, "a new copy after more changes")
        var exported = false
        document.save(to: place.appendingPathComponent("unsaved.txt"), ofType: Document.Format.text.rawValue, for: .saveAsOperation) { _ in
            exported = true
        }
        wait { exported }
        expect(exported && document.isDocumentEdited && files.fileExists(atPath: copy.url.path), "which stays when the text is saved elsewhere")
        choose("File", "Revert to Saved", in: controller)
        expect(!document.isDocumentEdited && !files.fileExists(atPath: copy.url.path), "no copy once nothing is unsaved")
        type("Given up. ", in: controller)
        wait { document.autosavedContentsFileURL != nil }
        document.close()
        wait { !files.fileExists(atPath: copy.url.path) }
        let there = try files.contentsOfDirectory(atPath: Recovery.folder.path)
        expect(document.copy == nil && !there.contains(copy.url.lastPathComponent), "nor of what was given up")

        /// Opens what such a program left: the document, its window and the question.
        func back(_ name: String, of other: (Data, Data)? = nil) throws -> (Document, DocumentWindowController, NSWindow)? {
            let url = Recovery.folder.appendingPathComponent(name).appendingPathExtension("wn")
            let (left, about) = other ?? (left, about)
            try left.write(to: url)
            try about.write(to: Recovery.folder.appendingPathComponent(name).appendingPathExtension("json"))
            Recovery.bringBack()
            let found = { documents.documents.first { ($0 as? Document)?.copy?.url.lastPathComponent == url.lastPathComponent } }
            wait { found()?.windowControllers.first?.window?.attachedSheet != nil }
            guard let document = found() as? Document, let sheet = document.windowControllers.first?.window?.attachedSheet,
                let controller = document.windowControllers.first as? DocumentWindowController
            else {
                expect(false, "\(name): it is brought back, with a message")
                return nil
            }
            expect(text(sheet.contentView).contains("“\(document.displayName!)” was brought back as it was "), "\(name): it says so")
            return (document, controller, sheet)
        }
        func text(_ view: NSView?) -> String {
            ((view as? NSTextField)?.stringValue ?? "") + (view?.subviews ?? []).map(text).joined(separator: " ")
        }
        guard let (first, window, sheet) = try back("killed") else { return }
        wait()
        shot(window.window, "9-brought-back")
        picture(sheet.contentView, "9-brought-back-question")
        window.window?.endSheet(sheet, returnCode: .alertFirstButtonReturn)
        expect(first.fileURL?.lastPathComponent == "unsaved.wn" && first.isDocumentEdited, "with its file, and changed")
        expect(words(window.shown).first == "Not saved. As it was saved.", "with what was typed: \(words(window.shown))")
        expect(window.session.revertItem == .saved, "and Revert to Saved")
        // Saved as the copy has it, that copy would be of no use, and would not come back below.
        toStart(window)
        type("Later. ", in: window)
        save(first, to: file)
        expect(!first.isDocumentEdited && first.copy == nil, "saved, and the copy is gone")
        expect(try Data(contentsOf: file) != before, "in its file")
        first.close()

        // That file has been changed since that copy was made.
        guard let (second, other, question) = try back("moved") else { return }
        expect(second.fileURL == nil && second.isDocumentEdited, "without its file, which is not what it was: \(second.displayName!)")
        expect(other.session.revertItem == .none, "and never saved")
        expect(text(question.contentView).contains("Save asks for a name."), "which it says too")
        other.window?.endSheet(question, returnCode: .alertFirstButtonReturn)
        wait()
        expect(documents.documents.contains(second) && second.isDocumentEdited, "it stays until it is closed")
        second.close()
        let names = try files.contentsOfDirectory(atPath: Recovery.folder.path)
        expect(!names.contains("moved.wn") && !names.contains("moved.json"), "and its copy goes then: \(names)")

        // One of Word goes on in its .docx, and what would be lost there is asked about after that too.
        let docx = try commented("of word")
        guard let (third, letter, _) = try ofWord(docx) else { return }
        type("Not saved. ", in: letter)
        wait { third.autosavedContentsFileURL != nil }
        guard let copied = third.copy?.url else { return expect(false, "a document of Word has a copy") }
        let kept = (try Data(contentsOf: copied), try Data(contentsOf: copied.deletingPathExtension().appendingPathExtension("json")))
        third.updateChangeCount(.changeCleared)
        third.close()
        guard let (fourth, brought, message) = try back("word", of: kept), let screen = brought.window else { return }
        end(message, .alertFirstButtonReturn)
        expect(fourth.fileURL?.lastPathComponent == "of word.docx" && fourth.isDocumentEdited, "a document of Word with its file, and changed")
        fourth.save(nil)
        guard let lost = self.sheet(on: screen) else { return expect(false, "it is asked what would be lost") }
        expect(text(lost.contentView).contains("1 comment and the tracked changes"), "with what the copy does not have")
        end(lost, .alertSecondButtonReturn)
        wait { !fourth.isDocumentEdited }
        let now = try Data(contentsOf: docx)
        expect(!fourth.isDocumentEdited && now.starts(with: Data("PK".utf8)), "saved as a document of Word")
        fourth.close()

        // Another program writes the file before there is a copy: it is not what the document was read from.
        let fifth = try Document(contentsOf: file, ofType: Document.writeNow)
        fifth.makeWindowControllers()
        documents.addDocument(fifth)
        fifth.showWindows()
        guard let last = fifth.windowControllers.first as? DocumentWindowController else { return }
        sleep(1)
        try Data("by another program".utf8).write(to: file)
        type("Not saved. ", in: last)
        wait { fifth.autosavedContentsFileURL != nil }
        expect(fifth.copy?.about.file.map { $0.same == nil } == true, "a copy that knows that its file has changed")
        fifth.updateChangeCount(.changeCleared)
        fifth.close()
    }

    private func save(_ document: Document, to file: URL) {
        var saved = false
        document.save(to: file, ofType: Document.writeNow, for: .saveOperation) { error in
            self.expect(error == nil, "saved: \(error?.localizedDescription ?? "")")
            saved = true
        }
        let limit = Date(timeIntervalSinceNow: 10)
        while !saved, Date() < limit { RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.05)) }
    }

    /// F5, the key of the style "Quotation", and F1, which is Undo.
    private func styleKeys(_ controller: DocumentWindowController) {
        controller.act { $0.newParagraphStyle() }
        let taken = controller.session.styleKeys.compactMap { $0 }.filter { $0.taken == true }.map(\.label)
        expect(taken == ["F5"], "another style cannot have its key: \(taken)")
        let from = titles(in: Panels.style.panel.contentView).filter { $0.contains("instead of") }
        let expected = ["⌘0 (instead of Zoom to 100%)", "⇧⌘S (instead of Save As)", "F7 (instead of Check Spelling)"]
        expect(from == expected, "and it is said what a key is taken from: \(from)")
        controller.act { $0.key("alt+period") }
        controller.act { $0.setParagraphStyle(1) }
        expect(controller.styleBar.titles == ["Body Style", "No Character Style"], "another style: \(controller.styleBar.titles)")
        press("F5", .f5, in: controller)
        expect(controller.styleBar.titles == ["Quotation", "No Character Style"], "F5 applies its style: \(controller.styleBar.titles)")
        press("F1", .f1, in: controller)
        expect(controller.styleBar.titles == ["Body Style", "No Character Style"], "F1 undoes it: \(controller.styleBar.titles)")
        press("F5", .f5, in: controller)
    }

    /// What the pop-ups in a view have.
    private func titles(in view: NSView?) -> [String] {
        (view as? NSPopUpButton)?.itemTitles ?? (view?.subviews ?? []).flatMap { titles(in: $0) }
    }

    /// ⌘Z goes back to the view a step was chosen in, and Redo to the one it was made in.
    private func undoElsewhere(_ controller: DocumentWindowController) {
        // An insertion point: with a selection there is no new footnote.
        controller.act { $0.key("Left") }
        let text = words(controller.shown)
        choose("Format", "Insert New Footnote", in: controller)
        expect(controller.session.undoItem == "Undo Insert", "a new footnote is a step")
        expect(controller.shown.view == .footnotes, "and shows")
        controller.act { $0.key("alt+z") }
        expect(controller.shown.view == .document && words(controller.shown) == text, "⌘Z: the main text without it")
        controller.redo()
        expect(controller.shown.view == .footnotes, "⇧⌘Z: the note")
        controller.act { $0.key("alt+z") }
    }

    /// In a new document: what goes with deleted text is said first, and Return does not delete it.
    private func asksFirst() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window
        else { return }
        controller.act { $0.type("Alpha") }
        choose("Format", "Insert New Footnote", in: controller)
        controller.act { $0.type("Note") }
        backToTheText(in: controller)
        for deletes in [false, true] {
            controller.act { $0.key("alt+a") }
            controller.act { $0.key("BackSpace") }
            let said = controller.shown.alert
            expect(said == "This also deletes the footnote that belongs to this text.", "a note goes too: \(said ?? "nothing")")
            wait { window.attachedSheet != nil }
            guard let sheet = window.attachedSheet else { return expect(false, "and it is asked") }
            picture(sheet.contentView, "6-deletes-note")
            let answers = buttons(in: sheet.contentView)
            expect(answers.map(\.title) == ["Cancel", "Delete"], "with Cancel first: \(answers.map(\.title))")
            expect(!answers.contains { $0.title == "Delete" && $0.keyEquivalent == "\r" }, "Return does not delete")
            window.endSheet(sheet, returnCode: deletes ? .alertSecondButtonReturn : .alertFirstButtonReturn)
            wait { window.attachedSheet == nil }
            let left = words(controller.shown).joined()
            expect(left.contains("Alpha") == !deletes, "\(deletes ? "deleted" : "still there"): \(left)")
        }
        document.close()
    }

    /// In a new document: a line between two columns is dragged, and a new column gets its room from the others.
    private func columns() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        controller.act { $0.insertTable(format: 1, columns: 3, rows: 1) }
        expect(controller.session.chosenCells == 1, "a new table begins in its first cell")
        type("One", in: controller)
        // Three clicks colour that line, and nothing of the one below it.
        controller.act { $0.key("Down") }
        type("Alpha\rBravo", in: controller)
        if let line = controller.shown.lines.first(where: { $0.pieces.first?.text == "Alpha" }) {
            click(x: line.pieces[0].x + 8, y: line.top + 6, count: 3, in: controller)
            let coloured = controller.shown.highlight.map(\.y)
            expect(coloured == [line.top], "three clicks: \(coloured), the line at \(line.top)")
        }
        let lines = { controller.shown.columns.map(\.x) }
        let before = lines()
        guard before.count == 3, let line = controller.shown.columns.first else {
            return expect(false, "lines to drag: \(before)")
        }
        let page = controller.page
        let mouse = { (kind: NSEvent.EventType, by: Double) in
            NSEvent.mouseEvent(
                with: kind, location: page.convert(page.inView(NSPoint(x: line.x + 2 + by, y: line.y + 4)), to: nil),
                modifierFlags: [], timestamp: 0, windowNumber: controller.window?.windowNumber ?? 0, context: nil, eventNumber: 0,
                clickCount: 1, pressure: 1)!
        }
        page.mouseDown(with: mouse(.leftMouseDown, 0))
        page.mouseDragged(with: mouse(.leftMouseDragged, 40))
        picture(controller, "6-column")
        page.mouseUp(with: mouse(.leftMouseUp, 40))
        expect(lines() == [before[0] + 40, before[1], before[2]], "the line is where it was dragged: \(before), \(lines())")
        expect(controller.session.undoItem == "Undo Set Column Width", "a step: \(controller.session.undoItem)")
        controller.act { $0.use(.addColumns) }
        let now = lines()
        expect(controller.shown.alert == nil && now.count == 4 && now[3] <= before[2] + 2, "one more column: \(now)")
    }

    /// In a new document: cells are joined, but not over one that reaches further.
    private func joinedCells() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        // Panels belong to the window in front, which AppKit does not make it while another program is.
        controller.comeToFront()
        controller.act { $0.insertTable(format: 1, columns: 2, rows: 3) }
        for text in ["A1", "B1", "A2", "B2", "A3"] {
            type(text, in: controller)
            controller.act { $0.key("Tab") }
        }
        type("B3", in: controller)
        let texts = { controller.shown.lines.compactMap { $0.pieces.first?.text } }
        let drag = { (from: String, to: String) in
            let places = [from, to].compactMap { text in controller.shown.lines.first { $0.pieces.first?.text == text } }
            guard places.count == 2 else { return self.expect(false, "\(from) and \(to) in \(texts())") }
            controller.act {
                $0.click(x: places[0].pieces[0].x + 2, y: places[0].top + 5, count: 1)
                $0.extend(x: places[1].pieces[0].x + 2, y: places[1].top + 5)
                $0.release()
            }
        }
        let state = { () -> [Bool] in
            let button = self.buttons(in: Panels.table.panel.contentView).first { $0.tag == Int(Session.TableTool.join.rawValue) }
            return [controller.session.canJoin, button?.isEnabled ?? false]
        }
        expect(state() == [false, false], "one cell is not joined: \(state())")
        drag("A2", "B2")
        expect(state() == [true, true], "two are: \(state())")
        controller.act { $0.use(.join) }
        drag("A1", "A3")
        expect(controller.session.chosenCells == 2 && state() == [false, false], "not over a third: \(state())")
        controller.act { $0.use(.join) }
        expect(texts() == ["A1", "B1", "A2", "B2", "A3", "B3"], "all cells are there: \(texts())")
    }

    /// The buttons with a title, in their order in the view.
    func buttons(in view: NSView?) -> [NSButton] {
        (view?.subviews ?? []).flatMap { ($0 as? NSButton).map { [$0] } ?? buttons(in: $0) }
            .filter { !$0.title.isEmpty && !$0.isHidden && $0.bezelStyle != .helpButton }
    }

    /// In a new document: a header's table is typed in, and a header and a footer change together.
    private func bands() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        // Panels belong to the window in front, which AppKit does not make it while another program is.
        controller.comeToFront()
        type("Text", in: controller)
        choose("Format", "Insert New Header", in: controller)
        type("Head\r", in: controller)
        controller.act { $0.insertTable(format: 1, columns: 2, rows: 1) }
        expect(Panels.table.isOpen, "the table palette in a header")
        type("one\ttwo", in: controller)
        let shown = { self.words(controller.shown).filter { !$0.isEmpty } }
        expect(shown() == ["Head", "one", "two"], "a header's cells: \(shown())")
        backToTheText(in: controller)
        expect(!Panels.table.isOpen && shown() == ["Text"], "no palette in the text: \(shown())")
        choose("Format", "Insert New Footer", in: controller)
        type("Foot", in: controller)
        controller.act { $0.key("alt+a") }
        choose("Style", "Bold", in: controller)
        // Bold leaves a table in the selection as it is.
        let bold = controller.shown.lines.flatMap(\.pieces).filter { !$0.text.isEmpty && $0.style == .bold }.map(\.text)
        expect(bold == ["Head", "Foot"], "header and footer in bold: \(bold)")
        // A double click on a header on the page opens it.
        backToTheText(in: controller)
        let head = controller.shown.decorations.first { $0.pieces.first?.text == "Head" }
        guard let head else { return expect(false, "the header shows on the page") }
        click(x: head.pieces[0].x + 4, y: head.top + 8, count: 2, in: controller)
        type("er", in: controller)
        // It goes to the end, below the table; the lines of cells come after a story's own.
        expect(shown() == ["Head", "er", "one", "two", "Foot"], "the header is open: \(shown())")
        document.close()
    }

    /// The items that are dimmed, and the view that is ticked, as in WriteNow (spec/menus.md, "Dimmed items").
    private func dimmed() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else { return }
        let items = { (menu: String) in MainMenu.shared.bar.item(withTitle: menu)?.submenu?.items ?? [] }
        let off = { (menu: String) in
            items(menu).filter { item in
                if item is CommandItem { return !controller.validateMenuItem(item) }
                return item.action != nil && controller.page.responds(to: item.action) && !controller.page.validateMenuItem(item)
            }.map(\.title)
        }
        type("Text", in: controller)
        let (edit, breaks) = (off("Edit"), ["Page Break", "Column Break", "Keep on Same Page", "Allow to Cross Page"])
        expect(edit == ["Redo", "Cut", "Copy", "Clear", "Change Case…"], "off without a selection: \(edit)")
        expect(off("Format") == ["Table to Text"], "off in the text: \(off("Format"))")
        expect(off("View") == ["Header/Footer View", "Footnote View"], "views without anything: \(off("View"))")
        controller.act { $0.key("alt+a") }
        expect(off("Edit") == ["Redo"], "off with a selection: \(off("Edit"))")
        // Nothing may take a style away under its dialog. That is there for the document in front.
        controller.comeToFront()
        controller.act { $0.newParagraphStyle() }
        expect(off("Edit").contains("Undo Typing"), "no Undo with a style's dialog: \(off("Edit"))")
        let custom = off("Custom")
        expect(custom.contains("Edit/Delete Style…") && custom.contains("Import Styles…"), "nor in Custom: \(custom)")
        press("F1", .f1, in: controller)
        let (item, open) = (controller.session.undoItem, Panels.style.isOpen)
        expect(item == "Undo Typing" && open, "and F1 undoes nothing: \(item), the dialog is open: \(open)")
        controller.act { $0.key("alt+period") }
        choose("Format", "Insert New Header", in: controller)
        let new = ["Insert New Header", "Insert New Footer", "Insert New Footnote", "Table to Text"]
        expect(off("Format") == new + breaks, "off in a header: \(off("Format"))")
        expect(off("File").contains("Page Setup…"), "and in the File menu: \(off("File"))")
        expect(off("View") == ["Footnote View", "Go to Page…"], "and in the View menu: \(off("View"))")
        let ticked = items("View").filter { $0.state == .on }.map(\.title)
        expect(ticked == ["Header/Footer View"], "the view: \(ticked)")
        expect(controller.session.count.of == .headers, "what is counted there")
    }

    /// What is typed after a dialog, a panel or another document had the keyboard is a step of its own.
    private func steps(_ controller: DocumentWindowController) {
        let text = words(controller.shown)
        type("x", in: controller)
        let typed = words(controller.shown)
        NotificationCenter.default.post(name: NSWindow.didBecomeKeyNotification, object: Panels.find.panel)
        type("y", in: controller)
        controller.undo()
        expect(words(controller.shown) == typed, "⌘Z takes back what was typed after the panel")
        controller.act { $0.key("BackSpace") }
        expect(words(controller.shown) == text, "and leaves what was typed before it")
    }

    /// Format ▸ Space Between Paragraphs…: the lines go apart, with the highlight between them; what differs is empty
    /// and stays; a style has it too, and Classic no command for it.
    private func paragraphSpace() throws {
        let (look, command) = (Look.isClassic, "Space Between Paragraphs…")
        defer { Look.isClassic = look }
        Look.isClassic = false
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window
        else { return expect(false, "a document has a window") }
        controller.comeToFront()
        func all(_ view: NSView?) -> [NSView] { view.map { [$0] + $0.subviews.flatMap(all) } ?? [] }
        /// Types in the dialog's two fields and answers OK, and Cancel where it `stays` then: what they had.
        func ask(_ typed: [String?], _ name: String, stays: Bool = false) -> [String] {
            choose("Format", command, in: controller)
            wait { window.attachedSheet != nil }
            guard let sheet = window.attachedSheet else { return ["no sheet"] }
            picture(sheet.contentView, name)
            let parts = all(sheet.contentView)
            let fields = parts.compactMap { $0 as? NSTextField }.filter(\.isEditable)
            let buttons = parts.compactMap { $0 as? NSButton }
            let had = fields.map(\.stringValue)
            for (field, text) in zip(fields, typed) {
                guard let text else { continue }
                sheet.makeFirstResponder(field)
                (sheet.firstResponder as? NSTextView)?.selectAll(nil)
                (sheet.firstResponder as? NSTextView)?.insertText(text, replacementRange: NSRange(location: NSNotFound, length: 0))
            }
            buttons.first { $0.title == "OK" }?.performClick(nil)
            if stays {
                wait()
                expect(window.attachedSheet === sheet, "\(typed) is refused")
                buttons.first { $0.title == "Cancel" }?.performClick(nil)
            }
            wait { window.attachedSheet == nil }
            return had
        }
        let tops = { controller.shown.lines.map { $0.top - controller.shown.lines[0].top } }
        type("One\rTwo\rThree", in: controller)
        expect(ask(["6,5"], "space-1-sheet") == ["0", "0"], "none at first")
        expect(tops() == [0, 16, 39], "seven points above the last: \(tops())")
        expect(controller.session.undoItem == "Undo Ruler Change", "Undo has its name: \(controller.session.undoItem)")
        controller.act { $0.key("alt+a") }
        let had = ask([nil, "10"], "space-2-sheet")
        expect(had == ["", "0"], "what differs is empty: \(had)")
        expect(tops() == [0, 26, 52], "ten below each: \(tops())")
        expect(controller.session.paragraphSpace == ParagraphSpace(above: nil, below: 10, none: false), "and what differs stays")
        let marked = controller.shown.highlight.map(\.height)
        expect(marked == [16, 10, 16, 10, 16], "the highlight goes on between them: \(marked)")
        picture(controller, "space-3-highlight")
        // None within a style, as a file can have it, stays when the rest is changed.
        controller.act { $0.setParagraphSpace(ParagraphSpace(above: nil, below: nil, none: true)) }
        _ = ask([nil, "9"], "space-4-sheet")
        expect(controller.session.paragraphSpace == ParagraphSpace(above: nil, below: 9, none: true), "none within a style stays")
        for _ in 1...2 { controller.act { $0.key("alt+z") } }
        let step = controller.session.undoItem
        controller.act { $0.key("Right") }
        _ = ask([], "space-4-sheet")
        expect(controller.session.undoItem == step, "nothing changed is no step: \(controller.session.undoItem)")
        _ = ask([nil, "2000"], "space-4-sheet", stays: true)
        _ = ask([nil, "1.234,5"], "space-4-sheet", stays: true)
        expect(window.attachedSheet == nil && tops() == [0, 26, 52], "and Cancel leaves all as it is: \(tops())")

        controller.act { $0.newParagraphStyle() }
        let format = MainMenu.shared.bar.items.first { $0.name == "Format" }?.submenu?.items ?? []
        let on = { format.filter { $0 is CommandItem && controller.validateMenuItem($0) }.map(\.name) }
        expect(on() == [command], "a paragraph style is defined with it: \(on())")
        _ = ask([nil, "8"], "space-5-sheet")
        let definition = (controller.session.styles.dialog?.definition ?? []).compactMap { $0 }
        expect(definition.contains("Space below = 8 pt."), "the style has it: \(definition)")
        controller.act { $0.key("alt+period") }
        controller.act { $0.newCharacterStyle() }
        expect(on().isEmpty, "a character style is not: \(on())")
        controller.act { $0.key("alt+period") }

        Look.isClassic = true
        expect(format.first { $0.name == command }?.isHidden == true, "Classic has no command for it")
        expect(tops() == [0, 26, 52], "and shows it: \(tops())")
        controller.act { $0.key("alt+a") }
        picture(controller, "space-6-classic")
    }

    /// A drag held still below the window goes on to the end of the text, until it is let go.
    private func heldDrag() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController,
            let shown = controller.page.enclosingScrollView?.contentView
        else { return }
        let page = controller.page
        controller.act { session in for _ in 0..<80 { session.key("Return") } }
        controller.act { $0.key("Home") }
        let mouse = { (kind: NSEvent.EventType, y: Double) in
            NSEvent.mouseEvent(
                with: kind, location: page.convert(NSPoint(x: page.paperLeft + 100, y: y), to: nil), modifierFlags: [], timestamp: 0,
                windowNumber: controller.window?.windowNumber ?? 0, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
        }
        page.mouseDown(with: mouse(.leftMouseDown, 120))
        page.mouseDragged(with: mouse(.leftMouseDragged, shown.bounds.maxY + 5))
        let first = controller.top
        wait { controller.top > first + 400 }
        expect(controller.top > first + 400, "a drag held below the window scrolls on: \(first), \(controller.top)")
        page.mouseUp(with: mouse(.leftMouseUp, shown.bounds.maxY + 5))
        let last = controller.top
        wait()
        expect(controller.top == last, "until it is let go")
    }

    func type(_ text: String, in controller: DocumentWindowController) {
        for character in text {
            press(String(character), character == "\r" ? .carriageReturn : character == "\t" ? .tab : nil, in: controller)
        }
    }

    private func press(_ name: String, _ key: NSEvent.SpecialKey?, in controller: DocumentWindowController) {
        send(.keyDown, name, key, in: controller)
        send(.keyUp, name, key, in: controller)
    }

    private func send(
        _ kind: NSEvent.EventType, _ name: String, _ key: NSEvent.SpecialKey?,
        at time: TimeInterval = ProcessInfo.processInfo.systemUptime, in controller: DocumentWindowController
    ) {
        let typed = key.map { String($0.unicodeScalar) } ?? name
        let event = NSEvent.keyEvent(
            with: kind, location: .zero, modifierFlags: [], timestamp: time,
            windowNumber: controller.window?.windowNumber ?? 0, context: nil, characters: typed,
            charactersIgnoringModifiers: typed, isARepeat: false, keyCode: 0)
        guard let event else { return }
        if kind == .keyDown { controller.page.keyDown(with: event) } else { controller.page.keyUp(with: event) }
    }

    func click(x: Double, y: Double, count: Int, in controller: DocumentWindowController) {
        let page = controller.page
        let place = page.convert(page.inView(NSPoint(x: x, y: y)), to: nil)
        for clicks in 1...count {
            for kind: NSEvent.EventType in [.leftMouseDown, .leftMouseUp] {
                let event = NSEvent.mouseEvent(
                    with: kind, location: place, modifierFlags: [], timestamp: 0,
                    windowNumber: controller.window?.windowNumber ?? 0, context: nil, eventNumber: 0, clickCount: clicks,
                    pressure: 1)
                guard let event else { continue }
                if kind == .leftMouseDown { page.mouseDown(with: event) } else { page.mouseUp(with: event) }
            }
        }
    }

    func choose(_ menu: String, _ title: String, in controller: DocumentWindowController) {
        let items = MainMenu.shared.bar.items.first { $0.name == menu }?.submenu?.items ?? []
        items.forEach { _ = controller.validateMenuItem($0) }
        guard let item = items.first(where: { $0.name == title }) as? CommandItem else {
            return expect(false, "\(menu) has \(title)")
        }
        controller.runCommand(item)
    }

    /// The first command of View, which tells the way back in Modern.
    func backToTheText(in controller: DocumentWindowController) {
        choose("View", Look.isClassic ? "Document View" : "Back to the Text", in: controller)
    }

    func picture(_ controller: DocumentWindowController, _ name: String) {
        picture(controller.window?.contentView, name)
    }

    func picture(_ content: NSView?, _ name: String) {
        guard let content, let image = content.bitmapImageRepForCachingDisplay(in: content.bounds)
        else { return expect(false, "a picture of \(name)") }
        content.layoutSubtreeIfNeeded()
        content.cacheDisplay(in: content.bounds, to: image)
        try? image.representation(using: .png, properties: [:])?.write(to: folder.appendingPathComponent("\(name).png"))
        namesAll(in: content.window, name)
        speaks(content, name)
    }
}
