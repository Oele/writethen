import AppKit
import Core

/// Tries out that what was not saved comes back, and that what was given up does not. It takes a program that
/// is ended and started again: mac/crash-test.sh does that, with a copy of the application that has an
/// identifier of its own, as `WriteThen --selftest-crash STEP --folder FOLDER`. Other than in `SelfTest` the
/// application starts, runs and asks as it does for anyone, and this looks on from a thread of its own.
final class CrashTest {
    static let shared = CrashTest(CommandLine.arguments)

    private let step: String
    private let folder: URL
    private var file: URL { folder.appendingPathComponent("saved.wn") }

    private static let (saved, changed, never) = ("As it was saved.", "Changed. ", "Never saved.")
    private static let given = "Given up. "

    private init?(_ arguments: [String]) {
        let after = { (name: String) in
            arguments.firstIndex(of: name).flatMap { $0 + 1 < arguments.count ? arguments[$0 + 1] : nil }
        }
        // Two names with a value each: macOS takes a value without a name for a file to open.
        guard let step = after("--selftest-crash"), let folder = after("--folder") else { return nil }
        (self.step, self.folder) = (step, URL(fileURLWithPath: folder, isDirectory: true))
    }

    /// Before anything is opened: the documents and the settings of whoever runs this stay out of it.
    func prepare() {
        guard Bundle.main.bundleIdentifier != "org.writethen.WriteThen" else {
            print("mac/crash-test.sh runs this, in a copy of the application")
            exit(2)
        }
        let log = folder.appendingPathComponent("log.txt").path
        freopen(log, "a", stdout)
        freopen(log, "a", stderr)
        setlinebuf(stdout)
        print("-- \(step)")
        Recovery.folder = folder.appendingPathComponent("unsaved", isDirectory: true)
        DefaultDocument.file = folder.appendingPathComponent("default/WriteThen Default Document.wn")
        WordLists.own = folder.appendingPathComponent("default/Own Words.txt")
        // A look was chosen at another time, but for the step that is about that.
        Kept.lookIsChosen = step != "first-look"
        print("      there are \(copies)")
        let done = NSApplication.didFinishRestoringWindowsNotification
        _ = NotificationCenter.default.addObserver(forName: done, object: nil, queue: nil) { _ in
            print("      macOS itself has opened \(self.list)")
        }
        // After a crash this is not there.
        atexit { CrashTest.shared?.say("left") }
        say("pid", "\(getpid())")
    }

    func run() {
        // The others need not wait as long as a user does.
        if step != "write" { NSDocumentController.shared.autosavingDelay = 1 }
        Thread.detachNewThread {
            self.tryOut()
            // By now it was killed, or it has quit.
            sleep(20)
            self.main {
                print("WRONG \(self.step): it goes on, with \(self.list), and asks \(self.asked)")
                // Not to be in the way of the next step.
                for document in self.documents { document.forgetCopy() }
            }
            exit(1)
        }
    }

    private func tryOut() {
        switch step {
        case "write":
            nothing()
            write(Self.changed, Self.never)
            // macOS writes down which windows there are after a while.
            sleep(3)
            say("ready")
        case "back":
            back()
            sleep(3)
            say("ready")
        case "close":
            close()
            say("ready")
            begin { NSApp.terminate(nil) }
        case "discard":
            quit { self.begin { NSApp.terminate(nil) } }
            _ = click(Self.discard)
        case "review":
            quit { self.begin { NSApp.terminate(nil) } }
            guard click(["Review Changes"]) else { return }
            for _ in 1...2 where !dontSave() { begin { NSApp.terminate(nil) } }
        case "copy":
            copy()
        case "accents":
            accents()
            main { self.giveUp() }
            say("ready")
            begin { NSApp.terminate(nil) }
        case "quit":
            // The script does it, as the Dock would.
            quit {}
            _ = click(Self.discard)
        case "logout":
            logOut()
        case "after-logout":
            after(other: "Given up.")
        case "unasked":
            unasked()
        case "after-unasked":
            after(other: "Last. Given up.")
        case "write-word":
            writeWord()
            say("ready")
        case "back-word":
            backWord()
            say("ready")
            begin { NSApp.terminate(nil) }
        case "first-look":
            firstLook()
            say("ready")
            begin { NSApp.terminate(nil) }
        case "nothing", "unreadable":
            // The script has put something there that cannot be read, and that is given up.
            if step == "unreadable" { _ = click(["Discard"]) }
            nothing()
            say("ready")
            begin { NSApp.terminate(nil) }
        default:
            expect(false, "a step \(step)")
        }
    }

    // MARK: Steps

    /// Nothing of the last time is there. macOS may have opened windows again, but not with what was given up.
    private func nothing() {
        settle()
        look("start")
        let (list, count) = main { (self.list, self.documents.count) }
        expect(main { !self.documents.contains { $0.isDocumentEdited || self.text($0).contains("Given up") } }, "nothing comes back: \(list)")
        expect(copies.isEmpty, "no copies: \(copies)")
        expect(main { self.asked.isEmpty }, "no questions: \(main { self.asked })")
        if UserDefaults.standard.bool(forKey: "NSQuitAlwaysKeepsWindows") {
            expect((1...2).contains(count), "a window, and none more than there was")
        } else {
            expect(count == 1 && main { self.windows.count == 1 && self.text(self.documents[0]).isEmpty }, "one empty window")
        }
    }

    /// Whoever has never chosen between Modern and Classic is asked: once, in one window, and not before what came back
    /// has been told of.
    private func firstLook() {
        wait { self.asked.count == 2 }
        settle()
        let first = main { self.asked }
        expect(first.count == 2 && first.allSatisfy { $0.contains("was brought back") }, "first what came back: \(first)")
        // One by one: over the other window there is a question still.
        for left in [1, 0] {
            main {
                guard let window = self.windows.last(where: { $0.attachedSheet != nil }), let sheet = window.attachedSheet else { return }
                window.endSheet(sheet, returnCode: .alertFirstButtonReturn)
            }
            guard left == 1 else { break }
            sleep(2)
            let asked = main { self.asked }
            expect(asked.count == 1 && asked[0].contains("was brought back"), "and nothing over the other: \(asked)")
        }
        wait { self.asked.contains { $0.contains("Modern or Classic?") } }
        sleep(1)
        look("choice")
        let asked = main { self.asked }
        expect(asked.count == 1 && asked[0].contains("Modern or Classic?"), "then one question, for a look: \(asked)")
        _ = click(["OK"])
        let chosen = wait { self.asked.isEmpty && Kept.lookIsChosen && !Kept.classic }
        expect(chosen, "Modern was chosen, and that is kept")
        main { self.documents.forEach { $0.close() } }
    }

    /// Writes in a document that has a file and in one that has none, until there are copies of both.
    private func write(_ first: String, _ second: String) {
        main {
            if !FileManager.default.fileExists(atPath: self.file.path) {
                let new = Session(measurer: Fonts.shared)
                new.type(Self.saved)
                do { try new.file.write(to: self.file) } catch { print("WRONG \(error)") }
            }
            if self.other == nil { NSDocumentController.shared.newDocument(nil) }
            // First, or macOS would put the file's window in place of an empty one.
            self.type(second, in: self.other)
            NSDocumentController.shared.openDocument(withContentsOf: self.file, display: true) { _, _, error in
                if let error { print("WRONG \(error)") }
            }
        }
        wait { self.filed?.windowControllers.isEmpty == false }
        let before = try? Data(contentsOf: file)
        main { self.type(first, in: self.filed) }
        let written = wait { self.documents.count == 2 && self.documents.allSatisfy(self.isKept) }
        expect(written && copies.filter { $0.hasSuffix(".wn") }.count == 2, "two changed documents, with copies: \(main { self.list }), \(copies)")
        expect(before != nil && before == (try? Data(contentsOf: file)), "the file is as it was")
    }

    /// Both are there again after a kill, each once. The one with a file is saved, the other is left.
    private func back() {
        wait { self.documents.filter { self.sheet($0) != nil }.count == 2 }
        settle()
        look("back")
        expect(main { self.documents.count == 2 && self.windows.count == 2 }, "two documents, in two windows: \(main { self.list })")
        let right = main {
            self.documents.allSatisfy { $0.isDocumentEdited }
                && self.filed.map(self.text) == Self.changed + Self.saved && self.other.map(self.text) == Self.never
        }
        expect(right, "one with its file and one without, both changed")
        expect(main { self.asked.count == 2 && self.asked.allSatisfy { $0.contains("was brought back") } }, "it says so: \(main { self.asked })")
        endSheets()
        main { self.filed?.save(nil) }
        wait { self.filed?.isDocumentEdited == false }
        expect(main { self.filed?.isDocumentEdited == false && self.asked.isEmpty }, "Save asks nothing: \(main { self.asked })")
        let now = main { (try? Data(contentsOf: self.file)).flatMap { Session(document: $0, measurer: Fonts.shared) }?.text(lineBreaks: false) }
        expect(now?.hasPrefix(Self.changed + Self.saved) == true, "it is in its file: \(now ?? "")")
        wait { self.copies.count == 2 }
        expect(copies.count == 2 && copies.contains { $0.hasSuffix(".wn") }, "the other one still has its copy: \(copies)")
    }

    /// A document of Word that the script has put there, with comments, which WriteThen leaves out.
    private var letter: URL { folder.appendingPathComponent("letter.docx") }
    private var ofWord: Document? { documents.first { $0.fileURL?.lastPathComponent == letter.lastPathComponent } }

    private func writeWord() {
        nothing()
        main {
            NSDocumentController.shared.openDocument(withContentsOf: self.letter, display: true) { _, _, error in
                if let error { print("WRONG \(error)") }
            }
        }
        wait { self.ofWord.flatMap(self.sheet) != nil }
        expect(main { self.asked.contains { $0.contains("WriteThen left out 2 comments") } }, "what was left out: \(main { self.asked })")
        endSheets()
        main { self.type(Self.changed, in: self.ofWord) }
        expect(wait { self.ofWord.map(self.isKept) == true }, "a changed document of Word, with a copy: \(main { self.list }), \(copies)")
    }

    /// It goes on in its file, and what is lost there is asked about, as it would have been before.
    private func backWord() {
        let before = try? Data(contentsOf: letter)
        wait { self.ofWord.flatMap(self.sheet) != nil }
        settle()
        let right = main { self.ofWord?.isDocumentEdited == true && self.ofWord.map(self.text)?.hasPrefix(Self.changed) == true }
        expect(right && main { self.asked.contains { $0.contains("was brought back") } }, "the document of Word is back: \(main { self.list }), \(main { self.asked })")
        endSheets()
        begin { self.ofWord?.save(nil) }
        wait { !self.asking.isEmpty }
        look("word-lost")
        expect(main { self.asked.contains { $0.contains("cannot save everything that is in “letter.docx”") && $0.contains("2 comments") } }, "what would be lost: \(main { self.asked })")
        _ = click(["Replace"])
        expect(wait { self.ofWord?.isDocumentEdited == false }, "it is saved: \(main { self.list })")
        let after = try? Data(contentsOf: letter)
        expect(after?.starts(with: [0x50, 0x4b]) == true && after != before, "in its file, as a document of Word")
        wait { self.copies.isEmpty }
        expect(copies.isEmpty, "no copies: \(copies)")
        main { self.documents.forEach { $0.close() } }
    }

    /// The one that was not saved is there once more, and is closed without saving. AppKit asks, and nothing
    /// is left to ask when it quits. Before that a click on the icon in the Dock gives an empty one.
    private func close() {
        wait { self.other.flatMap(self.sheet) != nil }
        settle()
        look("close")
        let right = main {
            self.other.map(self.text) == Self.never && self.documents.count <= 2
                && self.documents.allSatisfy { $0.isDocumentEdited == ($0.fileURL == nil) }
        }
        expect(right, "what was saved does not come back, the other does: \(main { self.list })")
        endSheets()
        // The one that came back has a name that AppKit does not count.
        let names = main { () -> [String?] in
            NSDocumentController.shared.newDocument(nil)
            NSDocumentController.shared.newDocument(nil)
            let new = self.documents.filter { self.text($0).isEmpty && $0.fileURL == nil }
            defer { new.forEach { $0.close() } }
            return [self.other?.displayName] + new.map(\.displayName)
        }
        expect(names.count == 3 && Set(names).count == 3, "new ones have names of their own: \(names)")
        let window = main { self.other?.windowControllers.first?.window }
        begin { window?.performClose(nil) }
        _ = dontSave()
        wait { self.other == nil }
        expect(main { self.other == nil }, "closed: \(main { self.list })")
        wait { self.copies.isEmpty }
        expect(copies.isEmpty, "no copies: \(copies)")
        main { self.documents.forEach { $0.close() } }
        let dock = event("rapp")
        begin { self.send(dock) }
        wait { !self.windows.isEmpty }
        expect(main { self.windows.count == 1 && self.documents.map(self.text) == [""] }, "the Dock gives an empty one: \(main { self.list })")
    }

    /// Asked on closing or quitting whether to keep a new document, its user saves it in another format. That is
    /// a copy, which lacks what the format has no place for: the document stays open and unsaved. In WriteThen's
    /// own format it closes.
    private func copy() {
        nothing()
        let (one, two) = ("Not in its own file.", "Nor is this.")
        open([one])
        closeWindow(of: one)
        var written = save("closing", as: "Text")
        expect(written == one, "there is a copy as Text: \(written ?? "none")")
        _ = stays([one], "closed and saved as Text")

        open([one, two])
        begin { NSApp.terminate(nil) }
        guard click(["Review Changes"]) else { return }
        written = save("quitting", as: "MacWrite")
        expect(written == one || written == two, "there is a copy as MacWrite: \(written ?? "none")")
        let stopped = stays([one, two], "quit and saved as MacWrite")
        say("ready")
        guard stopped else { return }

        closeWindow(of: one)
        written = save("own", as: "WriteThen (.wn, opens in WriteNow 4 too)")
        wait { self.documents.count == 1 }
        expect(main { self.documents.map(self.text) == [two] }, "saved in its own format it closes: \(main { self.list })")
        wait { self.copies.count == 2 }
        expect(written == one && copies.count == 2, "and is in its file, without a copy for after a crash: \(written ?? "none"), \(copies)")
        main { self.giveUp() }
        begin { NSApp.terminate(nil) }
    }

    /// Closes everything without a question.
    private func giveUp() {
        for document in documents {
            document.updateChangeCount(.changeCleared)
            document.close()
        }
    }

    /// New documents with these texts, next to those that are there, and each with its copy for after a crash.
    private func open(_ texts: [String]) {
        main {
            for text in texts where !self.documents.contains(where: { self.text($0) == text }) {
                let empty = { self.documents.first { self.text($0).isEmpty } }
                if empty() == nil { NSDocumentController.shared.newDocument(nil) }
                self.type(text, in: empty())
            }
        }
        expect(wait { self.documents.count == texts.count && self.documents.allSatisfy(self.isKept) }, "open: \(main { self.list })")
    }

    private func closeWindow(of text: String) {
        begin { self.documents.first { self.text($0) == text }?.windowControllers.first?.window?.performClose(nil) }
    }

    /// Whether the documents with these texts, and no others, are open and unsaved, and nothing is asked.
    private func stays(_ texts: [String], _ what: String) -> Bool {
        // By then a window that was to close has done so, and AppKit has gone on with the next one.
        sleep(2)
        look(what)
        let right = main {
            self.asking.isEmpty && self.windows.count == texts.count && Set(self.documents.map(self.text)) == Set(texts)
                && self.documents.allSatisfy { $0.isDocumentEdited && $0.fileURL == nil && self.isKept($0) }
        }
        expect(right, "\(what), it stays open and unsaved: \(main { self.list }), \(copies), and asks \(main { self.asked })")
        return right
    }

    /// Whether there is a copy for after a crash.
    private func isKept(_ document: Document) -> Bool {
        document.autosavedContentsFileURL.map { FileManager.default.fileExists(atPath: $0.path) } ?? false
    }

    /// Quits with two changed documents.
    private func quit(by quitting: () -> Void) {
        nothing()
        write(Self.given, Self.given)
        say("ready")
        quitting()
    }

    private func code(_ name: String) -> UInt32 { name.utf8.reduce(0) { $0 << 8 | UInt32($1) } }

    /// An event as macOS sends it to every program. One may send it to itself without asking the user.
    private func event(_ name: String) -> NSAppleEventDescriptor {
        NSAppleEventDescriptor(
            eventClass: code("aevt"), eventID: code(name),
            targetDescriptor: NSAppleEventDescriptor(processIdentifier: getpid()), returnID: -1, transactionID: 0)
    }

    /// It is handled at once, by the thread that sends it: for the main thread.
    private func send(_ event: NSAppleEventDescriptor) {
        do { _ = try event.sendEvent(options: .noReply, timeout: 10) } catch { expect(false, "the event is sent: \(error)") }
    }

    /// A logout, by the event of Quit with that for a reason. If macOS asks what to do with the documents they are
    /// given up, and otherwise they have to be there again.
    private func logOut() {
        let logout = event("quit")
        logout.setAttribute(NSAppleEventDescriptor(enumCode: code("rlgo")), forKeyword: code("why?"))
        quit {
            begin { self.send(logout) }
        }
        guard wait(10, until: { self.button(Self.discard) != nil }) else {
            print("      logout: macOS does not ask, and WriteThen goes on")
            exit(0)
        }
        say("asked")
        _ = click(Self.discard)
    }

    /// The end without a question, as AppKit makes it: it tells that it ends, closes what is open, and goes. What
    /// was typed just before that has no copy yet.
    private func unasked() {
        quit {
            begin {
                self.type("Last. ", in: self.other)
                NotificationCenter.default.post(name: NSApplication.willTerminateNotification, object: NSApp)
                print("      unasked: told that it ends, it has \(self.copies)")
                self.documents.forEach { $0.close() }
                print("      unasked: with everything closed it has \(self.copies)")
                exit(0)
            }
        }
    }

    /// What was changed at such an end is there again, or it was given up.
    private func after(other text: String) {
        if isThere("asked") {
            nothing()
        } else {
            wait { self.documents.filter { self.sheet($0) != nil }.count == 2 }
            settle()
            look("after")
            let right = main {
                self.documents.count == 2 && self.windows.count == 2 && self.documents.allSatisfy { $0.isDocumentEdited }
                    && self.filed.map(self.text)?.hasPrefix(Self.given) == true && self.other.map(self.text) == text
            }
            expect(right, "nobody was asked, and both are back: \(main { self.list })")
            endSheets()
            expect(main { self.documents.count == 2 && self.documents.allSatisfy { $0.isDocumentEdited } }, "both stay: \(main { self.list })")
            // Given up now, as after Don't Save.
            main { self.documents.forEach { $0.close() } }
            wait { self.copies.isEmpty }
            expect(copies.isEmpty, "no copies: \(copies)")
        }
        main { self.documents.forEach { $0.close() } }
        say("ready")
        begin { NSApp.terminate(nil) }
    }

    // MARK: Questions

    private static let discard = ["Discard Changes", "Quit Anyway"]

    /// What asks something: sheets, and the one that holds everything else up.
    private var asking: [NSWindow] { [NSApp.modalWindow].compactMap { $0 } + NSApp.windows.compactMap { $0.attachedSheet } }
    private var asked: [String] {
        asking.map { window in
            let (texts, buttons) = (all(NSTextField.self, in: window.contentView), all(NSButton.self, in: window.contentView))
            return (texts.map { $0.stringValue } + buttons.map { "[\($0.title)]" }).joined(separator: " ")
        }
    }

    private func all<Kind: NSView>(_ kind: Kind.Type, in view: NSView?) -> [Kind] {
        guard let view else { return [] }
        return ((view as? Kind).map { [$0] } ?? []) + view.subviews.flatMap { all(kind, in: $0) }
    }

    private func sheet(_ document: Document) -> NSWindow? { document.windowControllers.first?.window?.attachedSheet }

    /// OK, to what WriteThen itself tells.
    private func endSheets() {
        main {
            for document in self.documents {
                guard let sheet = self.sheet(document) else { continue }
                sheet.sheetParent?.endSheet(sheet, returnCode: .alertFirstButtonReturn)
            }
        }
        wait { self.asking.isEmpty }
    }

    /// The first button there is with one of these titles.
    private func button(_ titles: [String]) -> NSButton? {
        (asking + NSApp.windows.filter { $0.isVisible }).lazy.flatMap { self.all(NSButton.self, in: $0.contentView) }.first { button in
            titles.contains { button.title.replacingOccurrences(of: "’", with: "'").hasPrefix($0) }
        }
    }

    /// Clicks the button of a question that has one of these titles.
    private func click(_ titles: [String]) -> Bool {
        let button = { self.button(titles) }
        let found = wait { button() != nil }
        // It comes into view first.
        usleep(500_000)
        look(titles[0])
        let windows = main { NSApp.windows.filter { $0.isVisible }.map { "\(Swift.type(of: $0)) “\($0.title)”" } }
        expect(found, "\(titles[0]): \(main { self.asked })\(found ? "" : " in \(windows)")")
        guard found else { return false }
        let window = main { button()?.window }
        begin {
            button()?.performClick(nil)
            // What holds everything up sees that it is over at the next event.
            let event = NSEvent.otherEvent(
                with: .applicationDefined, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: 0, context: nil,
                subtype: 0, data1: 0, data2: 0)
            if let event { NSApp.postEvent(event, atStart: false) }
        }
        wait { !self.asking.contains { $0 === window } }
        return true
    }

    /// Don't Save. For a new document macOS asks that in a save panel, where the button is called Delete. Another
    /// process draws it, so the script clicks it. False if that does not go: then the document is closed as it is
    /// after Delete, but AppKit does not go on with what it asked for.
    private func dontSave() -> Bool {
        let titles = ["Don't Save", "Delete"]
        let panel = { self.asking.lazy.compactMap { $0 as? NSSavePanel }.first }
        wait { panel() != nil || self.button(titles) != nil }
        guard let asked = main({ panel() }) else { return click(titles) }
        sleep(1)
        look("Delete")
        press("button Delete")
        if wait(5, until: { !self.asking.contains { $0 === asked } }) {
            expect(true, "Delete")
            return true
        }
        print("      \(step): nobody can click Delete here, and the document is closed without it")
        main {
            asked.cancel(nil)
            self.other?.updateChangeCount(.changeCleared)
            self.other?.close()
        }
        return false
    }

    /// Has the script choose something in that save panel: "button Delete", or "format Text" for a format of
    /// WriteThen's own menu there.
    private func press(_ what: String) {
        say("press", what)
        for _ in 0..<400 where isThere("press") { usleep(100_000) }
    }

    /// Saves the new document that macOS asks about in a format of that menu, where the panel proposes to: it does
    /// not listen to another folder or name from here. The text that is in the file then, which goes after that.
    /// What the script cannot reach is done from here, which the log tells.
    private func save(_ name: String, as format: String) -> String? {
        let panel = { self.asking.lazy.compactMap { $0 as? NSSavePanel }.first }
        wait { panel() != nil || self.button(["Save"]) != nil }
        // A macOS that asks first has the panel after that.
        if main({ panel() }) == nil { _ = click(["Save"]) }
        wait { panel() != nil }
        guard let asked = main({ panel() }) else {
            expect(false, "a save panel: \(main { self.asked })")
            return nil
        }
        sleep(1)
        let menu = { self.all(NSPopUpButton.self, in: asked.accessoryView).first }
        if main({ menu()?.titleOfSelectedItem }) != format {
            press("format \(format)")
            if !wait(2, until: { menu()?.titleOfSelectedItem == format }) {
                print("      \(step): the script cannot choose \(format), and it is chosen without it")
                main {
                    guard let formats = menu() else { return }
                    formats.selectItem(withTitle: format)
                    formats.sendAction(formats.action, to: formats.target)
                }
            }
        }
        look("\(name) Save")
        press("button Save")
        let isOver = { !self.asking.contains { $0 === asked } }
        if !wait(5, until: isOver) {
            print("      \(step): the script cannot click Save, and it is pressed without it")
            begin { asked.ok(nil) }
            wait(until: isOver)
        }
        guard let file = main({ asked.url }) else {
            print("      \(step): the panel has no file")
            return nil
        }
        wait(5) { FileManager.default.fileExists(atPath: file.path) }
        guard let data = try? Data(contentsOf: file) else {
            print("      \(step): there is no \(file.path)")
            return nil
        }
        try? FileManager.default.removeItem(at: file)
        print("      \(step): \(file.path)")
        let text = main { Session(document: data, measurer: Fonts.shared)?.text(lineBreaks: false) } ?? String(data: data, encoding: .utf8)
        return text?.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    // MARK: A key that is held

    /// The e is held after "Ren" until macOS shows the list of its accents, and one is chosen, by its number and by the
    /// arrows. Which one a number stands for is macOS's own. On a Mac where no list comes that is told: it is no fault
    /// of WriteThen.
    private func accents() {
        nothing()
        guard let window = main({ self.documents.first?.windowControllers.first as? DocumentWindowController }) else {
            return expect(false, "a document has a window")
        }
        let keyboard = main { window.page.inputContext?.selectedKeyboardInputSource.map { "\($0)" } ?? "unknown" }
        let wanted = UserDefaults.standard.object(forKey: "ApplePressAndHoldEnabled").map { "\($0)" }
        print("      accents: the keyboard is \(keyboard), ApplePressAndHoldEnabled is \(wanted ?? "not set")")
        var byScript = true
        for classic in [false, true] {
            main { Look.isClassic = classic }
            for arrows in [false, true] {
                let name = "\(classic ? "Classic" : "Modern"), by \(arrows ? "arrows" : "number")"
                var chosen = choose(name, arrows: arrows, byScript: byScript, in: window)
                if chosen == nil, byScript {
                    byScript = false
                    chosen = choose(name, arrows: arrows, byScript: byScript, in: window)
                }
                guard let chosen else { return print("      accents: no list for a held key on this Mac, and nothing was tried") }
                expect(isAccented(chosen), "\(name): the accent takes the place of its letter: “\(chosen)”")
            }
        }
        main { Look.isClassic = false }
    }

    /// "Ren" and one letter more, an e with an accent.
    private func isAccented(_ text: String) -> Bool {
        let letters = text.decomposedStringWithCanonicalMapping.unicodeScalars.dropFirst(3)
        return text.count == 4 && text.hasPrefix("Ren") && letters.first == "e" && letters.count > 1
    }

    /// The text after that; nil if there was no list. The keys come from the script, as from the keyboard, or from here
    /// as AppKit hands them on.
    private func choose(_ name: String, arrows: Bool, byScript: Bool, in window: DocumentWindowController) -> String? {
        let text = { window.session.reading.text }
        main {
            window.act {
                $0.key("alt+a")
                $0.type("Ren")
            }
            NSApp.activate(ignoringOtherApps: true)
            window.window?.makeKeyAndOrderFront(nil)
            window.window?.makeFirstResponder(window.page)
        }
        wait(3) { window.window?.isKeyWindow == true }
        let before = shown(near: window)
        if byScript { press("hold e") } else { key(14, held: true, in: window) }
        var list: [String] = []
        for _ in 0..<7 where list.isEmpty {
            usleep(300_000)
            list = shown(near: window).filter { before[$0.key] == nil }.values.sorted()
        }
        let held = main(text)
        look(name + (byScript ? "" : " from here"))
        switch (byScript, arrows) {
        case (true, false): press("type 2")
        case (true, true): press("code 124 124 36")
        case (false, false): key(19, in: window)
        case (false, true): for code: CGKeyCode in [124, 124, 36] { key(code, in: window) }
        }
        wait(2) { self.isAccented(text()) }
        // Nothing more comes after it.
        usleep(300_000)
        let after = main(text)
        print("      accents: \(name), keys from \(byScript ? "the script" : "here"): “\(held)”, \(list), “\(after)”")
        if !list.isEmpty || isAccented(after) { return after }
        // Should there be one all the same, it is not to be in the way.
        if byScript { press("code 53") } else { key(53, in: window) }
        return nil
    }

    /// What there is on the screen near the insertion point besides the document, by the numbers of the windows.
    private func shown(near controller: DocumentWindowController) -> [Int: String] {
        main { () -> [Int: String] in
            guard let window = controller.window, let caret = controller.shown.caret, let screen = NSScreen.screens.first else {
                return [:]
            }
            let place = window.convertToScreen(controller.page.convert(controller.page.inView(caret), to: nil))
            // The window server counts from the top.
            let around = CGRect(x: place.minX - 200, y: screen.frame.maxY - place.maxY - 120, width: 400, height: 260)
            let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
            var found: [Int: String] = [:]
            for one in all as? [[String: Any]] ?? [] {
                guard let number = one[kCGWindowNumber as String] as? Int, number != window.windowNumber,
                    let sides = one[kCGWindowBounds as String] as? NSDictionary,
                    let bounds = CGRect(dictionaryRepresentation: sides as CFDictionary),
                    // Less wide is what tells of the keyboard's language.
                    (120..<700).contains(bounds.width), bounds.height < 200, bounds.intersects(around)
                else { continue }
                found[number] = "\(one[kCGWindowOwnerName as String] as? String ?? "") \(bounds)"
            }
            return found
        }
    }

    /// A key once, or held with its repeats.
    private func key(_ code: CGKeyCode, held: Bool = false, in controller: DocumentWindowController) {
        let send = { (down: Bool, again: Bool) in
            self.main {
                let made = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)
                made?.setIntegerValueField(.keyboardEventAutorepeat, value: again ? 1 : 0)
                if let made, let event = NSEvent(cgEvent: made) { controller.window?.sendEvent(event) }
            }
        }
        send(true, false)
        if held {
            usleep(400_000)
            for _ in 0..<15 {
                send(true, true)
                usleep(80_000)
            }
        }
        send(false, false)
    }

    // MARK: Documents

    private var documents: [Document] { NSDocumentController.shared.documents.compactMap { $0 as? Document } }
    /// The one with the file, and the one without.
    private var filed: Document? { documents.first { $0.fileURL?.lastPathComponent == file.lastPathComponent } }
    private var other: Document? { documents.first { $0.fileURL == nil } }

    private var windows: [NSWindow] { NSApp.windows.filter { $0.isVisible && $0.windowController is DocumentWindowController } }

    private var list: String {
        let each = documents.map { document in
            "\(document.displayName ?? "") (\(document.fileURL == nil ? "no file" : "file")\(document.isDocumentEdited ? ", changed" : "")) “\(text(document))”"
        }
        return "\(each) in \(windows.count) windows"
    }

    private func text(_ document: Document) -> String {
        document.session.text(lineBreaks: false).trimmingCharacters(in: .whitespacesAndNewlines)
    }

    /// Types at the start.
    private func type(_ text: String, in document: Document?) {
        guard let window = document?.windowControllers.first as? DocumentWindowController else {
            return print("WRONG no window to type in: \(list)")
        }
        window.act { session in
            for key in ["Home", "alt+Up", "alt+Up"] { _ = session.key(key) }
            session.type(text)
        }
    }

    private var copies: [String] { ((try? FileManager.default.contentsOfDirectory(atPath: Recovery.folder.path)) ?? []).sorted() }

    // MARK: Two threads and a script

    private func expect(_ right: Bool, _ what: String) { print("\(right ? "ok   " : "WRONG") \(step): \(what)") }

    /// Tells the script something, by a file.
    private func say(_ name: String, _ what: String = "") {
        do { try Data(what.utf8).write(to: folder.appendingPathComponent(name), options: .atomic) } catch { print("WRONG \(error)") }
    }

    private func isThere(_ name: String) -> Bool {
        FileManager.default.fileExists(atPath: folder.appendingPathComponent(name).path)
    }

    /// The script takes a picture of the screen; macOS would ask the user whether this program may.
    private func look(_ name: String) {
        say("look", "\(step)-\(name.filter(\.isLetter))")
        for _ in 0..<50 where isThere("look") { usleep(100_000) }
    }

    /// Does something on the main thread, also while a question holds everything else up there.
    private func start(_ what: @escaping () -> Void) {
        CFRunLoopPerformBlock(CFRunLoopGetMain(), CFRunLoopMode.commonModes.rawValue, what)
        CFRunLoopWakeUp(CFRunLoopGetMain())
    }

    /// The same with what may hold everything up. What the main thread is given together with it would have to
    /// wait until it is over.
    private func begin(_ what: @escaping () -> Void) {
        let begun = DispatchSemaphore(value: 0)
        start {
            begun.signal()
            what()
        }
        begun.wait()
    }

    /// Does something there, and waits for what comes of it.
    @discardableResult
    private func main<Value>(_ what: @escaping () -> Value) -> Value {
        let (answer, done) = (Answer<Value>(), DispatchSemaphore(value: 0))
        start {
            answer.value = what()
            done.signal()
        }
        if done.wait(timeout: .now() + 30) == .timedOut {
            print("WRONG \(step): the main thread does not answer")
            exit(1)
        }
        return answer.value!
    }

    /// Waits until something is so, twenty seconds at most.
    @discardableResult
    private func wait(_ seconds: Double = 20, until so: @escaping () -> Bool) -> Bool {
        let limit = Date(timeIntervalSinceNow: seconds)
        while !main(so) {
            if Date() > limit { return false }
            usleep(100_000)
        }
        return true
    }

    /// Waits until everything that comes back has done so, and a little longer.
    private func settle() {
        wait { Recovery.hasLooked }
        sleep(1)
    }
}

private final class Answer<Value> {
    var value: Value?
}
