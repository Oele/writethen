import AppKit
import Core

/// The zoom, and the grey above the first page and below the last.
extension SelfTest {
    /// What a window shows of its document, dot by dot.
    private struct Seen {
        let image: NSBitmapImageRep
        let corner: NSPoint
        let dots: Double

        init?(_ page: PageView) {
            page.window?.contentView?.layoutSubtreeIfNeeded()
            let part = page.visibleRect
            guard let image = page.bitmapImageRepForCachingDisplay(in: part) else { return nil }
            page.cacheDisplay(in: part, to: image)
            (self.image, corner, dots) = (image, part.origin, Double(image.pixelsWide) / part.width)
        }

        /// How light it is at a place of the page view, from 0 to 1.
        func light(_ x: Double, _ y: Double) -> Double {
            let colour = image.colorAt(x: Int((x - corner.x) * dots), y: Int((y - corner.y) * dots))
            return Double(colour?.usingColorSpace(.deviceGray)?.whiteComponent ?? -1)
        }
    }

    func zoom() throws {
        let look = Look.isClassic
        Look.isClassic = false
        defer { Look.isClassic = look }
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window,
            let clip = controller.page.enclosingScrollView?.contentView
        else { return expect(false, "a document has a window") }
        controller.comeToFront()
        let page = controller.page
        window.setContentSize(NSSize(width: 760, height: 640))
        let text = ["Dear reader,"] + (1...70).map { "Line \($0) goes on for a while" }
        controller.act { $0.type(text.joined(separator: "\r")) }
        goToStart(controller)
        wait()
        try greyAbove(controller)

        // The same lines, pages and file at every zoom, and the mouse on the right word.
        let paper = { document.session.printed.pages.map { $0.lines.map { $0.pieces.map(\.text).joined() } } }
        let (onPaper, ends) = (paper(), inkEnds(controller))
        let file = try document.data(ofType: Document.writeNow)
        for size in Zoom.sizes.map({ "\($0)%" }) + ["Fit Width"] {
            // By now it is as wide as the screen.
            if size == "Fit Width" { window.setContentSize(NSSize(width: 760, height: 640)) }
            choose(zoom: size, in: controller)
            expect(controller.top == 0, "\(size): the document's start still shows: \(controller.top)")
            expect(paper() == onPaper, "\(size): the same lines on the same pages")
            let same = try document.data(ofType: Document.writeNow) == file
            expect(same, "\(size): the same file")
            let (lines, now) = (controller.shown.lines, inkEnds(controller))
            // The page has as many of them as the core gives, and no more than that show.
            let far: Double = zip(now, ends).prefix(3).map { abs($0.0 - $0.1) }.max() ?? 99
            expect(far <= max(1, 1 / page.zoom), "\(size): the lines end \(far) points from where they do at 100 %")
            guard let first = lines.first, let piece = first.pieces.first else { return expect(false, "\(size): a first line") }
            click(x: piece.x + 40, y: first.top + 8, count: 2, in: controller)
            controller.copy(with: "alt+c")
            let word = NSPasteboard.general.string(forType: .string)
            expect(word == "reader", "\(size): a double click takes the word there: \(word ?? "nothing")")
            for (name, go) in [("⌘↓", { controller.act { $0.key("alt+Down") } }), ("the start", { self.goToStart(controller) })] {
                go()
                let seen = clip.bounds.insetBy(dx: -1, dy: -1)
                let caret = controller.shown.caret.map { page.inView($0) } ?? .zero
                expect(seen.contains(caret), "\(size): \(name), and the insertion point shows: \(caret) in \(seen)")
            }
            // The file says where the window is.
            controller.scroll(to: 0)
            wait()
        }
        // Grey beside the page as above it, but less in a small window.
        let beside = { (clip.bounds.width - page.zoom * controller.shown.size.width) / 2 }
        expect(abs(beside() - clip.bounds.width / 40) < 1, "Fit Width: \(beside()) beside the page in \(clip.bounds.width)")
        let before = page.zoom
        window.setContentSize(NSSize(width: 900, height: 640))
        wait()
        expect(page.zoom > before && abs(beside() - page.margin) < 1, "and it follows the window: \(page.zoom), \(beside())")
        expect(Kept.zoom == .fitWidth, "it is kept: \(Kept.zoom)")
        picture(controller, "5-zoom-fit")

        widens(controller, window, clip)
        try toTheSide()
        controller.comeToFront()
        try sharpLines(controller)
        rulerZoomed(controller)
        handles(controller)
        byHand(controller)
        try nextWindow(controller)

        // The other look shows the same place.
        choose(zoom: "150%", in: controller)
        controller.scroll(to: 900)
        wait()
        let place = { page.onPaper(clip.bounds.origin).y }
        let modern = place()
        Look.isClassic = true
        wait()
        expect(page.margin == 0 && abs(place() - modern) < 1, "Classic at the same place: \(modern), \(place())")
        picture(controller, "5-zoom-classic")
        controller.scroll(to: 0)
        expect(Seen(page)?.light(page.paperLeft + 100, 2) == 1, "which has no grey above the page")
        Look.isClassic = false
        choose(zoom: "100%", in: controller)
        expect(Kept.zoom == .percent(100), "and back")
    }

    /// In Modern the window gets as wide as larger pages need, as far as the screen allows, and no narrower again.
    private func widens(_ controller: DocumentWindowController, _ window: NSWindow, _ clip: NSClipView) {
        guard let screen = window.screen?.visibleFrame else { return expect(false, "the window is on a screen") }
        let page = controller.page
        choose(zoom: "100%", in: controller)
        for isAtTheEdge in [false, true] {
            window.setContentSize(NSSize(width: 660, height: 560))
            let left = isAtTheEdge ? screen.maxX - window.frame.width : screen.minX + 20
            window.setFrameOrigin(NSPoint(x: left, y: screen.maxY - window.frame.height))
            wait()
            for size in ["150%", "200%"] {
                let before = window.frame
                choose(zoom: size, in: controller)
                let (now, needed) = (window.frame, page.zoom * controller.shown.size.width + 2 * page.margin)
                let name = "\(size)\(isAtTheEdge ? " at the screen's edge" : "")"
                expect(
                    abs(clip.bounds.width - needed) <= 1 || now.width == screen.width,
                    "\(name): the window is as wide as the page with its grey: \(clip.bounds.width) for \(needed), of \(screen.width)")
                expect(now.minX >= screen.minX && now.maxX <= screen.maxX, "\(name): and on the screen: \(now) in \(screen)")
                expect(now.minY == before.minY && now.height == before.height, "\(name): as high as it was: \(before), \(now)")
                expect(now.minX == before.minX || now.maxX == screen.maxX, "\(name): to the left as far as it must: \(before), \(now)")
                picture(window.contentView, "5-wider-\(size.dropLast())\(isAtTheEdge ? "-edge" : "")")
            }
            let wide = window.frame
            choose(zoom: "100%", in: controller)
            expect(window.frame == wide, "it does not get narrower by itself: \(wide), \(window.frame)")
        }
        // A small screen, with the Dock at its left.
        let (small, narrow) = (NSRect(x: 60, y: 0, width: 964, height: 700), NSRect(x: 200, y: 40, width: 660, height: 600))
        for (more, left, width) in [(-50.0, 200.0, 660.0), (100, 200, 760), (200, 164, 860), (900, 60, 964)] {
            let now = Zoom.widened(narrow, by: more, in: small)
            let wanted = NSRect(x: left, y: 40, width: width, height: 600)
            expect(now == wanted, "\(more) wider on a small screen: \(now), for \(wanted)")
        }
        let across = NSRect(x: 0, y: 0, width: 1200, height: 600)
        expect(Zoom.widened(across, by: 100, in: small) == across, "one that is wider than the screen stays as it is")
        Look.isClassic = true
        window.setContentSize(NSSize(width: 660, height: 560))
        choose(zoom: "150%", in: controller)
        expect(window.frame.width == 660, "in Classic it stays as wide as it is: \(window.frame.width)")
        choose(zoom: "100%", in: controller)
        Look.isClassic = false
        window.setContentSize(NSSize(width: 900, height: 640))
        wait()
    }

    /// Where the page is wider than the window, that goes to the side only as far as it must: with every new line its
    /// start comes back.
    private func toTheSide() throws {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { document.close() }
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window,
            let clip = controller.page.enclosingScrollView?.contentView
        else { return expect(false, "a document has a window") }
        let page = controller.page
        for (size, width) in [("150%", 660.0), ("150%", 860), ("300%", 660)] {
            choose(zoom: size, in: controller)
            window.setContentSize(NSSize(width: width, height: 560))
            wait()
            let ruler = controller.format.ruler
            let start = { page.inView(NSPoint(x: ruler.origin + min(ruler.left, ruler.first), y: 0)).x }
            let isInSight = { (x: Double) in x >= clip.bounds.minX && x <= clip.bounds.maxX }
            controller.act { $0.key("Return") }
            var (line, aside, lines) = (controller.shown.caret?.y, clip.bounds.minX, 1)
            var (back, hidden, lost) = (0, 0, 0)
            for letter in String(repeating: "somebody writes a letter ", count: 9) {
                controller.act { $0.type(String(letter)) }
                guard let caret = controller.shown.caret else { return expect(false, "\(size): an insertion point") }
                let x = page.inView(caret).minX
                if !isInSight(x) { lost += 1 }
                if x + 20 - start() <= clip.bounds.width, start() < clip.bounds.minX - 1 { hidden += 1 }
                if caret.y != line { lines += 1 } else if clip.bounds.minX < aside { back += 1 }
                (line, aside) = (caret.y, clip.bounds.minX)
            }
            let name = "\(size) in a window of \(width)"
            expect(lines > 2 && lost == 0, "\(name): the insertion point shows in \(lines) lines, but \(lost) times")
            expect(hidden == 0, "\(name): so does the line's start where there is room for both, but \(hidden) times")
            expect(back == 0, "\(name): within a line it does not go back: \(back)")
            picture(controller, "5-aside-\(size.dropLast())-\(Int(width))")
        }
        choose(zoom: "100%", in: controller)
    }

    /// In Modern a document opens at the top of its page, where WriteNow's window is just above the text.
    func opening() throws {
        let look = Look.isClassic
        Look.isClassic = false
        defer { Look.isClassic = look }
        /// A new document, or one from a file, in a window that is as high as asked for: its text must fit in there.
        func opened(_ file: URL? = nil, height: Double = 640) throws -> (Document, DocumentWindowController) {
            let document = try file.map { try Document(contentsOf: $0, ofType: Document.writeNow) } ?? Document()
            // The look of these alone changes while they are open.
            NSDocumentController.shared.addDocument(document)
            document.makeWindowControllers()
            document.showWindows()
            let controller = document.windowControllers[0] as! DocumentWindowController
            controller.window?.setContentSize(NSSize(width: 660, height: height))
            wait()
            return (document, controller)
        }
        /// Whether the insertion point is in the window.
        let isSeen = { (controller: DocumentWindowController) -> Bool in
            guard let caret = controller.shown.caret, let clip = controller.page.enclosingScrollView?.contentView else { return false }
            return clip.bounds.insetBy(dx: -1, dy: -1).contains(controller.page.inView(caret))
        }
        let (new, controller) = try opened()
        defer { new.close() }
        expect(controller.top == 0 && isSeen(controller), "a new document at the top of its page: \(controller.top)")
        expect(!new.isDocumentEdited && !new.session.changed, "which is no change")
        picture(controller, "5-opened")

        controller.act { $0.type((1...60).map { "Line \($0)" }.joined(separator: "\r")) }
        goToStart(controller)
        for (scroll, top) in [(85.0, 0.0), (300, 320)] {
            controller.scroll(to: scroll + controller.page.margin)
            let file = folder.appendingPathComponent("scrolled \(Int(scroll)).wn")
            try new.data(ofType: Document.writeNow).write(to: file)
            let (again, other) = try opened(file)
            expect(other.top == top, "a file scrolled by \(scroll) opens at \(other.top)")
            again.close()
        }

        // Where the insertion point would be out of the window it goes first, until there is room.
        Kept.zoom = .percent(300)
        let file = folder.appendingPathComponent("scrolled 85.wn")
        let (kept, first) = try opened(file, height: 300)
        first.keepPlace()
        kept.close()
        let (large, low) = try opened(file, height: 300)
        defer { large.close() }
        expect(low.top > 85 && isSeen(low), "at 300 % in a low window: \(low.top)")
        low.window?.setContentSize(NSSize(width: 660, height: 640))
        wait()
        expect(low.top == 0 && isSeen(low), "and in a higher one: \(low.top)")
        Kept.zoom = .percent(100)

        Look.isClassic = true
        let (old, classic) = try opened()
        defer { old.close() }
        expect(classic.top == 85, "in Classic as in WriteNow: \(classic.top)")
        Look.isClassic = false
        wait()
        expect(classic.top == 0, "and at the top when it becomes Modern: \(classic.top)")
    }

    /// In Modern the text stands still until a line is typed that is not whole in the window, and then goes up by as
    /// little as shows it; in Classic it goes up from a third of the window, as WriteNow's.
    func typingDown() throws {
        let look = Look.isClassic
        defer {
            Look.isClassic = look
            Kept.zoom = .percent(100)
        }
        for (classic, size) in [(false, 100), (false, 200), (true, 100)] {
            Look.isClassic = classic
            Kept.zoom = .percent(size)
            let document = Document()
            NSDocumentController.shared.addDocument(document)
            document.makeWindowControllers()
            document.showWindows()
            defer { document.close() }
            guard let controller = document.windowControllers.first as? DocumentWindowController,
                let clip = controller.page.enclosingScrollView?.contentView
            else { return expect(false, "a window") }
            controller.window?.setContentSize(NSSize(width: 700, height: 480))
            wait()
            let zoom = controller.page.zoom
            /// The line with the insertion point, from the window's top.
            let line = { () -> (top: Double, bottom: Double) in
                let at = controller.page.inView(controller.shown.caret ?? Rect(x: 0, y: 0, width: 0, height: 0))
                return (at.minY - controller.top, at.maxY - controller.top)
            }
            let (high, start, first) = (Double(clip.bounds.height), controller.top, line())
            let what = classic ? "Classic" : "Modern at \(size) %"
            guard !classic else {
                type(String(repeating: "\r", count: 18), in: controller)
                let far: Double = abs(line().top - high / 3)
                expect(controller.top > start && far < 2, "\(what): the line stays at a third: \(line()) of \(high)")
                continue
            }
            let fits = Int((high - first.top) / (first.bottom - first.top))
            expect(start == 0 && fits > 2, "\(what): \(fits) lines fit")
            type((1...max(fits, 1)).map { "Line \($0) of \(fits)" }.joined(separator: "\r"), in: controller)
            expect(controller.top == 0, "\(what): the text stands still down to the last of them: \(controller.top)")
            wait()
            if size == 100 { picture(controller, "5-typed-to-the-bottom") }
            type("\rone further", in: controller)
            let (once, step) = (controller.top, first.bottom - first.top)
            let most: Double = controller.page.margin + step + 9 * zoom
            expect(once > 0 && once <= most, "\(what): one line further it goes up by \(once) of \(most)")
            // The grey goes at once, and may leave as much more below.
            let least: Double = high - step - controller.page.margin
            expect(line().bottom <= high && line().bottom > least, "\(what): that line is at the bottom: \(line()) of \(high)")
            wait()
            if size == 100 { picture(controller, "5-typed-one-further") }
            type("\rA\rB\rC", in: controller)
            let there = controller.top
            type("\rD", in: controller)
            expect(abs(controller.top - there - step) <= 1, "\(what): and then by a line each: \(controller.top - there) of \(step)")
            let last = controller.top
            controller.act { session in
                for key in ["Up", "Up", "Down", "BackSpace", "alt+z"] { _ = session.key(key) }
            }
            expect(controller.top == last, "\(what): nothing moves for a line in the window: \(controller.top - last)")
        }
    }

    /// In a wide window the ruler's buttons begin over the paper's left edge, and the table's tools stand at its right.
    func toolsByThePage() throws {
        let (look, screen) = (Look.isClassic, NSScreen.main?.visibleFrame ?? .zero)
        Look.isClassic = false
        defer { Look.isClassic = look }
        let document = Document()
        document.makeWindowControllers()
        document.showWindows()
        wait()
        let before = DocumentWindowController.front
        defer {
            document.close()
            before?.comeToFront()
        }
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window,
            let row = controller.ruler.subviews.first(where: { $0 is NSStackView })
        else { return expect(false, "a window with a ruler") }
        // Panels belong to the window in front, which AppKit does not make it while another program is.
        controller.comeToFront()
        controller.act { $0.insertTable(format: 1, columns: 2, rows: 2) }
        expect(Panels.table.isOpen, "a table's tools")
        let (page, tools) = (controller.page, Panels.table.panel)
        // Where the first page is on the screen.
        let paper = { () -> NSRect in
            let wide: Double = page.zoom * controller.shown.size.width
            return window.convertToScreen(page.convert(NSRect(x: page.paperLeft, y: page.margin, width: wide, height: 1), to: nil))
        }
        let start = { Double(window.convertToScreen(row.convert(row.bounds, to: nil)).minX) }
        for (width, zoom) in [(1200.0, "100%"), (1200, "200%"), (1200, "50%"), (900, "100%"), (450, "100%")] {
            choose(zoom: zoom, in: controller)
            let size = NSSize(width: min(width, screen.width), height: 560)
            window.setFrame(NSRect(origin: NSPoint(x: screen.minX, y: screen.maxY - 600), size: size), display: true)
            controller.scroll(to: 0)
            wait()
            let sheet = paper()
            let name = "\(zoom) in \(size.width)"
            let (least, end) = (Double(window.frame.minX) + 10, Double(window.frame.maxX))
            let from: Double = max(least, min(Double(sheet.minX), end - Double(row.frame.width) - 10))
            expect(abs(start() - from) <= 1, "\(name): the buttons begin at \(start()), for \(from)")
            let right: Double = min(Double(sheet.maxX) + 10, end - 40, Double(screen.maxX) - Double(tools.frame.width))
            expect(abs(Double(tools.frame.minX) - right) <= 1, "\(name): the table's tools at \(tools.frame.minX), for \(right)")
            expect(abs(tools.frame.maxY - sheet.maxY) <= 1, "\(name): as high as the page: \(tools.frame.maxY), \(sheet.maxY)")
            if zoom == "100%" { picture(controller, "5-tools-\(Int(width))") }
        }
        choose(zoom: "100%", in: controller)
        // They go along with the window.
        let at = tools.frame.origin
        window.setFrameOrigin(NSPoint(x: window.frame.minX + 30, y: window.frame.minY - 20))
        wait()
        let by = NSPoint(x: tools.frame.minX - at.x, y: tools.frame.minY - at.y)
        expect(abs(by.x - 30) <= 1 && abs(by.y + 20) <= 1, "with the window: \(by)")
    }

    /// The insertion point goes to the start of the text, from anywhere.
    private func goToStart(_ controller: DocumentWindowController) {
        controller.act {
            $0.key("alt+a")
            $0.key("Left")
        }
    }

    /// By its item in the pop-up of the title bar, which is filled when it opens.
    private func choose(zoom title: String, in controller: DocumentWindowController) {
        let menu = controller.popUps.zoom.menu
        menu.map(controller.popUps.menuNeedsUpdate)
        // The first says how large it is now.
        guard let item = menu?.items.dropFirst().first(where: { $0.title == title }) as? CommandItem else {
            return expect(false, "the pop-up has \(title)")
        }
        let voice = Voice.isOn
        Voice.isOn = { true }
        controller.runCommand(item)
        Voice.isOn = voice
        _ = controller.validateMenuItem(item)
        expect(item.state == .on && Voice.said == title, "\(title) is chosen, and said: \(Voice.said)")
        wait()
    }

    /// As much grey as beside the paper, at the start and at the end.
    private func greyAbove(_ controller: DocumentWindowController) throws {
        let page = controller.page
        let x = page.paperLeft + 100
        guard controller.top == 0, let start = Seen(page) else { return expect(false, "the start: \(controller.top)") }
        let above = [2, 18, 22].map { start.light(x, $0) }
        expect(above[0] < 0.7 && above[1] == above[0] && above[2] == 1, "grey above the first page: \(above)")
        picture(controller, "5-grey-above")
        controller.scroll(to: .infinity)
        wait()
        let (end, paper) = (page.frame.height, page.inView(controller.shown.pages.last ?? .init(x: 0, y: 0, width: 0, height: 0)))
        expect(abs(end - paper.maxY - 20) <= 1, "and below the last: \(end), \(paper.maxY)")
        let below = Seen(page).map { seen in [2, 18, 22].map { seen.light(x, end - $0) } } ?? []
        expect(below == above, "as much grey: \(below)")
        controller.scroll(to: 0)
        wait()
    }

    /// A table's lines are on whole dots of the screen, and as dark as at 100 %.
    private func sharpLines(_ controller: DocumentWindowController) throws {
        controller.session.insertTable(format: 5, columns: 3, rows: 3)
        controller.act { _ in }
        for size in ["75%", "125%", "150%"] {
            choose(zoom: size, in: controller)
            controller.scroll(to: 0)
            wait()
            let lines = controller.shown.rules.filter { $0.width > 100 && $0.height <= 2 }
            guard let line = lines.first, let seen = Seen(controller.page) else { return expect(false, "\(size): a table's line") }
            let place = controller.page.inView(line)
            let rows = 0..<Int((place.height + 8) * seen.dots)
            let lights = rows.map { row in seen.light(place.midX, place.minY - 4 + (Double(row) + 0.5) / seen.dots) }
            let known: [Double] = [0, lights[0], lights[lights.count - 1]]
            let grey = lights.filter { light in !known.contains { abs($0 - light) < 0.02 } }
            let black = lights.filter { $0 < 0.02 }
            expect(grey.isEmpty && !black.isEmpty, "\(size): a table's line is black and not grey: \(lights)")
        }
        picture(controller, "5-zoom-150")
        controller.act { $0.key("alt+z") }
    }

    /// A tab goes where the mouse lets it go on a scale that is twice as long.
    private func rulerZoomed(_ controller: DocumentWindowController) {
        goToStart(controller)
        choose(zoom: "200%", in: controller)
        controller.act { $0.dragTab(from: nil, to: 162, kind: 0) }
        // A new document has some already.
        let tabs = { controller.format.ruler.tabs.map(\.at).filter { $0 == 162 || $0 == 216 } }
        guard let scale = controller.ruler.subviews.compactMap({ $0 as? RulerScale }).first, tabs() == [162] else {
            return expect(false, "a tab on the ruler: \(tabs())")
        }
        let (page, clip) = (controller.page, controller.page.enclosingScrollView?.contentView.bounds ?? .zero)
        var row = 21.0
        let event = { (kind: NSEvent.EventType, place: Double) in
            let x = page.inView(NSPoint(x: controller.format.ruler.origin + place, y: 0)).x - clip.minX
            return NSEvent.mouseEvent(
                with: kind, location: scale.convert(NSPoint(x: x, y: row), to: nil), modifierFlags: [], timestamp: 0,
                windowNumber: scale.window?.windowNumber ?? 0, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
        }
        NSApp.postEvent(event(.leftMouseDragged, 216), atStart: false)
        NSApp.postEvent(event(.leftMouseUp, 216), atStart: false)
        scale.mouseDown(with: event(.leftMouseDown, 163))
        expect(tabs() == [216], "dragged at 200 %: \(tabs())")
        picture(controller, "5-zoom-200")
        controller.act { $0.dragTab(from: 216, to: nil, kind: 0) }
        guard !Look.isClassic else { return }
        // The first line's mark has a row of its own, and is taken beside it as well: eight pixels here.
        let before = controller.format.ruler
        row = 35
        NSApp.postEvent(event(.leftMouseDragged, before.first + 40), atStart: false)
        NSApp.postEvent(event(.leftMouseUp, before.first + 40), atStart: false)
        scale.mouseDown(with: event(.leftMouseDown, before.first + 4))
        let now = controller.format.ruler
        expect(now.first == before.first + 36 && now.left == before.left, "the first line alone: \(before.first) to \(now.first)")
        controller.act { $0.key("alt+z") }
    }

    /// Where the page is small a picture's handles are as large as ever, and the picture follows the hand.
    private func handles(_ controller: DocumentWindowController) {
        let page = controller.page
        choose(zoom: "50%", in: controller)
        goToStart(controller)
        controller.act {
            let pixels = Data(repeating: 128, count: 40 * 40 * 4)
            self.expect($0.insert(pixels: pixels, width: 40, height: 40, across: 40, down: 40), "a picture")
        }
        guard let line = controller.shown.lines.first, let piece = line.pieces.first, piece.graphic != nil else {
            return expect(false, "it is in the text")
        }
        click(x: piece.x + 20, y: line.top + line.baseline - 20, count: 2, in: controller)
        guard let chosen = controller.shown.chosen, let corner = chosen.handles(at: page.zoom).first(where: { $0.kind == .corner })
        else { return expect(false, "it is chosen") }
        expect(corner.rect.width == 2 * corner.core.width, "a handle of \(corner.rect.width) points at 50 %")
        picture(controller, "5-zoom-handles")
        let from = page.inView(NSPoint(x: corner.rect.x + 0.5, y: corner.rect.y + 0.5))
        let mouse = { (kind: NSEvent.EventType, by: Double) in
            NSEvent.mouseEvent(
                with: kind, location: page.convert(NSPoint(x: from.x + by, y: from.y + by), to: nil), modifierFlags: [], timestamp: 0,
                windowNumber: controller.window?.windowNumber ?? 0, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!
        }
        page.mouseDown(with: mouse(.leftMouseDown, 0))
        page.mouseDragged(with: mouse(.leftMouseDragged, 20))
        page.mouseUp(with: mouse(.leftMouseUp, 20))
        let wider = (controller.shown.chosen?.frame.width ?? 0) - chosen.frame.width
        expect(abs(wider - 40) <= 1, "20 dots at 50 % are \(wider) points")
        controller.act { $0.key("alt+z") }
        controller.act { $0.key("alt+z") }
    }

    /// Two fingers on a trackpad, and the wheel with ⌘: what is under the pointer stays there.
    private func byHand(_ controller: DocumentWindowController) {
        let page = controller.page
        choose(zoom: "100%", in: controller)
        // Larger pages made it wider than this.
        controller.window?.setContentSize(NSSize(width: 900, height: 640))
        wait()
        guard let clip = page.enclosingScrollView?.contentView else { return }
        let spot = clip.convert(NSPoint(x: clip.bounds.minX + 400, y: clip.bounds.minY + 300), to: nil)
        let under = { page.onPaper(page.convert(spot, from: nil)) }
        let before = under()
        for _ in 0..<20 { controller.zoom(by: 1.05, at: spot) }
        let after = under()
        expect((2.5...2.8).contains(page.zoom), "twenty steps of a hand: \(page.zoom)")
        expect(hypot(after.x - before.x, after.y - before.y) < 1, "what is under the pointer stays: \(before), \(after)")
        let title = "\(Int((page.zoom * 100).rounded()))%"
        choose(zoom: title, in: controller)
        controller.zoom(by: 0.1, at: spot)
        expect(page.zoom == 0.5, "no smaller than 50 %: \(page.zoom)")
        choose(zoom: "100%", in: controller)
        for (flags, larger) in [(CGEventFlags.maskCommand, true), ([], false)] {
            let wheel = CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: 12, wheel2: 0, wheel3: 0)
            wheel?.flags = flags
            guard let event = wheel.flatMap({ NSEvent(cgEvent: $0) }) else { return expect(false, "a wheel") }
            let was = page.zoom
            page.scrollWheel(with: event)
            expect((page.zoom > was) == larger, "the wheel \(larger ? "with" : "without") ⌘: \(was), \(page.zoom)")
        }
    }

    /// The last choice is the next window's too.
    private func nextWindow(_ controller: DocumentWindowController) throws {
        choose(zoom: "125%", in: controller)
        let next = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        defer { next.close() }
        guard let other = next.windowControllers.first as? DocumentWindowController else { return }
        expect(Kept.zoom == .percent(125) && other.page.zoom == 1.25, "the next window shows as large: \(other.page.zoom)")
        choose(zoom: "75%", in: other)
        expect(controller.page.zoom == 1.25, "and each has its own: \(controller.page.zoom)")
    }
}
