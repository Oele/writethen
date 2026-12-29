import AppKit
import Core

/// WriteThen without a mouse, what a screen reader finds in its windows, and how much what they show stands out.
extension SelfTest {
    // MARK: Without a mouse

    /// The ruler, the table's tools and the styles by the keys, in the look there is, and what is said meanwhile.
    func withoutMouse() throws {
        let look = Look.isClassic ? "Classic" : "Modern"
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        guard let controller = document.windowControllers.first as? DocumentWindowController, let window = controller.window
        else { return expect(false, "a document has a window") }
        let (listens, isKey, inFront) = (Voice.isOn, Look.isKey, Look.isInFront)
        (Voice.isOn, Look.isKey, Look.isInFront) = ({ true }, { _ in true }, { _ in true })
        defer { (Voice.isOn, Look.isKey, Look.isInFront) = (listens, isKey, inFront) }
        controller.comeToFront()
        wait()
        let page = controller.page
        let ruler = { controller.format.ruler }
        let at = { self.name(of: Ways.focused(in: window)) }
        let handle = { Ways.focused(in: window) as? RulerHandle }

        // What is said.
        type("Alpha", in: controller)
        choose("Style", "Bold", in: controller)
        expect(Voice.said == "Bold on", "\(look): a command says how letters look: \(Voice.said)")
        choose("Style", "Plain Text", in: controller)
        expect(Voice.said == "Bold off", "\(look): Plain Text too: \(Voice.said)")
        choose("Size", "14 Point", in: controller)
        expect(Voice.said == "14 point", "\(look): a size: \(Voice.said)")
        key("i", nil, .command, in: window)
        expect(Voice.said == "Italic on", "\(look): a key: \(Voice.said)")
        key("Left", .leftArrow, in: window)
        expect(Voice.said == "Italic on", "\(look): the arrows say nothing of it: \(Voice.said)")
        key("c", nil, [.command, .shift], in: window)
        expect(Voice.said == "Centre", "\(look): where the lines stand: \(Voice.said)")
        key("l", nil, [.command, .shift], in: window)
        // VoiceOver gives the keyboard to each window that comes: the panels that leave it to the text do not take it.
        expect(!Panels.table.panel.canBecomeKey && !Panels.spelling.panel.canBecomeKey, "\(look): the text keeps the keyboard")
        choose("Format", "Insert New Header", in: controller)
        expect(Voice.said.contains("Header"), "\(look): a new place is said: \(Voice.said)")
        backToTheText(in: controller)

        // Through the window.
        key("F6", .f6, in: window)
        var seen = [at()]
        while seen.count < 40, Ways.focused(in: window) !== page {
            key("Tab", .tab, in: window)
            seen.append(at())
        }
        let buttons = [
            "Alignment", "Left tab", "Centre tab", "Right tab", "Decimal tab", "Less line spacing", "More line spacing",
            "Line spacing in points", "Kind of line spacing",
        ]
        let kinds = ["Left tab", "Centre tab", "Right tab", "Decimal tab"]
        let tabs = ruler().tabs.map { kinds[$0.kind] }
        let row = buttons + tabs + ["Right margin", "Left margin", "First line"]
        expect(Array(seen.prefix(row.count)) == row, "\(look): F6 and Tab go through the ruler: \(seen)")
        expect(Ways.focused(in: window) === page, "\(look): and Tab goes back to the text at its end: \(at())")
        page.keyDown(with: event("Tab", .tab, .control, in: window))
        expect(at() == "Alignment", "\(look): ⌃Tab goes to the ruler: \(at())")
        key("Tab", .backTab, .shift, in: window)
        expect(Ways.focused(in: window) === page, "\(look): ⇧Tab back to the text: \(at())")
        key("F6", .f6, .shift, in: window)
        key("F6", .f6, in: window)
        expect(Ways.focused(in: window) === page, "\(look): ⇧F6 the other way round: \(at())")

        // The alignment.
        key("F6", .f6, in: window)
        picture(window.contentView, "\(look.lowercased())-keys-1-alignment")
        key("Right", .rightArrow, in: window)
        expect(ruler().alignment == 1 && at() == "Alignment", "\(look): an arrow justifies: \(ruler().alignment)")
        key("Left", .leftArrow, in: window)
        expect(ruler().alignment == 0, "\(look): and back: \(ruler().alignment)")

        if Look.isClassic { placesOfButtons(controller) }

        // The spacing.
        tab(to: "More line spacing", in: window)
        let spacing = ruler().spacing
        for _ in 1...2 { key(" ", in: window) }
        expect(ruler().spacing == spacing + 2, "\(look): the space bar presses: \(spacing) to \(ruler().spacing)")
        controller.undo()
        expect(ruler().spacing == spacing + 1, "\(look): each time a step of its own: \(ruler().spacing)")
        tab(to: "Line spacing in points", in: window)
        (window.firstResponder as? NSTextView)?.selectAll(nil)
        (window.firstResponder as? NSTextView)?.insertText("20", replacementRange: NSRange(location: NSNotFound, length: 0))
        key("Tab", .tab, in: window)
        expect(ruler().spacing == 20 && at() == "Kind of line spacing", "\(look): typed, and Tab: \(ruler().spacing), \(at())")

        key("Tab", .backTab, .shift, in: window)
        (window.firstResponder as? NSTextView)?.insertText("30", replacementRange: NSRange(location: NSNotFound, length: 0))
        key("Escape", in: window)
        expect(
            Ways.focused(in: window) === page && ruler().spacing == 20,
            "\(look): Escape goes back to the text, without what was typed: \(at()), \(ruler().spacing)")
        spacingByMouse(controller, window, look)

        // A tab: from its well, moved, and taken away.
        key("F6", .f6, in: window)
        tab(to: "Centre tab", in: window)
        let (before, next) = (ruler().tabs.count, ruler().nextTab)
        picture(window.contentView, "\(look.lowercased())-keys-2-well")
        key("Return", .carriageReturn, in: window)
        let made = { ruler().tabs.first { $0.at == handle()?.place } }
        expect(
            ruler().tabs.count == before + 1 && made()?.at == next && made()?.kind == 1 && at() == "Centre tab",
            "\(look): Return on a well adds a tab at \(next): \(ruler().tabs.map(\.at)), \(at())")
        picture(window.contentView, "\(look.lowercased())-keys-3-tab")
        key("Right", .rightArrow, in: window)
        let step = ruler().moved(next, by: 1, freely: false)
        expect(made()?.at == step && step > next + 1, "\(look): an arrow moves it by a step: \(ruler().tabs.map(\.at))")
        key("Right", .rightArrow, .option, in: window)
        expect(made()?.at == step + 1, "\(look): with Option by a point: \(ruler().tabs.map(\.at))")
        if let handle = handle() {
            let value = (handle.accessibilityValue() as? NSNumber)?.doubleValue
            expect(value == ruler().inNumbers(step + 1), "\(look): its value: \(handle.accessibilityValueDescription() ?? "")")
            expect(handle.accessibilityPerformIncrement() && made()?.at ?? 0 > step + 1, "\(look): moved by a screen reader")
            expect(handle.accessibilityFrame().width > 0, "\(look): it has a place: \(handle.accessibilityFrame())")
        }
        let gone: Double = handle()?.place ?? 0
        key("Delete", .delete, in: window)
        expect(ruler().tabs.count == before && handle() != nil, "\(look): Delete takes it away: \(ruler().tabs.count), \(at())")
        let handles = (handle()?.superview?.subviews ?? []).compactMap { $0 as? RulerHandle }
        let nearest = handles.map { abs($0.place - gone) }.min()
        let away = handle().map { abs($0.place - gone) }
        expect(away == nearest, "\(look): the nearest one has the keyboard: \(at()), of \(handles.map(\.place)) from \(gone)")

        // The margins.
        tab(to: "Left margin", in: window)
        let left = ruler().left
        let right = ruler().moved(left, by: 1, freely: false)
        key("Right", .rightArrow, in: window)
        expect(ruler().left == right && right > left, "\(look): the left margin: \(left) to \(ruler().left)")
        expect(at() == "Left margin" && handle()?.place == ruler().left, "\(look): keeps the keyboard: \(at())")
        key("Left", .leftArrow, in: window)
        expect(ruler().left == left, "\(look): and back: \(ruler().left)")
        key("Delete", .delete, in: window)
        expect(at() == "Left margin", "\(look): a margin stays")

        // The parts beside the ruler.
        key("Escape", in: window)
        controller.act { $0.insertTable(format: 1, columns: 2, rows: 2) }
        wait()
        key("F6", .f6, in: window)
        key("F6", .f6, in: window)
        let palette = Panels.table.panel
        expect(Ways.focused(in: palette) is NSControl, "\(look): the table's tools: \(name(of: Ways.focused(in: palette)))")
        var tools = [name(of: Ways.focused(in: palette))]
        while tools.count < 30, tools.count == 1 || tools.last != tools.first {
            key("Tab", .tab, in: palette)
            tools.append(name(of: Ways.focused(in: palette)))
        }
        expect(tools.count > 5 && tools.last == tools.first && !tools.contains(""), "\(look): Tab goes round them: \(tools)")
        // The table is as wide as the page: another column would bring an alert.
        tab(to: "Add Rows", in: palette)
        key(" ", in: palette)
        let undo = controller.session.undoItem
        expect(undo == "Undo Duplicate Row", "\(look): the space bar uses one: \(undo)")
        key("Escape", in: palette)
        expect(window.firstResponder === page && Panels.table.isOpen, "\(look): Escape goes to the text again")
        for _ in 1...2 { controller.undo() }

        // With the keyboard nowhere but in the text a Tab is typed.
        key("Tab", .tab, in: window)
        expect(controller.session.text(lineBreaks: false).contains("\t"), "\(look): in the text the Tab key types a tab")
        palettes(controller, look)
        document.close()
    }

    /// Classic's buttons for the alignment are for other programs where they are drawn, and can be pressed there.
    private func placesOfButtons(_ controller: DocumentWindowController) {
        guard let control = find(ClassicSegments.self, in: controller.ruler), let window = control.window,
            let parts = control.cell?.accessibilityChildren()?.compactMap({ $0 as? NSAccessibilityElement })
        else { return expect(false, "the buttons for the alignment") }
        let all = window.convertToScreen(control.convert(control.bounds, to: nil))
        let names = parts.map { $0.accessibilityLabel() ?? "" }
        expect(names == ["Align left", "Justify", "Centre", "Align right"], "the buttons for the alignment: \(names)")
        for (n, part) in parts.enumerated() {
            let wanted = all.minX + Double(n) * Classic.cell
            let place = part.accessibilityFrame()
            expect(place.minX == wanted && place.width == Classic.cell + 1, "\(names[n]) is at \(place), for \(wanted)")
            expect(part.accessibilityPerformPress() && controller.format.ruler.alignment == n, "and it can be pressed")
        }
        _ = parts.first?.accessibilityPerformPress()
    }

    /// Whoever clicks in the field of the line spacing goes on writing after Return or Tab, and after Escape.
    private func spacingByMouse(_ controller: DocumentWindowController, _ window: NSWindow, _ look: String) {
        guard let field = find(NSTextField.self, in: controller.ruler) else { return expect(false, "\(look): a field") }
        let (before, lines) = (controller.format.ruler.spacing, controller.shown.lines.count)
        let commands = [("Return", #selector(NSResponder.insertNewline)), ("Tab", #selector(NSResponder.insertTab))]
        let type = { (text: String) in
            guard let editor = field.currentEditor() as? NSTextView else { return }
            editor.selectAll(nil)
            editor.insertText(text, replacementRange: NSRange(location: NSNotFound, length: 0))
        }
        for (typed, (name, command)) in zip(["24", "26"], commands) {
            window.makeFirstResponder(field)
            guard let editor = field.currentEditor() as? NSTextView else { return expect(false, "\(look): its editor") }
            type("no number")
            editor.doCommand(by: command)
            expect(field.currentEditor() != nil, "\(look): \(name): what is no number stays in the field")
            type(typed)
            editor.doCommand(by: command)
            expect(
                controller.format.ruler.spacing == Double(typed) && Ways.focused(in: window) === controller.page,
                "\(look): \(name) sets the line spacing and goes back to the text: \(controller.format.ruler.spacing)")
            controller.undo()
            expect(controller.format.ruler.spacing == before, "\(look): in one step: \(controller.format.ruler.spacing)")
        }
        window.makeFirstResponder(field)
        type("no number")
        (field.currentEditor() as? NSTextView)?.doCommand(by: commands[0].1)
        key("Escape", in: window)
        expect(
            Ways.focused(in: window) === controller.page && field.stringValue == before.said,
            "\(look): Escape has the old number: \(field.stringValue) for \(before.said)")
        expect(controller.shown.lines.count == lines, "\(look): nothing of it is in the text")
    }

    /// The dialogs with drawings to choose from.
    private func palettes(_ controller: DocumentWindowController, _ look: String) {
        guard let window = controller.window else { return }
        choose("Style", "Color…", in: controller)
        if let sheet = sheet(on: window), let swatches = sheet.firstResponder as? Swatches {
            let first = swatches.told.name
            key("Right", .rightArrow, in: sheet)
            key("Down", .downArrow, in: sheet)
            expect(swatches.told.name != first, "\(look): the arrows go through the colours: \(first), \(swatches.told.name)")
            picture(sheet.contentView, "\(look.lowercased())-keys-4-colours")
            let chosen = swatches.told.color
            key("Return", .carriageReturn, in: sheet)
            wait { window.attachedSheet == nil }
            let now = controller.session.palette().now.color
            expect(window.attachedSheet == nil && now == chosen, "\(look): Return takes it: \(now)")
        } else {
            expect(false, "\(look): the colours have the keyboard: \(String(describing: window.attachedSheet?.firstResponder))")
        }
        insertTable(controller)
        if let sheet = sheet(on: window), let formats = sheet.contentView.flatMap({ find(TableFormats.self, in: $0) }) {
            expect(formats.canBecomeKeyView && sheet.makeFirstResponder(formats), "\(look): the formats take the keyboard")
            key("Right", .rightArrow, in: sheet)
            key("Down", .downArrow, in: sheet)
            expect(formats.chosen == 6, "\(look): the arrows choose a format: \(formats.chosen)")
            let marks = (formats.accessibilityChildren() ?? []).map { ($0 as? Spot)?.accessibilityValue() as? Int ?? -1 }
            expect(marks == [0, 0, 0, 0, 0, 1, 0, 0], "\(look): which is marked for a screen reader: \(marks)")
            picture(sheet.contentView, "\(look.lowercased())-keys-5-formats")
            window.endSheet(sheet, returnCode: NSApplication.ModalResponse(0))
            wait { window.attachedSheet == nil }
        } else {
            expect(false, "\(look): the table formats")
        }
    }

    /// Format ▸ Insert Table…, which has another name while text is selected.
    private func insertTable(_ controller: DocumentWindowController) {
        choose("Format", controller.session.tableItem == .textToTable ? "Text to Table…" : "Insert Table…", in: controller)
    }

    func find<Kind: NSView>(_ kind: Kind.Type, in view: NSView) -> Kind? {
        view as? Kind ?? view.subviews.lazy.compactMap { self.find(kind, in: $0) }.first
    }

    /// Tab until something of that name has the keyboard.
    private func tab(to name: String, in window: NSWindow) {
        for _ in 0..<40 where self.name(of: Ways.focused(in: window)) != name { key("Tab", .tab, in: window) }
        expect(self.name(of: Ways.focused(in: window)) == name, "Tab comes to \(name)")
    }

    func event(
        _ name: String, _ key: NSEvent.SpecialKey? = nil, _ held: NSEvent.ModifierFlags = [], in window: NSWindow
    ) -> NSEvent {
        let typed = key.map { String($0.unicodeScalar) } ?? (name == "Escape" ? "\u{1b}" : name)
        return NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: held, timestamp: ProcessInfo.processInfo.systemUptime,
            windowNumber: window.windowNumber, context: nil, characters: typed, charactersIgnoringModifiers: typed,
            isARepeat: false, keyCode: 0)!
    }

    /// A key pressed in a window, for whatever has the keyboard there. The window itself need not have it: none
    /// comes to the front where nobody sits.
    func key(
        _ name: String, _ key: NSEvent.SpecialKey? = nil, _ held: NSEvent.ModifierFlags = [], in window: NSWindow
    ) {
        let event = event(name, key, held, in: window)
        if !Ways.take(event, in: window) { window.firstResponder?.keyDown(with: event) }
    }

    // MARK: Names

    private func name(of view: NSView?) -> String {
        guard let view else { return "nothing" }
        return view is PageView ? "the text" : named((view as? NSControl)?.cell ?? view)
    }

    /// The name that a screen reader says of something. What it finds of a control is the cell, which gives other
    /// programs the name of its view but does not know that when it is asked here: see `fromOutside`.
    private func named(_ item: NSAccessibilityProtocol) -> String {
        let view = (item as? NSCell)?.controlView
        let names = [view?.accessibilityLabel(), item.accessibilityLabel(), item.accessibilityTitle()]
        return names.compactMap { $0 }.first { !$0.isEmpty } ?? ""
    }

    /// The names in the open windows as another program is told them, by macOS's own way to ask.
    func fromOutside() {
        guard AXIsProcessTrusted() else { return print("      the names were not asked for from outside: macOS does not let this program") }
        let roles = [
            kAXTextFieldRole, kAXPopUpButtonRole, kAXRadioGroupRole, kAXRadioButtonRole, kAXSliderRole, kAXTextAreaRole,
            kAXMenuButtonRole,
        ]
        var (names, nameless, isDone) = ([String](), [String](), false)
        // Not on the main thread, which answers.
        DispatchQueue.global().async {
            func get(_ item: AXUIElement, _ what: String) -> CFTypeRef? {
                var value: CFTypeRef?
                return AXUIElementCopyAttributeValue(item, what as CFString, &value) == .success ? value : nil
            }
            var (found, without) = ([String](), [String]())
            func walk(_ item: AXUIElement, _ depth: Int) {
                let role = get(item, kAXRoleAttribute) as? String ?? ""
                let said = [kAXDescriptionAttribute, kAXTitleAttribute].compactMap { get(item, $0) as? String }
                let name = said.first { !$0.isEmpty } ?? ""
                found.append(name)
                if name.isEmpty, roles.contains(role) { without.append(role) }
                guard depth < 12 else { return }
                for part in get(item, kAXChildrenAttribute) as? [AXUIElement] ?? [] { walk(part, depth + 1) }
            }
            let program = AXUIElementCreateApplication(getpid())
            AXUIElementSetMessagingTimeout(program, 5)
            for window in get(program, kAXWindowsAttribute) as? [AXUIElement] ?? [] { walk(window, 0) }
            DispatchQueue.main.async { (names, nameless, isDone) = (found, without, true) }
        }
        wait { isDone }
        let wanted = ["Alignment", "Line spacing in points", "Kind of line spacing", "Left margin", "Document"]
        expect(
            isDone && nameless.isEmpty && wanted.allSatisfy(names.contains),
            "from outside: \(names.count) things, nameless: \(nameless), not there: \(wanted.filter { !names.contains($0) })")
    }

    /// Looks at all that a screen reader finds in a window: whatever can be used has a name, and whatever can be
    /// clicked is found.
    func namesAll(in window: NSWindow?, _ title: String) {
        // An alert is macOS's own.
        guard let window, let content = window.contentView, !"\(Swift.type(of: window))".contains("Alert") else { return }
        let roles: Set<NSAccessibility.Role> = [
            .button, .checkBox, .comboBox, .group, .image, .incrementor, .list, .menuButton, .outline, .popUpButton,
            .radioButton, .radioGroup, .slider, .table, .textArea, .textField,
        ]
        var (lines, nameless) = ([String](), [String]())
        var found = Set<ObjectIdentifier>()
        func look(_ items: [Any], _ depth: Int) {
            for case let item as NSAccessibilityProtocol in items {
                guard depth < 20, found.insert(ObjectIdentifier(item as AnyObject)).inserted else { continue }
                let (role, name) = (item.accessibilityRole(), named(item))
                let value = item.accessibilityValue().map { " = \(String(describing: $0).prefix(60).debugDescription)" } ?? ""
                let line = "\(role?.rawValue ?? "no role") \"\(name)\"\(value)"
                lines.append(String(repeating: "  ", count: depth) + line)
                // What only holds others together needs none.
                if let role, roles.contains(role), name.isEmpty, role != .group { nameless.append(line) }
                // A list's rows and a scroll bar's parts are macOS's own.
                if role == .table || role == .outline || role == .scrollBar { continue }
                look(item.accessibilityChildren() ?? [], depth + 1)
            }
        }
        look(NSAccessibility.unignoredChildren(from: [content]), 0)
        var missed: [String] = []
        func clickable(_ view: NSView) {
            guard !view.isHidden, !(view is NSScroller) else { return }
            let isLabel = (view as? NSTextField).map { !$0.isEditable } ?? false
            // What is typed in a field goes to an editor over it: for a screen reader that is the field.
            let editor = (view as? NSText).flatMap { $0.isFieldEditor ? $0.delegate as? NSView : nil }
            let parts: [AnyObject?] = [editor ?? view, ((editor ?? view) as? NSControl)?.cell]
            if (view is NSControl && !isLabel) || takesClicks(view),
                !parts.contains(where: { $0.map { found.contains(ObjectIdentifier($0)) } ?? false })
            {
                missed.append("\(Swift.type(of: view))")
            }
            view.subviews.forEach(clickable)
        }
        clickable(content)
        expect(nameless.isEmpty && missed.isEmpty && !lines.isEmpty, "\(title): \(lines.count) things, nameless: \(nameless), missed: \(missed)")
        names += "\(title)\n\(lines.joined(separator: "\n"))\n\n"
        try? names.write(to: folder.appendingPathComponent("names.txt"), atomically: true, encoding: .utf8)
    }

    /// Whether a view is of a kind of WriteThen's own that does something with a click, which AppKit's does not.
    private func takesClicks(_ view: NSView) -> Bool {
        let own: AnyClass = Swift.type(of: view)
        var theirs: AnyClass = own
        while Bundle(for: theirs) == Bundle.main, let above = class_getSuperclass(theirs) { theirs = above }
        let press = #selector(NSResponder.mouseDown(with:))
        return class_getMethodImplementation(own, press) != class_getMethodImplementation(theirs, press)
    }

    // MARK: How much it stands out

    /// The contrast of WCAG 2: from 1 to 21.
    private func contrast(_ one: NSColor, _ other: NSColor) -> Double {
        func linear(_ part: CGFloat) -> Double {
            let part = Double(part)
            return part <= 0.04045 ? part / 12.92 : pow((part + 0.055) / 1.055, 2.4)
        }
        func light(_ colour: NSColor) -> Double {
            guard let c = colour.usingColorSpace(.sRGB) else { return 0 }
            let red = 0.2126 * linear(c.redComponent)
            let green = 0.7152 * linear(c.greenComponent)
            let blue = 0.0722 * linear(c.blueComponent)
            return red + green + blue
        }
        let (a, b) = (light(one), light(other))
        return (max(a, b) + 0.05) / (min(a, b) + 0.05)
    }

    /// `colour` as it comes out over another.
    private func over(_ ground: NSColor, _ colour: NSColor) -> NSColor {
        guard let c = colour.usingColorSpace(.sRGB), let g = ground.usingColorSpace(.sRGB) else { return colour }
        let alpha = c.alphaComponent
        func mixed(_ a: CGFloat, _ b: CGFloat) -> CGFloat { a * alpha + b * (1 - alpha) }
        return NSColor(
            srgbRed: mixed(c.redComponent, g.redComponent), green: mixed(c.greenComponent, g.greenComponent),
            blue: mixed(c.blueComponent, g.blueComponent), alpha: 1)
    }

    /// The colours that WriteThen draws its windows with, one over the other.
    func colours() {
        for (classic, name) in [(false, NSAppearance.Name.aqua), (false, .darkAqua), (true, .aqua)] {
            Look.isClassic = classic
            let title = classic ? "Classic" : name == .aqua ? "Modern" : "Modern, dark"
            NSAppearance(named: name)?.performAsCurrentDrawingAppearance {
                let look = Look.now
                let (window, white, black) = (classic ? NSColor.white : .windowBackgroundColor, NSColor.white, NSColor.black)
                let own = { NSColor(cgColor: $0) ?? .clear }
                var desk = own(Classic.white)
                if case .plain(let colour) = look.desk { desk = own(colour) }
                let pairs: [(String, NSColor, NSColor, Double)] = [
                    ("the ruler's numbers", look.numbers, look.paper, 4.5), ("the ruler's lines", look.ink, look.paper, 3),
                    ("tabs and margins", look.ink, window, 3), ("a colour's name", look.ink, window, 4.5),
                    ("the line round a colour", own(look.swatch), window, 3), ("a marker", own(look.marker), white, 3),
                    ("a marker's letter", white, own(look.marker), 4.5), ("a header's bar", black, own(look.bar), 4.5),
                    ("the paper", white, classic ? own(look.edge ?? Classic.white) : desk, 3),
                    ("the signs", own(Drawing.signs), white, 3), ("a page's edge", own(look.sheet), white, 3),
                    ("a table format's lines", .gray, white, 3),
                ]
                let measured = pairs.map { ($0.0, contrast(over($0.2, $0.1), $0.2), $0.3) }
                let list = measured.map { "\($0.0) \(($0.1 * 10).rounded(.down) / 10)" }.joined(separator: ", ")
                expect(measured.allSatisfy { $0.1 >= $0.2 }, "\(title) stands out: \(list)")
            }
        }
        Look.isClassic = false
    }

    /// Every word and drawing on the controls of a window, as it is there, against what is behind it: 4.5 to 1 for
    /// a word, 3 to 1 for a drawing.
    func standsOut(_ window: NSWindow?, _ title: String) {
        guard let window, let content = window.contentView else { return }
        content.layoutSubtreeIfNeeded()
        var worst: [(what: String, seen: Double, wanted: Double)] = []
        func look(_ view: NSView) {
            if view.isHidden { return }
            let words: String?
            var wanted = 4.5
            switch view {
            case let button as NSButton where button.imagePosition == .imageOnly:
                (words, wanted) = (button.isEnabled ? button.toolTip ?? "a drawing" : nil, 3)
            case let button as NSPopUpButton: words = button.isEnabled ? button.titleOfSelectedItem : nil
            // The one that Return presses is white on the colour that the user has chosen for macOS.
            case let button as NSButton: words = button.isEnabled && button.keyEquivalent != "\r" ? button.title : nil
            case let field as NSTextField: words = field.isEnabled ? field.stringValue : nil
            default: words = nil
            }
            if let words, !words.isEmpty, let seen = drawn(view, in: window) { worst.append((words, seen, wanted)) }
            view.subviews.forEach(look)
        }
        look(content)
        worst.sort { $0.seen / $0.wanted < $1.seen / $1.wanted }
        let least = worst.prefix(3).map { "\($0.what.prefix(20).debugDescription) \(($0.seen * 10).rounded(.down) / 10)" }
        let isRight = worst.first.map { $0.seen >= $0.wanted } ?? false
        expect(isRight, "\(title): \(worst.count) things stand out, the least: \(least)")
    }

    /// The most contrast there is in what a view draws with what is most of it, without its edge: a field has a
    /// frame there.
    private func drawn(_ view: NSView, in window: NSWindow) -> Double? {
        let (wide, high, edge) = (Int(view.bounds.width * 2), Int(view.bounds.height * 2), 6)
        guard wide > 2 * edge, high > 2 * edge,
            let image = NSBitmapImageRep(
                bitmapDataPlanes: nil, pixelsWide: wide, pixelsHigh: high, bitsPerSample: 8, samplesPerPixel: 4,
                hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 4 * wide, bitsPerPixel: 32)
        else { return nil }
        image.size = view.bounds.size
        view.cacheDisplay(in: view.bounds, to: image)
        guard let bytes = image.bitmapData else { return nil }
        var ground = NSColor.white
        view.effectiveAppearance.performAsCurrentDrawingAppearance {
            ground = window.backgroundColor.usingColorSpace(.sRGB) ?? .white
        }
        // What a dot holds is multiplied by its opacity already.
        var dots: [[UInt8]: Int] = [:]
        for y in edge..<high - edge {
            for x in edge..<wide - edge {
                let at = bytes + 4 * (y * wide + x)
                dots[[at[0], at[1], at[2], at[3]], default: 0] += 1
            }
        }
        let colour = { (dot: [UInt8]) in
            let part = { (n: Int, behind: CGFloat) in CGFloat(dot[n]) / 255 + behind * (1 - CGFloat(dot[3]) / 255) }
            return NSColor(
                srgbRed: part(0, ground.redComponent), green: part(1, ground.greenComponent),
                blue: part(2, ground.blueComponent), alpha: 1)
        }
        guard let most = dots.max(by: { $0.value < $1.value }).map({ colour($0.key) }) else { return nil }
        return dots.keys.map { contrast(colour($0), most) }.max()
    }

    /// The controls of all windows in dark mode, which macOS turns: only Classic is always light.
    func inTheDark(_ controller: DocumentWindowController) {
        let before = NSApp.appearance
        defer { NSApp.appearance = before }
        for (name, title) in [(NSAppearance.Name.aqua, "light"), (.darkAqua, "dark")] {
            NSApp.appearance = NSAppearance(named: name)
            Panels.find.open()
            Panels.spelling.open()
            Panels.merge.open()
            wait()
            standsOut(controller.window, "the window, \(title)")
            standsOut(Panels.find.panel, "Find/Replace, \(title)")
            standsOut(Panels.spelling.panel, "Check Spelling, \(title)")
            standsOut(Panels.merge.panel, "Merge Helper, \(title)")
            for (menu, item) in [
                ("Style", "Color…"), ("Format", "Insert Table…"), ("Format", "Insert Date/Time…"), ("File", "Page Setup…"),
            ] {
                if item == "Insert Table…" { insertTable(controller) } else { choose(menu, item, in: controller) }
                guard let window = controller.window, let sheet = sheet(on: window) else {
                    expect(false, "\(item) opens a sheet, \(title)")
                    continue
                }
                standsOut(sheet, "\(item) \(title)")
                picture(sheet.contentView, "\(title)-\(item.filter(\.isLetter))")
                window.endSheet(sheet, returnCode: NSApplication.ModalResponse(0))
                wait { window.attachedSheet == nil }
            }
            picture(controller.ruler, "\(title)-ruler")
            for panel in [Panels.find, Panels.spelling, Panels.merge] as [ToolPanel] { panel.panel.close() }
        }
    }
}
