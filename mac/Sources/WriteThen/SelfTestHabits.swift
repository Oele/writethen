import AppKit
import Core

/// What a program for the Mac is expected to do today: files dragged onto its text, a menu at the pointer, and keys.
/// Classic has only the first.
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

    /// Pictures and documents from other programs, dragged onto the text, in the look there is now.
    func dropping() throws {
        let documents = NSDocumentController.shared
        let document = try documents.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController else {
            return expect(false, "a document has a window")
        }
        let (page, look) = (controller.page, Look.isClassic ? "Classic" : "Modern")
        controller.choose(.percent(100))
        controller.act { $0.type("Dear reader,\rThe second line") }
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
        choose("Paste", x: 500, line: 1)
        expect(words(in: controller)[1] == "The second linereader", "pasted where it was clicked: \(words(in: controller))")
        choose("Select All", x: left + 45, line: 0)
        expect(controller.hasSelection, "Select All")

        // Both ways to ask for it.
        let ways = [
            ("the right button", { page.rightMouseDown(with: mouse(.rightMouseDown, left + 45, 0, [])) }),
            ("Control", { page.mouseDown(with: mouse(.leftMouseDown, left + 45, 0, .control)) }),
        ]
        for (name, press) in ways {
            controller.act { $0.key("alt+Down") }
            let shown = opens(press)
            expect(shown == all && controller.shown.caret == there, "it opens with \(name): \(shown ?? [])")
        }

        // A picture gets chosen, and has a menu of its own.
        controller.act { $0.key("alt+Down") }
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
        wait()
        guard let sheet = window.attachedSheet else { return expect(false, "Borders… opens its dialog") }
        expect(page.menu(for: mouse(.rightMouseDown, x, cell, [])) == nil, "no menu under a dialog")
        window.endSheet(sheet, returnCode: NSApplication.ModalResponse(0))
        wait()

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
        let press = { (key: CGKeyCode, shift: Bool) in
            let pressed = CGEvent(keyboardEventSource: nil, virtualKey: key, keyDown: true)
            pressed?.flags = shift ? [.maskCommand, .maskShift] : .maskCommand
            guard let event = pressed.flatMap({ NSEvent(cgEvent: $0) }) else { return }
            // As AppKit goes: the window in front, the menus, and then the text.
            if controller.window?.performKeyEquivalent(with: event) == true { return }
            if !MainMenu.shared.bar.performKeyEquivalent(with: event) { controller.page.keyDown(with: event) }
        }
        let zoom = { controller.page.zoom }
        let (equals, minus, zero, comma, period): (CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode, CGKeyCode) = (24, 27, 29, 43, 47)
        let (padPlus, padMinus, padZero): (CGKeyCode, CGKeyCode, CGKeyCode) = (69, 78, 82)

        Look.isClassic = true
        controller.choose(.percent(100))
        press(period, true)
        expect(zoom() == 1.25, "Classic: ⇧⌘. is Zoom In: \(zoom())")
        press(comma, true)
        press(comma, true)
        expect(zoom() == 0.75, "⇧⌘, is Zoom Out: \(zoom())")
        press(zero, false)
        press(padPlus, false)
        expect(zoom() == 0.75, "and Modern's keys do not zoom: \(zoom())")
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
        let plus = CGEvent(keyboardEventSource: nil, virtualKey: equals, keyDown: true)
        plus?.flags = [.maskCommand, .maskShift]
        let taken = plus.flatMap { NSEvent(cgEvent: $0) }.map { MainMenu.shared.bar.performKeyEquivalent(with: $0) }
        expect(taken == true && zoom() == 1.25, "the menu's ⌘+: \(zoom())")

        // At the smallest size ⌘- is still no soft hyphen; that has another key.
        controller.choose(.percent(50))
        controller.act { $0.type("x") }
        press(minus, false)
        expect(step() == "Undo Typing" && zoom() == 0.5, "nothing is smaller than half: \(step()), \(zoom())")
        press(minus, true)
        expect(step() == "Undo Soft Hyphen" && zoom() == 0.5, "⇧⌘- is a soft hyphen: \(step())")

        // A style that has ⌘0 keeps it.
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
        expect(style() == "Nought" && zoom() == 0.5, "⌘0 is its style's: \(style() ?? ""), \(zoom())")
        controller.choose(.percent(100))
    }
}
