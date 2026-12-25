import AppKit
import Core

/// `WriteThen --selftest FOLDER --books BOOK…`: how long the application takes over what people do in long documents, in
/// milliseconds, instead of trying it out. `core/examples/wnspeed.rs` makes such books, and says it of the core alone. Of
/// each thing it tells how long it is until it is drawn, usually and at most, and how much of that the application works:
/// the rest is the Mac's other work, and waiting for the screen. Of a few runs the least counts.
extension SelfTest {
    static var books: [URL] {
        let arguments = CommandLine.arguments
        guard let n = arguments.firstIndex(of: "--books") else { return [] }
        return arguments[(n + 1)...].map { URL(fileURLWithPath: $0) }
    }

    func speed(_ books: [URL]) throws {
        // Whoever reads the output meanwhile gets each line when it comes.
        setvbuf(stdout, nil, _IOLBF, 0)
        for book in books { try autoreleasepool { try Timed(book, self).run() } }
    }
}

private final class Timed {
    private let test: SelfTest
    private let document: Document
    private let controller: DocumentWindowController
    private var page: PageView { controller.page }
    private var window: NSWindow { controller.window! }
    private var session: Session { controller.session }
    private var clip: NSClipView { page.enclosingScrollView!.contentView }

    init(_ book: URL, _ test: SelfTest) throws {
        self.test = test
        print("\n\(book.lastPathComponent)\n\("".padding(toLength: 44, withPad: " ", startingAt: 0))    usual   at most      work  in use")
        var (made, window): (Document?, DocumentWindowController?)
        let documents = NSDocumentController.shared
        let read = Self.took { made = try? Document(contentsOf: book, ofType: Document.writeNow) }
        guard let made else { throw CocoaError(.fileReadCorruptFile) }
        document = made
        let put = Self.took {
            made.makeWindowControllers()
            documents.addDocument(made)
            made.showWindows()
            window = made.windowControllers.first as? DocumentWindowController
            window?.window?.displayIfNeeded()
            CATransaction.flush()
        }
        controller = window!
        Self.say("opening: reading", [read])
        Self.say("opening: the window", [put])
        rest(1)
    }

    // MARK: Clocks

    private static func now() -> Double { Double(DispatchTime.now().uptimeNanoseconds) / 1e6 }

    private struct Took {
        var time, work: Double
    }

    /// The time, and that in which this thread had the processor.
    private static func took(_ what: () -> Void) -> Took {
        let work = { Double(clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID)) / 1e6 }
        let from = Took(time: now(), work: work())
        what()
        return Took(time: now() - from.time, work: work() - from.work)
    }

    /// The memory that is this program's, in megabytes, as Activity Monitor has it.
    private static var inUse: Double {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
        let size = Int(count)
        _ = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: size) { task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count) }
        }
        return Double(info.phys_footprint) / Double(1 << 20)
    }

    /// The processor's time that this program has had, and how often it was woken.
    private static var work: (seconds: Double, wakes: Double) {
        var usage = rusage()
        getrusage(RUSAGE_SELF, &usage)
        let seconds = { (t: timeval) in Double(t.tv_sec) + Double(t.tv_usec) / 1e6 }
        var info = task_power_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_power_info_data_t>.size / MemoryLayout<natural_t>.size)
        let size = Int(count)
        _ = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: size) { task_info(mach_task_self_, task_flavor_t(TASK_POWER_INFO), $0, &count) }
        }
        return (seconds(usage.ru_utime) + seconds(usage.ru_stime), Double(info.task_interrupt_wakeups))
    }

    private static func say(_ name: String, _ took: [Took]) {
        let (all, work) = (took.map(\.time).sorted(), took.map(\.work).sorted())
        let figures = String(
            format: "%9.2f %9.2f %9.2f %7.0f MB", all[all.count / 2], all[all.count - 1], work[work.count / 2], inUse)
        print(name.padding(toLength: 44, withPad: " ", startingAt: 0) + figures)
    }

    /// Does it so many times, and has the window drawn each time.
    private func time(_ name: String, _ times: Int, _ what: (Int) -> Void) {
        print("begin \(name)")
        var took: [Took] = []
        for n in 0..<times {
            autoreleasepool {
                took.append(Self.took {
                    what(n)
                    show()
                })
                rest(0.02)
            }
        }
        Self.say(name, took)
    }

    /// The same for what is not drawn.
    private func part(_ name: String, _ times: Int = 30, _ what: () -> Void) {
        Self.say("  " + name, (0..<times).map { _ in autoreleasepool { Self.took(what) } })
    }

    private func show() {
        window.displayIfNeeded()
        CATransaction.flush()
    }

    /// Lets it do what it does by itself for so many seconds, as an application does. Without a rest between two of them
    /// the time of a key would be that of the screen's next picture.
    private func rest(_ seconds: Double) {
        let end = Date(timeIntervalSinceNow: seconds)
        while let event = NSApp.nextEvent(matching: .any, until: end, inMode: .default, dequeue: true) { NSApp.sendEvent(event) }
        NSApp.updateWindows()
    }

    // MARK: What people do

    private func key(_ sign: String, _ special: NSEvent.SpecialKey? = nil, code: UInt16 = 45, held: NSEvent.ModifierFlags = []) {
        let typed = special.map { String($0.unicodeScalar) } ?? sign
        for kind in [NSEvent.EventType.keyDown, .keyUp] {
            let event = NSEvent.keyEvent(
                with: kind, location: .zero, modifierFlags: held, timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window.windowNumber, context: nil, characters: typed, charactersIgnoringModifiers: typed,
                isARepeat: false, keyCode: code)
            event.map { NSApp.sendEvent($0) }
        }
    }

    /// Puts the insertion point in the text of a page.
    private func go(_ n: Int) {
        let top = controller.shown.pages[n].y
        controller.act { $0.showPage(n) }
        for down in [300.0, 380, 460] {
            controller.act {
                $0.click(x: 200, y: top + down, count: 1)
                $0.release()
            }
            if !controller.shown.palette { return }
        }
    }

    private func wheel(_ points: Int32) {
        guard let event = CGEvent(scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: -points, wheel2: 0, wheel3: 0) else { return }
        NSEvent(cgEvent: event).map { page.enclosingScrollView?.scrollWheel(with: $0) }
    }

    func run() throws {
        let pages = controller.shown.pages.count
        print("\(pages) pages, the window is key: \(window.isKeyWindow), the program is active: \(NSApp.isActive)")
        for (name, n) in [("the start", 0), ("the middle", pages / 2), ("the end", pages - 1)] {
            go(n)
            time("a letter at \(name)", 60) { _ in key("n") }
        }
        go(pages / 2)
        time("a letter, 400 of them", 400) { _ in key("n") }
        parts()
        time("BackSpace", 60) { _ in key("", .delete, code: 51) }
        time("Return", 20) { _ in key("", .carriageReturn, code: 36) }
        time("an arrow down", 60) { _ in key("", .downArrow, code: 125) }
        // AppKit has its menu's title blink meanwhile. It asks a key event made here for its place on the keyboard.
        time("⌘B", 40) { _ in test.pressed(11, .maskCommand).map { NSApp.sendEvent($0) } }
        time("a click", 20) { _ in go(pages / 2) }
        menus()

        time("scrolling by 40 points", 200) { n in controller.scroll(to: controller.top + 40) }
        time("scrolling with a wheel", 200) { n in wheel(40) }
        let most = page.frame.height - clip.bounds.height
        time("the scroll bar dragged", 60) { n in
            let part: Double = Double(n * 37 % 60) / 60.0
            controller.scroll(to: most * part)
        }
        time("the window made larger", 20) { n in window.setContentSize(NSSize(width: 660 + n, height: 720 + n)) }

        saving()
        controller.act { $0.toggleMarkers() }
        time("a letter, with markers", 60) { _ in key("n") }
        saving()
        controller.act { $0.toggleMarkers() }
        try printing(pages)
        typing(pages)
        atRest()
        document.updateChangeCount(.changeCleared)
        document.close()
        rest(1)
        print("closed: \(Int(Self.inUse)) MB")
    }

    /// Of a letter, what each thing takes that is done for it.
    private func parts() {
        time("nothing but drawing", 40) { _ in page.needsDisplay = true }
        part("the core: a letter") { session.type("n") }
        part("the core and reading: the view") { _ = session.view }
        part("the format") { _ = session.format }
        part("the styles") { _ = session.styles }
        part("what a screen reader finds") { _ = session.reading }
        part("the page's size and its cursors") { page.fit() }
        part("telling the screen reader") { page.tellReader() }
        part("the ruler") {
            controller.ruler.show(controller.format.ruler, paperLeft: page.paperLeft - clip.bounds.minX, zoom: page.zoom)
        }
        part("the pop-up in the title bar") { controller.popUps.show(zoom: page.zoom) }
        part("whether it is changed") { document.updateChangeCount(session.changed ? .changeDone : .changeCleared) }
        part("the panels") { Panels.update(controller) }
        part("all of it, not drawn") { controller.act { $0.type("n") } }
        show()
    }

    private func menus() {
        controller.act { _ in }
        for menu in MainMenu.shared.bar.items.compactMap(\.submenu) {
            part("the menu \(menu.name), as it opens", 5) {
                controller.act { _ in }
                menu.update()
            }
        }
    }

    private func saving() {
        key("n")
        print("begin a copy for recovery")
        var (held, whole): ([Took], [Took]) = ([], [])
        for _ in 0..<8 {
            key("n")
            var done = false
            let from = Self.now()
            held.append(Self.took { document.autosave(withImplicitCancellability: false) { _ in done = true } })
            while !done { rest(0.005) }
            whole.append(Took(time: Self.now() - from, work: 0))
        }
        Self.say("a copy for recovery: nobody can type for", held)
        Self.say("a copy for recovery: until it is there", whole)
        let file = test.folder.appendingPathComponent("saved book.wn")
        (held, whole) = ([], [])
        for _ in 0..<5 {
            key("n")
            var done = false
            let from = Self.now()
            held.append(Self.took { document.save(to: file, ofType: Document.writeNow, for: .saveToOperation) { _ in done = true } })
            while !done { rest(0.005) }
            whole.append(Took(time: Self.now() - from, work: 0))
        }
        Self.say("saving: nobody can type for", held)
        Self.say("saving: until it is there", whole)
        try? FileManager.default.removeItem(at: file)
    }

    private func printing(_ pages: Int) throws {
        time("Print Preview opens", 3) { _ in
            Preview.show(controller)
            Preview.content?.window?.displayIfNeeded()
        }
        guard let sheets = Preview.sheets else { return }
        let show = { Preview.content?.window?.displayIfNeeded() }
        time("  its next page", 20) { _ in
            sheets.lay(turn: 1)
            show()
        }
        sheets.view = .many
        time("  many pages, the next", 20) { _ in
            sheets.lay(turn: 1)
            show()
        }
        Preview.end()
        controller.comeToFront()
        let pdf = test.folder.appendingPathComponent("book.pdf")
        let settings: [NSPrintInfo.AttributeKey: Any] = [.jobDisposition: NSPrintInfo.JobDisposition.save, .jobSavingURL: pdf]
        var operation: NSPrintOperation?
        print("begin Print")
        Self.say("Print: until the panel can come", [Self.took { operation = try? document.printOperation(withSettings: settings) }])
        guard let operation else { return }
        (operation.showsPrintPanel, operation.showsProgressPanel) = (false, false)
        Self.say("Print: all pages as a PDF", [Self.took { _ = operation.run() }])
        try? FileManager.default.removeItem(at: pdf)
    }

    /// As many letters as somebody types in half an hour, a page further after every 200, with the copies made meanwhile.
    private func typing(_ pages: Int) {
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(page)
        rest(2)
        print("begin much typing")
        let before = Self.inUse
        var (took, between): ([Took], [Took]) = ([], [])
        let count = 6_000
        for n in 0..<count {
            autoreleasepool {
                if n % 200 == 0 { go(n / 200 * 13 % pages) }
                took.append(Self.took {
                    n % 6 == 5 ? key(" ", code: 49) : key("n")
                    show()
                })
                between.append(Self.took { rest(0.01) })
            }
            if took[n].time > 50 { print("  letter \(n) took \(Int(took[n].time)) ms, \(Int(took[n].work)) of work") }
            if n % 1000 == 999 { print("  after \(n + 1) letters \(String(format: "%.1f", Self.inUse)) MB") }
        }
        Self.say("\(count) letters", took)
        Self.say("  what it does between them, and 10 ms", between)
        let over = [16.7, 33, 50, 100].map { most in took.filter { $0.time > most }.count }
        print("  longer than 16.7, 33, 50 and 100 ms: \(over)")
        rest(3)
        print("  \(String(format: "%.1f", Self.inUse - before)) MB more in use than before them")
    }

    private func atRest() {
        let measure = { (name: String) in
            self.rest(2)
            print("begin at rest: \(name)")
            let (before, seconds) = (Self.work, 10.0)
            self.rest(seconds)
            let after = Self.work
            print(String(
                format: "at rest: %@: %.2f %% of a processor, woken %.1f times a second", name,
                100 * (after.seconds - before.seconds) / seconds, (after.wakes - before.wakes) / seconds))
        }
        measure("the insertion point blinks, the window is key: \(window.isKeyWindow)")
        controller.act { $0.key("alt+a") }
        measure("all is selected")
        controller.act { $0.key("Left") }
        window.orderOut(nil)
        measure("the window is not there")
        window.makeKeyAndOrderFront(nil)
        window.miniaturize(nil)
        measure("the window is in the Dock")
        window.deminiaturize(nil)
        rest(2)
    }
}
