import AppKit
import Core

/// What a program for the Mac is expected to do today: files dragged onto its text, a menu at the pointer, many steps
/// to undo, and keys. Classic has only the first.
extension SelfTest {
    /// Something dragged over a window by the mouse, as AppKit tells a view of it.
    private final class Drag: NSObject, NSDraggingInfo {
        let draggingPasteboard = NSPasteboard.withUniqueName()
        let draggingDestinationWindow: NSWindow?
        var draggingLocation = NSPoint.zero
        var draggingSourceOperationMask: NSDragOperation = [.copy, .generic, .link, .move]

        init(_ things: [NSPasteboardWriting], over window: NSWindow?) {
            draggingDestinationWindow = window
            super.init()
            draggingPasteboard.clearContents()
            draggingPasteboard.writeObjects(things)
        }

        deinit { draggingPasteboard.releaseGlobally() }

        var draggedImageLocation: NSPoint { draggingLocation }
        var draggedImage: NSImage? { nil }
        var draggingSource: Any? { nil }
        var draggingSequenceNumber: Int { 1 }
        var draggingFormation = NSDraggingFormation.default
        var animatesToDestination = false
        var numberOfValidItemsForDrop = 1
        var springLoadingHighlight: NSSpringLoadingHighlight { .none }
        func slideDraggedImage(to screenPoint: NSPoint) {}
        func resetSpringLoading() {}
        func enumerateDraggingItems(
            options: NSDraggingItemEnumerationOptions, for view: NSView?, classes: [AnyClass],
            searchOptions: [NSPasteboard.ReadingOptionKey: Any], using block: (NSDraggingItem, Int, UnsafeMutablePointer<ObjCBool>) -> Void
        ) {}
    }

    /// A picture of one colour.
    private func plain(_ colour: NSColor) -> NSImage {
        NSImage(size: NSSize(width: 40, height: 30), flipped: false) {
            colour.setFill()
            $0.fill()
            return true
        }
    }

    /// Pictures' files that were copied in the Finder, which puts their names beside them, and a photograph that a
    /// telephone made on its side.
    private func pasting(_ files: [URL], in controller: DocumentWindowController) throws {
        let graphics = { controller.shown.lines.prefix(1).flatMap(\.pieces).compactMap(\.graphic) }
        let sizes = { graphics().map { [$0.frame[3] - $0.frame[1], $0.frame[2] - $0.frame[0]] } }
        let text = { controller.session.reading.text.replacingOccurrences(of: "[picture]".said, with: "") }
        let (before, words) = (graphics().count, text())
        let toStart = {
            controller.act { session in ["alt+a", "Left"].forEach { session.key($0) } }
        }
        let board = NSPasteboard.general
        board.clearContents()
        board.writeObjects(files.map { file in
            let item = NSPasteboardItem()
            item.setString(file.absoluteString, forType: .fileURL)
            item.setString(file.lastPathComponent, forType: .string)
            return item
        })
        toStart()
        controller.paste()
        expect(graphics().count == before + 2, "copied files are pasted as pictures: \(sizes())")
        expect(text() == words, "and not as their names: \(text())")

        // Red over blue, and to be turned to the right.
        let two = NSImage(size: NSSize(width: 60, height: 40), flipped: false) { all in
            NSColor.blue.setFill()
            all.fill()
            NSColor.red.setFill()
            NSRect(x: 0, y: 20, width: 60, height: 20).fill()
            return true
        }
        let photo = folder.appendingPathComponent("photograph.jpg")
        guard let lying = two.cgImage(forProposedRect: nil, context: nil, hints: nil),
            let file = CGImageDestinationCreateWithURL(photo as CFURL, "public.jpeg" as CFString, 1, nil)
        else { return expect(false, "a photograph is made") }
        CGImageDestinationAddImage(file, lying, [kCGImagePropertyOrientation: 6] as CFDictionary)
        expect(CGImageDestinationFinalize(file), "a photograph is written")
        toStart()
        controller.insert(photo)
        guard let first = graphics().first, let size = sizes().first else { return expect(false, "the photograph is there") }
        expect(size[0] * 3 == size[1] * 2, "a photograph stands upright: \(size)")
        let shown = DrawnPicture(first.id, of: controller.session)?.image(first)
        let red = { (part: Double) -> Double in
            guard let shown else { return -1 }
            let dot = shown.colorAt(x: Int(Double(shown.pixelsWide) * part), y: shown.pixelsHigh / 2)
            return Double(dot?.redComponent ?? -1)
        }
        expect(red(0.2) < 0.3 && red(0.8) > 0.7, "its top is at the right: \(red(0.2)), \(red(0.8))")
        // Classic has one step.
        if Look.isClassic { return }
        for _ in 0..<3 { controller.act { $0.key("alt+z") } }
        expect(graphics().count == before, "each is a step to undo: \(sizes())")
    }

    /// Pictures and documents from other programs, dragged onto the text, in the look there is now.
    func dropping() throws {
        let documents = NSDocumentController.shared
        let document = try documents.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else {
            return expect(false, "a document has a window")
        }
        let (page, look) = (controller.page, Look.isClassic ? "Classic" : "Modern")
        // So large that the first lines are not at its edge, where the text would go on.
        controller.window?.setContentSize(NSSize(width: 760, height: 620))
        controller.choose(.percent(100))
        controller.act { $0.type("Dear reader,\rThe second line") }
        controller.scroll(to: 0)
        let letter = folder.appendingPathComponent("dragged letter.wn")
        try document.data(ofType: Document.writeNow).write(to: letter)
        let files = try [("first", NSColor.red), ("second", NSColor.blue)].map { name, colour in
            let file = folder.appendingPathComponent("dragged \(name).png")
            let image = plain(colour).tiffRepresentation.flatMap { NSBitmapImageRep(data: $0) }
            try image?.representation(using: .png, properties: [:])?.write(to: file)
            return file
        }
        /// What the first two lines hold: a picture is a P.
        let lines = {
            controller.shown.lines.prefix(2).map { $0.pieces.map { $0.graphic == nil ? $0.text : "P" }.joined() }
        }
        let place = { (x: Double, line: Int) -> NSPoint in
            page.convert(page.inView(NSPoint(x: x, y: controller.shown.lines[line].top + 8)), to: nil)
        }

        // While it is dragged the mark is where it goes, and nothing has changed yet.
        let one = Drag([files[0] as NSURL], over: controller.window)
        let caret = controller.shown.caret
        one.draggingLocation = place(500, 1)
        expect(page.draggingEntered(one) == .copy, "\(look): a picture's file may be dropped")
        expect(page.landing == caret, "at a line's end it shows there: \(String(describing: page.landing))")
        one.draggingLocation = place(500, 0)
        expect(page.draggingUpdated(one) == .copy, "and it goes along")
        let first = controller.shown.lines[0]
        guard let landing = page.landing else { return expect(false, "to the first line") }
        expect(landing.y >= first.top - 1 && landing.bottom <= first.top + first.height + 1, "to the first line: \(landing)")
        expect(controller.shown.caret == caret && lines() == ["Dear reader,", "The second line"], "nothing changes before: \(lines())")
        picture(controller, "7-dragged-\(look)")
        page.draggingExited(one)
        expect(page.landing == nil && page.dragged == nil, "it goes again with what is dragged")

        // Let go, it is there, and the insertion point behind it.
        _ = page.draggingEntered(one)
        expect(page.performDragOperation(one), "let go")
        expect(page.landing == nil, "the mark goes")
        wait { lines()[0].contains("P") }
        type("!", in: controller)
        expect(lines()[0] == "Dear reader,P!", "the picture is at its place: \(lines())")

        // Two at once, and a document among them.
        let several = Drag((files + [letter]).map { $0 as NSURL }, over: controller.window)
        several.draggingLocation = place(first.pieces[0].x - 20, 0)
        expect(page.draggingEntered(several) == .copy && page.performDragOperation(several), "several files")
        let opened = { documents.documents.first { $0.fileURL?.lastPathComponent == letter.lastPathComponent } }
        wait { opened() != nil }
        expect(lines()[0] == "PPDear reader,P!", "one behind the other: \(lines())")
        expect(opened()?.windowControllers.isEmpty == false, "and the document opens")
        opened()?.close()

        // From a page in a browser it is no file; and a document alone goes nowhere in the text.
        let image = Drag([plain(.green)], over: controller.window)
        image.draggingLocation = place(500, 0)
        image.draggingSourceOperationMask = [.copy]
        expect(page.draggingEntered(image) == .copy && page.performDragOperation(image), "a picture that is no file")
        wait { lines()[0].hasSuffix("P") }
        expect(lines()[0] == "PPDear reader,P!P", "it comes too: \(lines())")
        let other = Drag([letter as NSURL], over: controller.window)
        other.draggingLocation = place(500, 0)
        expect(page.draggingEntered(other) == .copy && page.landing == nil, "a document has no place in the text")
        page.draggingExited(other)

        try pasting(files, in: controller)

        // Not while a style is defined, and no other things.
        controller.comeToFront()
        controller.act { $0.newParagraphStyle() }
        expect(page.draggingEntered(one) == [] && !page.performDragOperation(one), "no picture under a style's dialog")
        controller.act { $0.key("alt+period") }
        let text = Drag(["text" as NSString], over: controller.window)
        expect(page.draggingEntered(text) == [] && !page.performDragOperation(text), "nor text")

        // Near the window's edge the text goes on.
        controller.act { session in for _ in 0..<80 { session.key("Return") } }
        controller.scroll(to: 0)
        let seen = page.visibleRect
        one.draggingLocation = page.convert(NSPoint(x: seen.midX, y: seen.maxY - 5), to: nil)
        _ = page.draggingEntered(one)
        for _ in 0..<5 {
            _ = page.draggingUpdated(one)
            RunLoop.main.run(until: Date(timeIntervalSinceNow: 0.06))
        }
        expect(controller.top >= 60, "the text goes on under a picture at the window's edge: \(controller.top)")
        page.draggingExited(one)
    }

    // MARK: The menu at the pointer

    func pointerMenu() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window
        else { return expect(false, "a document has a window") }
        controller.comeToFront()
        let page = controller.page
        controller.choose(.percent(100))
        controller.act { $0.type("Dear reader,\rThe second line") }
        let mouse = { (kind: NSEvent.EventType, x: Double, line: Int, held: NSEvent.ModifierFlags) -> NSEvent in
            let place = page.inView(NSPoint(x: x, y: controller.shown.lines[line].top + 8))
            return NSEvent.mouseEvent(
                with: kind, location: page.convert(place, to: nil), modifierFlags: held, timestamp: 0,
                windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
        }
        let titles = { (menu: NSMenu?) in menu?.items.map { $0.isSeparatorItem ? "-" : $0.title } }
        let isOn = { (item: NSMenuItem) in (item.target as? NSMenuItemValidation)?.validateMenuItem(item) == true }
        /// Opens the menu there and chooses from it.
        func choose(_ title: String, x: Double, line: Int) {
            guard let item = page.menu(for: mouse(.rightMouseDown, x, line, []))?.item(withTitle: title), let action = item.action
            else { return expect(false, "the pointer's menu has \(title)") }
            expect(isOn(item), "\(title) can be chosen")
            _ = NSApp.sendAction(action, to: item.target, from: item)
        }
        let (left, all) = (controller.shown.lines[0].pieces[0].x, ["Cut", "Copy", "Paste", "Clear", "-", "Select All"])
        let caret = controller.shown.caret
        if Look.isClassic {
            expect(page.menu(for: mouse(.rightMouseDown, left + 45, 0, [])) == nil, "Classic has no menu at the pointer")
            expect(controller.shown.caret == caret, "and the right button does nothing")
            expect(opens { page.mouseDown(with: mouse(.leftMouseDown, left + 45, 0, .control)) } == nil, "nor with Control")
            page.mouseUp(with: mouse(.leftMouseUp, left + 45, 0, .control))
            return expect(controller.shown.caret != caret, "which is a click like any other")
        }

        // The insertion point goes there, but not from what is selected.
        let there = controller.session.insertion(x: left + 45, y: controller.shown.lines[0].top + 8)
        let menu = page.menu(for: mouse(.rightMouseDown, left + 45, 0, []))
        expect(titles(menu) == all, "in the text: \(titles(menu) ?? [])")
        expect(controller.shown.caret == there && there != caret, "the insertion point is there: \(String(describing: there))")
        let off = menu?.items.filter { !$0.isSeparatorItem && !isOn($0) }.map(\.title)
        expect(off == ["Cut", "Copy", "Clear"], "off without a selection: \(off ?? [])")
        click(x: left + 45, y: controller.shown.lines[0].top + 8, count: 2, in: controller)
        choose("Copy", x: left + 45, line: 0)
        expect(NSPasteboard.general.string(forType: .string) == "reader", "the selected word stays so, and is copied")
        // Selected as a word, it gets a space before it.
        choose("Paste", x: 500, line: 1)
        expect(words(in: controller)[1] == "The second line reader", "pasted where it was clicked: \(words(in: controller))")
        choose("Select All", x: left + 45, line: 0)
        expect(controller.hasSelection, "Select All")

        // Both ways to ask for it.
        let ways = [
            ("the right button", { page.rightMouseDown(with: mouse(.rightMouseDown, left + 45, 0, [])) }),
            ("Control", { page.mouseDown(with: mouse(.leftMouseDown, left + 45, 0, .control)) }),
        ]
        for (name, press) in ways {
            controller.act { $0.key("document-end") }
            let shown = opens(press)
            expect(shown == all && controller.shown.caret == there, "it opens with \(name): \(shown ?? [])")
        }

        // A picture gets chosen, and has a menu of its own.
        controller.act { $0.key("document-end") }
        controller.insert(plain(.red))
        let pictures = { controller.shown.lines.flatMap(\.pieces).filter { $0.graphic != nil } }
        let last = controller.shown.lines.count - 1
        guard let red = pictures().first else { return expect(false, "a picture") }
        let own = titles(page.menu(for: mouse(.rightMouseDown, red.x + 20, last, [])))
        expect(own == ["Cut", "Copy", "Paste", "Clear", "-", "Original Size"], "on a picture: \(own ?? [])")
        let size = { controller.shown.chosen.map { [$0.frame.width, $0.frame.height] } }
        expect(size() == [40, 30], "which is chosen: \(size() ?? [])")
        let same = page.menu(for: mouse(.rightMouseDown, red.x + 20, last, []))?.item(withTitle: "Original Size")
        expect(same.map(isOn) == false, "it has its own size")
        if let corner = controller.shown.chosen?.handles.first(where: { $0.kind == .corner })?.rect {
            controller.act {
                $0.click(x: corner.x + 1, y: corner.y + 1, count: 1)
                $0.extend(x: corner.x + 41, y: corner.y + 31)
                $0.release()
            }
        }
        expect(size() != [40, 30], "made larger: \(size() ?? [])")
        choose("Original Size", x: red.x + 20, line: last)
        expect(size() == [40, 30], "and as it was again: \(size() ?? [])")
        choose("Cut", x: red.x + 20, line: last)
        expect(pictures().isEmpty, "Cut takes it away")

        // For a wrong word there are guesses first.
        controller.act {
            $0.key("Return")
            $0.type("The quik brown fox")
        }
        let line = controller.shown.lines.count - 1
        let word = controller.shown.lines[line].pieces[0].x + 32
        let guesses = titles(page.menu(for: mouse(.rightMouseDown, word, line, []))) ?? []
        expect(guesses.first == "Spelling" && guesses.contains("quick") && guesses.count <= 7 + all.count, "guesses: \(guesses)")
        expect(Array(guesses.suffix(all.count + 1)) == ["-"] + all, "and then the others")
        choose("quick", x: word, line: line)
        expect(words(in: controller)[line] == "The quick brown fox", "a guess in its place: \(words(in: controller))")
        expect(titles(page.menu(for: mouse(.rightMouseDown, word, line, []))) == all, "none for a right word")

        // In a table the tools for its cells.
        controller.act {
            $0.key("Return")
            $0.insertTable(format: 1, columns: 2, rows: 1)
            $0.type("one")
        }
        guard let cell = controller.shown.lines.firstIndex(where: { $0.pieces.first?.text == "one" }) else {
            return expect(false, "a cell")
        }
        let x = controller.shown.lines[cell].pieces[0].x + 5
        let table = page.menu(for: mouse(.rightMouseDown, x, cell, []))
        let tools = [
            "Add Columns", "Add Rows", "Remove Columns", "Remove Rows", "Split Cells into Rows", "Split Cells into Columns",
            "Join Cells", "Fill…", "Borders…",
        ]
        expect(titles(table) == all + ["-"] + tools, "in a table: \(titles(table) ?? [])")
        expect(table?.item(withTitle: "Join Cells").map(isOn) == false, "one cell has none to join")
        let cells = controller.shown.lines.count
        choose("Add Rows", x: x, line: cell)
        expect(controller.shown.lines.count == cells + 2, "a row more: \(controller.shown.lines.count) lines, \(cells) before")
        choose("Borders…", x: x, line: cell)
        guard let sheet = sheet(on: window) else { return expect(false, "Borders… opens its dialog") }
        picture(sheet.contentView, "6-borders")
        let chosen = popUps(in: sheet.contentView).map { $0.titleOfSelectedItem ?? "" }
        expect(chosen == ["Line", "Line", "Line", "Line", "Line"], "all round and for each edge what it is: \(chosen)")
        if let round = popUps(in: sheet.contentView).first {
            round.selectItem(withTitle: "Dotted")
            _ = round.target?.perform(round.action, with: round)
        }
        let now = popUps(in: sheet.contentView).map { $0.titleOfSelectedItem ?? "" }
        expect(now == ["Dotted", "Dotted", "Dotted", "Dotted", "Dotted"], "all round goes to each: \(now)")
        expect(page.menu(for: mouse(.rightMouseDown, x, cell, [])) == nil, "no menu under a dialog")
        end(sheet, NSApplication.ModalResponse(0))

        // On a header of the pages nothing moves; it can be opened.
        controller.act {
            $0.key("alt+shift+h")
            $0.type("Head")
            $0.show(.document)
        }
        guard let head = controller.shown.decorations.first(where: { $0.pieces.first?.text == "Head" }) else {
            return expect(false, "the header shows on the page")
        }
        let (before, place) = (controller.shown.caret, page.inView(NSPoint(x: head.pieces[0].x + 4, y: head.top + 8)))
        let on = NSEvent.mouseEvent(
            with: .rightMouseDown, location: page.convert(place, to: nil), modifierFlags: [], timestamp: 0,
            windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
        let header = page.menu(for: on)
        expect(titles(header) == ["Edit Header", "-"] + all, "on a header: \(titles(header) ?? [])")
        expect(controller.shown.caret == before, "and the insertion point stays")
        if let item = header?.items.first, let action = item.action { _ = NSApp.sendAction(action, to: item.target, from: item) }
        expect(controller.shown.view == .headerfooter, "it opens: \(controller.shown.view)")
    }

    private func popUps(in view: NSView?) -> [NSPopUpButton] {
        (view as? NSPopUpButton).map { [$0] } ?? (view?.subviews ?? []).flatMap { popUps(in: $0) }
    }

    /// Undo and Redo, by their keys and in the Edit menu: one step in Classic, and in Modern many.
    func manySteps() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else {
            return expect(false, "a document has a window")
        }
        controller.comeToFront()
        let (classic, look) = (Look.isClassic, Look.isClassic ? "Classic" : "Modern")
        let (z, x): (CGKeyCode, CGKeyCode) = (6, 7)
        let text = { self.words(in: controller).joined(separator: "|") }
        let menu = MainMenu.shared.bar.item(withTitle: "Edit")?.submenu
        /// What the menu's items say and whether they can be chosen; Redo's is nil where it does not show.
        func item(_ action: Selector) -> String? {
            guard let item = menu?.items.first(where: { $0.action == action }), !item.isHidden else { return nil }
            return controller.page.validateMenuItem(item) ? item.title : "(\(item.title))"
        }
        func expectItems(_ undo: String, _ redo: String, _ what: String) {
            let found = (item(#selector(PageView.undo)), item(#selector(PageView.redo)))
            expect(found == (undo, classic ? nil : redo), "\(look): Edit \(what): \(found)")
        }

        expectItems(classic ? "(Can't Undo)" : "(Undo)", "(Redo)", "in a new document")
        for letter in "One two three" { controller.act { $0.type(String(letter)) } }
        expectItems("Undo Typing", "(Redo)", "after typing")
        // As AppKit leaves it when a field in a panel had the keyboard.
        menu?.items.first { $0.action == #selector(PageView.undo) }?.title = "Undo"
        expectItems("Undo Typing", "(Redo)", "after a field of a panel")
        press(z, in: controller)
        if classic {
            expect(text() == "", "Classic: ⌘Z takes back what was typed: \(text())")
            expectItems("Redo Typing", "", "after that")
            press(z, in: controller)
            expect(text() == "One two three", "Classic: and ⌘Z puts it back: \(text())")
        } else {
            expect(text() == "One two ", "Modern: ⌘Z takes back a word: \(text())")
            expectItems("Undo Typing", "Redo Typing", "after that")
            press(z, in: controller)
            expect(text() == "One ", "and one more: \(text())")
            press(z, Self.shifted, in: controller)
            expect(text() == "One two ", "⇧⌘Z puts one back: \(text())")
            press(z, Self.shifted, in: controller)
            expect(text() == "One two three", "and the other: \(text())")
            press(z, Self.shifted, in: controller)
            expectItems("Undo Typing", "(Redo)", "and there is no more")
        }

        // What was saved is not changed, however one comes back to it.
        let file = folder.appendingPathComponent("steps \(look).wn")
        var isSaved = false
        document.save(to: file, ofType: Document.writeNow, for: .saveOperation) { error in
            self.expect(error == nil, "\(look): saved: \(error?.localizedDescription ?? "")")
            isSaved = true
        }
        wait { isSaved }
        controller.act { $0.type("!") }
        expect(document.isDocumentEdited, "\(look): typing changes it")
        controller.undo()
        expect(!document.isDocumentEdited, "\(look): and Undo brings back what was saved")
        if !classic {
            controller.undo()
            expect(document.isDocumentEdited, "one more is another text than was saved: \(text())")
            controller.redo()
            expect(!document.isDocumentEdited, "and Redo brings it back: \(text())")
        }

        // The clipboard goes along in Classic, where Copy is a step.
        let copied = { NSPasteboard.general.string(forType: .string) }
        controller.act { $0.key("alt+a") }
        controller.copy(with: "alt+c")
        controller.act { $0.key("Left") }
        controller.act { $0.key("super+shift+Right") }
        controller.copy(with: "alt+c")
        expect(copied() == "One", "\(look): copied a word: \(copied() ?? "")")
        if classic {
            expectItems("Undo Copy", "", "after Copy")
            controller.undo()
            expect(copied() == "One two three", "Classic: Undo Copy brings back what was there before: \(copied() ?? "")")
            controller.undo()
        } else {
            expect(controller.session.undoItem == "Undo Typing", "Modern: Copy is no step: \(controller.session.undoItem)")
        }
        controller.copy(with: "alt+x")
        expect(copied() == "One" && text() == " two three", "\(look): cut: \(text())")
        controller.act { $0.key("alt+a") }
        controller.copy(with: "alt+c")
        controller.undo()
        if classic {
            expect(copied() == "One" && text() == " two three", "Classic: Undo Copy: \(text())")
        } else {
            let board = copied()
            expect(board == " two three" && text() == "One two three", "Modern: Undo Cut leaves the clipboard: \(board ?? "")")
        }

        // Add to Style has ⇧⌘Z in Classic and ⇧⌘X in Modern, where ⇧⌘Z never does it.
        let style = { controller.session.styles.paragraph.first { $0.checked }?.name }
        controller.act {
            $0.key("alt+a")
            $0.setStyle(.italic)
        }
        if !classic {
            press(z, Self.shifted, in: controller)
            let last = controller.session.undoItem
            expect(last == "Undo Style Change", "with nothing to redo ⇧⌘Z does nothing: \(last)")
        }
        press(classic ? z : x, Self.shifted, in: controller)
        expect(controller.session.undoItem == "Undo Add to Style", "\(look): \(controller.session.undoItem) of \(style() ?? "")")

        // The other look and back: the last step stays.
        let last = controller.session.undoItem
        Look.isClassic = !classic
        Look.isClassic = classic
        expect(controller.session.undoItem == last, "\(look): the last step stays: \(controller.session.undoItem)")
        controller.undo()
        if !classic { expectItems("(Undo)", "Redo Add to Style", "after the other look") }
    }

    /// Check Spelling begins at once in Modern, and Return is Check until something is typed.
    private func byReturn(_ key: CGKeyCode, in controller: DocumentWindowController) {
        let before = words(in: controller)
        controller.act {
            $0.key("alt+a")
            $0.type("quikc quikc")
            $0.key("document-start")
        }
        choose("Edit", "Check Spelling…", in: controller)
        let selected = {
            controller.act { $0.key("alt+c") }
            return controller.session.clipboardText ?? ""
        }
        expect(selected() == "quikc", "it begins with the first word: \(selected())")
        // Who did not mean to goes on typing where he was.
        controller.act { $0.type("a ") }
        expect(words(in: controller) == ["a quikc quikc"], "typed on: \(words(in: controller))")
        controller.undo()
        choose("Edit", "Check Spelling…", in: controller)
        press(key, [], in: controller)
        expect(words(in: controller) == ["quikc quikc"] && selected() == "quikc", "Return goes on: \(words(in: controller))")
        controller.act { $0.type("quick") }
        press(key, [], in: controller)
        expect(words(in: controller) == ["quikc quick", ""], "and ends a paragraph after typing: \(words(in: controller))")
        Panels.spelling.panel.close()
        for _ in 0..<9 where words(in: controller) != before { controller.undo() }
        expect(words(in: controller) == before, "all of it is undone: \(words(in: controller))")
    }

    /// A key with Command, as AppKit goes: the window in front, the menus, and then the text.
    private func press(_ key: CGKeyCode, _ held: CGEventFlags = .maskCommand, in controller: DocumentWindowController) {
        guard let event = pressed(key, held) else { return Self.taker = "nobody" }
        Self.taker = "the window"
        if controller.window?.performKeyEquivalent(with: event) == true { return }
        Self.taker = "the menus"
        if menusTake(event, for: controller) { return }
        Self.taker = "the text"
        controller.page.keyDown(with: event)
    }

    /// Who had the last key that was pressed.
    private static var taker = ""

    private static let shifted: CGEventFlags = [.maskCommand, .maskShift]

    func pressed(_ key: CGKeyCode, _ held: CGEventFlags) -> NSEvent? {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: key, keyDown: true)
        // An arrow says itself that it is one.
        event?.flags = held.union(event?.flags.intersection([.maskNumericPad, .maskSecondaryFn]) ?? [])
        return event.flatMap { NSEvent(cgEvent: $0) }
    }

    /// Whether a key is a command's in the menus, which then has been carried out. They look for the window in front,
    /// and on some computers there is none during the self-test: so they are told.
    private func menusTake(_ event: NSEvent, for controller: DocumentWindowController) -> Bool {
        func items(_ menu: NSMenu) -> [NSMenuItem] { menu.items.flatMap { [$0] + ($0.submenu.map(items) ?? []) } }
        var told: [NSMenuItem] = []
        for item in items(MainMenu.shared.bar) where item.target == nil && item.submenu == nil {
            guard let action = item.action,
                let target = ([controller.page, controller] as [NSResponder]).first(where: { $0.responds(to: action) })
            else { continue }
            item.target = target
            told.append(item)
        }
        defer { told.forEach { $0.target = nil } }
        return MainMenu.shared.bar.performKeyEquivalent(with: event)
    }

    private func words(in controller: DocumentWindowController) -> [String] {
        controller.shown.lines.map { $0.pieces.map(\.text).joined() }
    }

    /// The titles in the menu that something opens, which holds everything up until it is closed again.
    private func opens(_ press: () -> Void) -> [String]? {
        var menu: NSMenu?
        let watch = NotificationCenter.default.addObserver(forName: NSMenu.didBeginTrackingNotification, object: nil, queue: nil) {
            menu = $0.object as? NSMenu
        }
        let timer = Timer(timeInterval: 0.5, repeats: true) { _ in menu?.cancelTracking() }
        RunLoop.main.add(timer, forMode: .common)
        press()
        timer.invalidate()
        NotificationCenter.default.removeObserver(watch)
        return menu?.items.map { $0.isSeparatorItem ? "-" : $0.title }
    }

    // MARK: Keys

    /// The keys that are others in Modern than in Classic, by the places they have on a keyboard.
    func keysOfToday(_ controller: DocumentWindowController) {
        let look = Look.isClassic
        defer { Look.isClassic = look }
        let press = { (key: CGKeyCode, shift: Bool) in self.press(key, shift ? Self.shifted : .maskCommand, in: controller) }
        let zoom = { controller.page.zoom }
        let (equals, minus, zero, comma, period): (CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode) = (24, 27, 29, 43, 47)
        let (padPlus, padMinus, padZero): (CGKeyCode, CGKeyCode, CGKeyCode) = (69, 78, 82)
        /// Opens the pop-up in the title bar: the key that is shown with 100%.
        let keyOf100 = { () -> String in
            // As AppKit does when it is opened and closed.
            controller.popUps.zoom.menu.map(controller.popUps.menuNeedsUpdate)
            defer { controller.popUps.zoom.menu.map(controller.popUps.menuDidClose) }
            return controller.popUps.zoom.menu?.items.dropFirst().first { $0.title == "100%" }?.keyEquivalent ?? "no 100%"
        }

        controller.comeToFront()
        Look.isClassic = false
        let shown = keyOf100()
        expect(shown == "0", "Modern shows ⌘0 with 100%: \(shown)")
        Look.isClassic = true
        controller.choose(.percent(100))
        press(period, true)
        expect(zoom() == 1.25, "Classic: ⇧⌘. is Zoom In: \(zoom())")
        press(comma, true)
        press(comma, true)
        expect(zoom() == 0.75, "⇧⌘, is Zoom Out: \(zoom())")
        press(zero, false)
        press(padPlus, false)
        expect(zoom() == 0.75, "and Modern's keys do not zoom: \(zoom()), by \(Self.taker)")
        let step = { controller.session.undoItem }
        controller.act { $0.type("x") }
        press(minus, false)
        expect(step() == "Undo Soft Hyphen" && zoom() == 0.75, "⌘- is a soft hyphen: \(step())")

        Look.isClassic = false
        controller.choose(.percent(100))
        let keys: [(CGKeyCode, Bool, Double, String)] = [
            (equals, true, 1.25, "⌘+"), (equals, false, 1.5, "⌘="), (minus, false, 1.25, "⌘-"), (zero, false, 1, "⌘0"),
            (padPlus, false, 1.25, "the pad's +"), (padPlus, false, 1.5, "and again"), (padMinus, false, 1.25, "the pad's -"),
            (padZero, false, 1, "the pad's 0"),
        ]
        for (key, shift, size, name) in keys {
            press(key, shift)
            expect(zoom() == size, "Modern: \(name) shows \(size) as large: \(zoom())")
        }
        // The menus have them too, for the panels.
        let taken = pressed(equals, Self.shifted).map { menusTake($0, for: controller) }
        expect(taken == true && zoom() == 1.25, "the menu's ⌘+: \(zoom())")

        // A key of two commands, one of them with Shift, is each one's own.
        let isBold = { controller.format.style.contains(.bold) }
        for look in [true, false] {
            Look.isClassic = look
            let name = look ? "Classic" : "Modern"
            press(11, false)
            expect(isBold(), "\(name): ⌘B is Bold: \(step())")
            press(11, false)
            press(11, true)
            expect(!isBold() && step() == "Undo Page Break", "\(name): ⇧⌘B is a page break: \(step())")
        }

        // At the smallest size ⌘- is still no soft hyphen; that has another key.
        controller.choose(.percent(50))
        controller.act { $0.type("x") }
        press(minus, false)
        expect(step() == "Undo Typing" && zoom() == 0.5, "nothing is smaller than half: \(step()), \(zoom())")
        press(minus, true)
        expect(step() == "Undo Soft Hyphen" && zoom() == 0.5, "⇧⌘- is a soft hyphen: \(step())")

        // A style that has ⌘0 keeps it, also from the sizes that were looked at before.
        _ = keyOf100()
        controller.act {
            $0.newParagraphStyle()
            $0.nameStyle("Nought")
            $0.chooseInStyle(key: 0x30)
            $0.key("Return")
            $0.setParagraphStyle(1)
        }
        let style = { controller.session.styles.paragraph.first { $0.checked }?.name }
        expect(style() == "Body Style", "another style first: \(style() ?? "")")
        press(zero, false)
        expect(style() == "Nought" && zoom() == 0.5, "⌘0 is its style's: \(style() ?? ""), \(zoom()), by \(Self.taker)")
        let now = keyOf100()
        expect(now == "", "and shows with no size then: \(now)")
        controller.choose(.percent(100))
    }

    /// The keys that move the insertion point, select and delete: in Modern the Mac's, in Classic WriteNow's.
    func textKeys() throws {
        let look = Look.isClassic
        defer { Look.isClassic = look }
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else {
            return expect(false, "a document has a window")
        }
        controller.comeToFront()
        controller.act { $0.type("One two three\rFour five six\rSeven eight") }
        let text = {
            controller.session.text(lineBreaks: false).components(separatedBy: .newlines).filter { !$0.isEmpty }.joined(separator: "/")
        }
        /// Presses it with the insertion point before "ve six", and gives the text with a sign typed there then.
        func after(_ key: CGKeyCode, _ held: CGEventFlags, types sign: String) -> String {
            let before = text()
            controller.act {
                $0.key("Home")
                for name in ["alt+Up", "alt+Up", "alt+Left", "Down"] + Array(repeating: "Right", count: 7) { $0.key(name) }
            }
            press(key, held, in: controller)
            if !sign.isEmpty { controller.act { $0.type(sign) } }
            defer { for _ in 0..<4 where text() != before { controller.undo() } }
            return text()
        }
        func check(_ name: String, _ key: CGKeyCode, _ held: CGEventFlags, _ expected: String) {
            let lines = expected.components(separatedBy: "/")
            // Only the second line is given when the others stay as they are.
            let whole = lines.count > 1 ? expected : "One two three/\(expected)/Seven eight"
            let found = after(key, held, types: expected.contains("|") ? "|" : "")
            expect(found == whole, "\(Look.isClassic ? "Classic" : "Modern"): \(name): \(found), by \(Self.taker)")
        }
        let (left, right, down, up): (CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode) = (123, 124, 125, 126)
        let (back, forward, home, end): (CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode) = (51, 117, 115, 119)
        let (command, option, control, shift): (CGEventFlags, CGEventFlags, CGEventFlags, CGEventFlags) =
            (.maskCommand, .maskAlternate, .maskControl, .maskShift)

        Look.isClassic = false
        // For the log alone: what the input method says of a key with ⌘, which is why the text does not ask it.
        controller.page.asked = []
        pressed(left, command).map { controller.page.interpretKeyEvents([$0]) }
        print("      ⌘← for the input method: \(controller.page.asked?.map(NSStringFromSelector) ?? [])")
        controller.page.asked = nil
        let moves: [(String, CGKeyCode, CGEventFlags, String)] = [
            ("←", left, [], "Four f|ive six"), ("→", right, [], "Four fiv|e six"),
            ("⌥←", left, option, "Four |five six"), ("⌥→", right, option, "Four five| six"),
            ("⌥↑", up, option, "|Four five six"), ("⌥↓", down, option, "Four five six|"),
            ("⌘←", left, command, "|Four five six"), ("⌘→", right, command, "Four five six|"),
            ("⌘↑", up, command, "|One two three/Four five six/Seven eight"),
            ("⌘↓", down, command, "One two three/Four five six/Seven eight|"),
            ("⌃A", 0, control, "|Four five six"), ("⌃E", 14, control, "Four five six|"),
            ("⌃B", 11, control, "Four f|ive six"), ("⌃F", 3, control, "Four fiv|e six"),
            ("⌃P", 35, control, after(up, [], types: "|")), ("⌃N", 45, control, after(down, [], types: "|")),
            ("Home", home, [], "Four fi|ve six"), ("End", end, [], "Four fi|ve six"),
        ]
        for (name, key, held, expected) in moves { check(name, key, held, expected) }
        let selects: [(String, CGKeyCode, CGEventFlags, String)] = [
            ("⇧⌥→", right, option, "Four fi| six"), ("⇧⌥↑", up, option, "|ve six"), ("⇧⌘→", right, command, "Four fi|"),
            ("⇧⌘↓", down, command, "One two three/Four fi|"), ("⇧End", end, [], "One two three/Four fi|"),
            ("⇧⌃A", 0, control, "|ve six"),
        ]
        for (name, key, held, expected) in selects { check(name, key, held.union(shift), expected) }
        let deletes: [(String, CGKeyCode, CGEventFlags, String)] = [
            ("⌫", back, [], "Four fve six"), ("⇧⌫", back, shift, "Four fve six"), ("⌦", forward, [], "Four fie six"),
            ("⌃H", 4, control, "Four fve six"), ("⌃D", 2, control, "Four fie six"),
            ("⌥⌫", back, option, "Four ve six"), ("⌥⌦", forward, option, "Four fi six"),
            ("⌘⌫", back, command, "ve six"), ("⌃K", 40, control, "Four fi"),
        ]
        for (name, key, held, expected) in deletes { check(name, key, held, expected) }

        Look.isClassic = true
        check("⌥⌫", back, option, "Four fie six")
        check("⌃A", 0, control, "Four fi|ve six")
        check("⌃K", 40, control, "Four five six")

        // In a long document.
        Look.isClassic = false
        controller.act {
            $0.key("document-end")
            for _ in 0..<150 { $0.key("Return") }
            $0.key("document-start")
        }
        let caret = { controller.shown.caret?.y ?? -1 }
        let first = caret()
        press(121, [], in: controller)
        expect(controller.top > 100 && controller.shown.caret?.y ?? first == first, "Page Down only scrolls: \(controller.top), \(caret())")
        controller.act { $0.key("Home") }
        press(121, option, in: controller)
        expect(caret() > first + 100, "⌥Page Down takes the insertion point along: \(first) to \(caret())")
        press(116, option, in: controller)
        expect(caret() == first, "and ⌥Page Up brings it back: \(caret())")
        controller.act { for _ in 0..<60 { $0.key("Down") } }
        press(37, control, in: controller)
        let seen = controller.page.visibleRect
        let place = controller.shown.caret.map { controller.page.inView($0).midY } ?? -1
        expect(abs(place - seen.midY) < 10, "⌃L: the insertion point at \(place) in the middle of \(seen.minY) to \(seen.maxY)")
    }

    /// Find goes on at the beginning by itself in Modern, and in Classic with Wrap Around.
    func findingAgain() throws {
        let look = Look.isClassic
        defer { Look.isClassic = look }
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else {
            return expect(false, "a document has a window")
        }
        controller.comeToFront()
        controller.act { $0.type("Dear reader, and a friend") }
        func box(_ view: NSView?) -> NSButton? {
            let button = view as? NSButton
            return button?.title == "Wrap Around" ? button : view?.subviews.lazy.compactMap(box).first
        }
        Look.isClassic = true
        expect(box(Panels.find.panel.contentView)?.isHiddenOrHasHiddenAncestor == false, "Classic has Wrap Around")
        Look.isClassic = false
        expect(box(Panels.find.panel.contentView)?.isHiddenOrHasHiddenAncestor == true, "Modern has no use for Wrap Around")
        Panels.find.fill("reader", "", .find)
        controller.act { $0.type("you") }
        expect(words(in: controller) == ["Dear you, and a friend"], "found from the end of the text: \(words(in: controller))")
        expect(controller.shown.alert == nil, "without a message: \(controller.shown.alert ?? "")")
    }

    /// The commands that have today's keys in Modern and WriteNow's in Classic.
    func commandsOfToday() throws {
        let look = Look.isClassic
        defer { Look.isClassic = look }
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else {
            return expect(false, "a document has a window")
        }
        controller.comeToFront()
        /// The key that a menu shows, as "⇧⌘S", or none.
        let shown = { (menu: String, title: String) -> String in
            guard let menu = MainMenu.shared.bar.item(withTitle: menu)?.submenu else { return "no menu" }
            if menu.delegate === MainMenu.shared { MainMenu.shared.menuNeedsUpdate(menu) }
            guard let item = menu.item(withTitle: title) else { return "no \(title)" }
            let shift = item.keyEquivalentModifierMask.contains(.shift) ? "⇧" : ""
            return item.keyEquivalent.isEmpty ? "none" : shift + "⌘" + item.keyEquivalent.uppercased()
        }
        let keys: [(menu: String, title: String, classic: String, modern: String)] = [
            ("WriteThen", "Hide WriteThen", "none", "⌘H"), ("Style", "Superscript", "⌘H", "⌘."),
            ("Window", "Minimize", "none", "⌘M"), ("File", "Merge Helper", "⌘M", "none"),
            ("View", "Show Markers", "⌘Y", "⇧⌘D"), ("File", "Save As…", "none", "⇧⌘S"),
            ("Custom", "Add to Style", "⇧⌘Z", "⇧⌘X"),
        ]
        // To each look from the other one: a key that two items have is one's alone.
        for classic in [true, false, true, false] {
            Look.isClassic = classic
            for key in keys {
                let (now, right) = (shown(key.menu, key.title), classic ? key.classic : key.modern)
                expect(now == right, "\(classic ? "Classic" : "Modern"): \(key.title) has \(right): \(now)")
            }
        }

        let (h, period, y, returning, f7): (CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode) = (4, 47, 16, 36, 98)
        let (raised, step) = ({ controller.format.vertical > 0 }, { controller.session.undoItem })
        for classic in [true, false] {
            Look.isClassic = classic
            controller.act {
                $0.type("x")
                $0.key("alt+a")
            }
            press(classic ? h : period, in: controller)
            expect(raised(), "\(classic ? "Classic: ⌘H" : "Modern: ⌘.") raises the text")
            controller.undo()
            expect(!raised(), "and Undo takes it back")
        }

        // Modern from here on. ⌘. cancels where there is something to cancel.
        controller.act { $0.newParagraphStyle() }
        expect(controller.styling, "a style is being defined")
        press(period, in: controller)
        expect(!controller.styling && !raised(), "⌘. cancels it")

        controller.act {
            $0.key("Right")
            $0.type("y")
        }
        controller.undo()
        let undone = words(in: controller)
        press(y, in: controller)
        expect(undone == ["x"] && words(in: controller) == ["xy"], "⌘Y is Redo: \(undone), \(words(in: controller))")
        press(returning, in: controller)
        expect(controller.shown.pages.count == 2, "⌘Return is a page break: \(step()), \(controller.shown.pages.count) pages")
        controller.undo()

        press(f7, [], in: controller)
        expect(Panels.spelling.isOpen, "F7 opens Check Spelling")
        Panels.spelling.panel.close()
        byReturn(returning, in: controller)

        // A style of the document that has the key keeps it.
        for (code, title) in [(0xe7, "Seven"), (0x53, "Save")] {
            controller.act {
                $0.newParagraphStyle()
                $0.nameStyle(title)
                $0.chooseInStyle(key: code)
                $0.key("Return")
                $0.setParagraphStyle(1)
            }
        }
        let style = { controller.session.styles.paragraph.first { $0.checked }?.name }
        press(f7, [], in: controller)
        expect(!Panels.spelling.isOpen && style() == "Seven", "a style has F7: \(style() ?? "")")
        expect(shown("File", "Save As…") == "none", "and ⇧⌘S: \(shown("File", "Save As…"))")
        press(1, Self.shifted, in: controller)
        expect(style() == "Save", "which applies it: \(style() ?? "")")
    }
}
