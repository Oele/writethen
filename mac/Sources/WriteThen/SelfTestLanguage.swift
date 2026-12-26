import AppKit
import Core

/// WriteThen in Dutch: everything that has words is opened once in both looks, with a picture of it. A text that is
/// still English is wrong, and so is one that has too little room (core/tests/words.rs looks at the table itself).
extension SelfTest {
    func inDutch(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let titles = { MainMenu.shared.bar.items.map { $0.title } }
        let english = titles()
        // AppKit adds the windows to that menu itself.
        let listed = { NSApp.windowsMenu?.items.filter { $0.target === window }.count ?? 0 }
        let kept = Kept.language
        let before = listed()
        Kept.language = "nl"
        expect(Language.code == "nl" && Kept.language == "nl", "Dutch is chosen, and kept")
        defer {
            Look.isClassic = false
            Kept.language = kept
            Kept.speak("en")
            wait()
            expect(titles() == english && NSApp.mainMenu === MainMenu.shared.bar, "English again: \(titles())")
        }
        expect(
            titles() == [
                "WriteThen", "Archief", "Wijzig", "Opmaak", "Stijlen", "Lettertype", "Grootte", "Letterstijl", "Weergave", "Venster",
                "Help",
            ], "the menu bar: \(titles())")
        expect(listed() == before && NSApp.windowsMenu?.title == "Venster", "the Window menu lists the window as before: \(listed()), \(before)")
        menusSpeak()
        wordsInDutch()
        askingForPrinters()
        guideSpeaks()
        for look in ["modern", "classic"] {
            Look.isClassic = look == "classic"
            controller.choose(.percent(100))
            controller.act { $0.insertDate(time: false, updating: true) }
            wait()
            let edit = MainMenu.shared.bar.items[2].submenu
            let undone = { () -> [String] in
                let two = edit?.items.prefix(2).filter { !$0.isHidden && !$0.isSeparatorItem } ?? []
                return two.map { item in
                    _ = controller.page.validateMenuItem(item)
                    return item.title
                }
            }
            let modern = look == "modern"
            expect(undone() == ["Herstel invoegen"] + (modern ? ["Opnieuw"] : []), "\(look): Undo says what it undoes: \(undone())")
            if modern {
                controller.act { $0.undo() }
                expect(undone().last == "Opnieuw invoegen", "and Redo what it does again: \(undone())")
                controller.act { $0.redo() }
                pointerMenus(controller)
            }
            controller.act { $0.key("alt+shift+h") }
            picture(window.contentView?.superview, "\(look)-dutch-1-window")
            controller.act { $0.key("alt+z") }
            sheets(controller, look)
            sayingNewVersions("\(look)-dutch")
            ofWord(look)
            if modern { ofToday(controller) }
            panels(controller, look)
            controller.act { $0.key("BackSpace") }
        }
    }

    /// What macOS says below its question about the network, when somebody prints for the first time.
    private func askingForPrinters() {
        let key = "NSLocalNetworkUsageDescription"
        let english = Bundle.main.infoDictionary?[key] as? String ?? ""
        let file = Bundle.main.url(forResource: "InfoPlist", withExtension: "strings", subdirectory: nil, localization: "nl")
        let dutch = file.flatMap { NSDictionary(contentsOf: $0) }?[key] as? String ?? ""
        expect(english.contains("printers") && dutch.contains("printers") && dutch != english, "it is for printers: \(english) \(dutch)")
    }

    /// The language that spelling is checked in: WriteThen's own, until another is chosen in Check Spelling.
    private func wordsInDutch() {
        let kept = WordLists.chosen
        defer { WordLists.chosen = kept }
        WordLists.chosen = nil
        expect(WordLists.checked == ["nl", "en"], "the Dutch words go first: \(WordLists.checked)")
    }

    private func sheets(_ controller: DocumentWindowController, _ look: String) {
        let sheets = [
            ("File", "Page Setup…"), ("File", "WriteThen Preferences…"), ("File", "Merge…"), ("File", "Save As Default Document…"),
            ("Edit", "Count…"), ("Edit", "Change Case…"), ("Format", "Insert Table…"), ("Format", "Insert Date/Time…"),
            ("Format", "Insert Horizontal Line…"), ("Size", "Other…"), ("Style", "Color…"), ("View", "Go to Page…"),
            ("Window", "Clean Up Windows…"),
        ]
        for (n, (menu, name)) in sheets.enumerated() {
            choose(menu, name, in: controller)
            sheet(controller, "\(look)-dutch-2-sheet-\(n + 1)")
        }
        if !Look.isClassic {
            choose("Format", "Space Between Paragraphs…", in: controller)
            sheet(controller, "\(look)-dutch-2-sheet-space")
        }
        Dialogs.borders(controller)
        sheet(controller, "\(look)-dutch-2-sheet-borders")
        if let window = controller.window {
            LookChoice.ask(on: window)
            let cards = sheet(on: window)?.contentView.flatMap { find(LookCards.self, in: $0) }
            let sizes = cards?.pictures.map { $0.image?.representations.first.map { [$0.pixelsWide, $0.pixelsHigh] } ?? [] }
            expect(sizes == [[672, 504], [672, 504]], "\(look): the Dutch pictures of both looks: \(sizes ?? [])")
        }
        sheet(controller, "\(look)-dutch-2-sheet-look")
    }

    /// What only Modern has: the forms of a date, the question about a text file, and the kinds of file.
    private func ofToday(_ controller: DocumentWindowController) {
        let dates = DateChoice(controller.session)
        let forms = dates.arrangedSubviews.compactMap { ($0 as? NSButton)?.title }
        expect(forms.first?.range(of: #"^\d+ \p{Ll}+ \d{4}$"#, options: .regularExpression) != nil, "a date in Dutch: \(forms)")
        let types = Document.types(classic: false)
        expect(types.itemTitles.contains("Tekst met regeleinden"), "the kinds of file: \(types.itemTitles)")
        let note = "This is the first line of a note, which goes on in\nthe second."
        for view in [dates, types] + (Session.lineBreaks(in: note).map { [LineEnds($0)] } ?? []) as [NSView] {
            view.setFrameSize(view.fittingSize)
            view.layoutSubtreeIfNeeded()
            speaks(view, "modern-dutch: \(Swift.type(of: view))")
        }
        let told = OtherKind(told: Session.told(of: "a.pdf", Data("%PDF-1.4".utf8), for: .open) ?? [])
        expect(told.errorDescription?.contains("een pdf") == true, "a file it cannot open: \(told.errorDescription ?? "")")
    }

    /// The question before something is lost of a document of Word.
    private func ofWord(_ look: String) {
        Look.isClassic = false
        defer { Look.isClassic = look == "classic" }
        guard let (document, controller, _) = try? ofWord(commented("\(look) nl")) else { return expect(false, "a document of Word") }
        defer { document.close() }
        Look.isClassic = look == "classic"
        document.save(nil)
        sheet(controller, "\(look)-dutch-2-sheet-word-lost")
    }

    private func sheet(_ controller: DocumentWindowController, _ name: String) {
        guard let sheet = sheet(on: controller.window) else { return expect(false, "\(name) is a sheet") }
        picture(sheet.contentView, name)
        end(sheet, NSApplication.ModalResponse(-1))
    }

    private func panels(_ controller: DocumentWindowController, _ look: String) {
        for (panel, name) in [
            (Panels.find, "find"), (Panels.spelling, "spelling"), (Panels.merge, "merge"), (Panels.clipboard, "clipboard"),
        ] as [(ToolPanel, String)] {
            if panel === Panels.clipboard { choose("Edit", "Show Clipboard", in: controller) } else { panel.panel.orderFront(nil) }
            if panel === Panels.spelling { Panels.spelling.run(.check) }
            picture(panel.panel.contentView?.superview, "\(look)-dutch-3-\(name)")
            panel.panel.close()
        }
        // The panel of the styles is for the window in front, which a program from a command line may not have.
        controller.comeToFront()
        controller.act { $0.newParagraphStyle() }
        picture(Panels.style.panel.contentView?.superview, "\(look)-dutch-3-style")
        controller.act { $0.key("alt+period") }
        controller.act { $0.openStyleList() }
        picture(Panels.style.panel.contentView?.superview, "\(look)-dutch-3-styles")
        controller.act { $0.styleList(.cancel) }
        controller.act { $0.insertTable(format: 1, columns: 2, rows: 2) }
        picture(Panels.table.panel.contentView?.superview, "\(look)-dutch-3-table")
        controller.act { $0.key("alt+z") }
        Preview.show(controller)
        wait()
        picture(Preview.content, "\(look)-dutch-4-preview")
        Preview.end()
    }

    /// A new document has its name from macOS, in the language that WriteThen was started in.
    private func isEnglish(_ text: String) -> Bool { text != "Untitled" && Language.isEnglish(text) }

    /// The menu of the right mouse button, for a word in a table that is wrong in both languages.
    private func pointerMenus(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        controller.act {
            $0.insertTable(format: 1, columns: 2, rows: 1)
            $0.type("treinn")
        }
        defer { (0..<2).forEach { _ in controller.act { $0.undo() } } }
        guard let caret = controller.shown.caret else { return expect(false, "the insertion point is in the table") }
        let place = controller.page.inView(NSPoint(x: caret.x + 2, y: caret.y + 4))
        let click = NSEvent.mouseEvent(
            with: .rightMouseDown, location: controller.page.convert(place, to: nil), modifierFlags: [], timestamp: 0,
            windowNumber: window.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)
        let titles = click.flatMap { controller.page.menu(for: $0) }?.items.filter { !$0.isSeparatorItem }.map(\.title) ?? []
        let known = ["Spelling", "Knip", "Selecteer alles", "Splits cellen in rijen", "Randen…"]
        expect(titles.filter(known.contains) == known, "the menu for a word in a table, with guesses: \(titles)")
        expect(!titles.contains(where: isEnglish), "and all of it is Dutch: \(titles.filter(isEnglish))")
    }

    /// Every item that WriteThen has made itself; macOS adds some in its own language.
    private func menusSpeak() {
        var english: [String] = []
        func look(_ menu: NSMenu) {
            for item in menu.items {
                if item is KeyedItem, isEnglish(item.title) { english.append(item.title) }
                if let sub = item.submenu, sub.name != "Services" { look(sub) }
            }
        }
        look(MainMenu.shared.bar)
        expect(english.isEmpty, "the menus are Dutch: \(english)")
    }

    /// The guide opens in the language that is spoken by then, whatever it was left at, and has the Mac's own words.
    private func guideSpeaks() {
        let guide = Guide.shared
        guide.open(nil)
        wait { guide.window.title == "Handleiding bij WriteThen" && !guide.page.isLoading }
        expect(guide.window.title == "Handleiding bij WriteThen", "the guide in Dutch: \(guide.window.title)")
        let commands = askGuide("[...document.querySelectorAll('main td b')].slice(0, 2).map((b) => b.textContent).join()") as? String
        expect(commands == "Wijzig ▸ Herstel,Weergave ▸ Zoom in", "its commands: \(commands ?? "")")
        expect(askGuide("document.images[0].naturalWidth > 0") as? Bool == true, "its pictures")
        pictureOfGuide("guide-dutch")
        _ = askGuide("document.querySelector('.languages a').click()")
        wait { guide.window.title == "WriteThen Guide" }
        expect(guide.window.title == "WriteThen Guide", "and from there in English: \(guide.window.title)")
        guide.window.close()
    }

    /// Of every picture that is taken while WriteThen speaks another language.
    func speaks(_ content: NSView?, _ name: String) {
        guard Language.code != "en", let content else { return }
        var english: Set<String> = []
        var narrow: [String] = []
        let see = { (text: String?) in if let text, self.isEnglish(text) { english.insert(text) } }
        func look(_ view: NSView) {
            // The buttons in a title bar are macOS's.
            guard !view.isHidden, !"\(Swift.type(of: view))".hasPrefix("_NS") else { return }
            see(view.toolTip)
            see(view.accessibilityLabel())
            see(view.accessibilityHelp())
            var text: String?
            switch view {
            case let popup as NSPopUpButton:
                popup.itemTitles.forEach(see)
                text = popup.title
            case let button as NSButton where button.imagePosition != .imageOnly: text = button.title
            case let label as NSTextField where !label.isEditable && label.maximumNumberOfLines == 1: text = label.stringValue
            case let label as NSTextField where !label.isEditable: see(label.stringValue)
            default: break
            }
            if let text, !text.isEmpty {
                see(text)
                let room = view.frame.width
                var needed = view.intrinsicContentSize.width
                // A pop-up would have room for the longest of its items: its menu does, and it shows the chosen one.
                if let popup = view as? NSPopUpButton, let font = popup.font {
                    needed = min(needed, text.size(withAttributes: [.font: font]).width + 40)
                }
                if needed > room + 1 { narrow.append("\(text): \(needed) in \(room)") }
            }
            view.subviews.forEach(look)
        }
        look(content)
        if let title = content.window?.title { see(title) }
        expect(english.isEmpty && narrow.isEmpty, "\(name): still English: \(english.sorted()), too narrow: \(narrow)")
    }
}
