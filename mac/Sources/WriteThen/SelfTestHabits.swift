import AppKit
import Core

/// What a program for the Mac is expected to do today: files dragged onto its text, and keys.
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
