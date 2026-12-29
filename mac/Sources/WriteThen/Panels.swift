import AppKit
import Core

/// A small window that stays over the documents and works on the one in front.
class ToolPanel: NSObject, NSWindowDelegate {
    private final class Window: NSPanel {
        private var owner: ToolPanel? { delegate as? ToolPanel }

        /// VoiceOver gives the keyboard to each window that comes. Of the tools that leave it to the document it goes
        /// to those that somebody goes to.
        override var canBecomeKey: Bool {
            guard Voice.isOn(), owner?.leavesKeyboard == true, !isKeyWindow else { return super.canBecomeKey }
            return Ways.isGoing || NSApp.currentEvent?.type == .leftMouseDown
        }

        override func cancelOperation(_ sender: Any?) {
            if owner?.cancel() != true { performClose(sender) }
        }

        override func sendEvent(_ event: NSEvent) {
            if event.type == .keyDown, Ways.take(event, in: self) { return }
            super.sendEvent(event)
        }

        override func performKeyEquivalent(with event: NSEvent) -> Bool {
            // In Modern ⌘. is Superscript's, but not while there is something to cancel. A panel without a box to close
            // it leaves ⌘W without an answer, and what is typed next would land in its field.
            let held = event.modifierFlags.intersection([.command, .shift, .option, .control])
            let cancels = held == .command && [".", "w"].contains(event.charactersIgnoringModifiers)
            if cancels, owner?.cancel() == true { return true }
            return super.performKeyEquivalent(with: event) || DocumentWindowController.front?.page.takes(event) == true
        }
    }

    let panel: NSPanel
    /// In English: by this macOS keeps where it was.
    var name: String { didSet { panel.title = name.said } }

    /// The front document's window; AppKit's main window is never one of the panels.
    var front: DocumentWindowController? { DocumentWindowController.front }

    /// With a `size` it can be made larger and smaller; otherwise it is as large as its content.
    init(_ name: String, _ content: NSView, closable: Bool = true, size: NSSize? = nil) {
        self.name = name
        var style: NSWindow.StyleMask = closable ? [.titled, .closable, .utilityWindow] : [.titled, .utilityWindow]
        if size != nil { style.insert(.resizable) }
        panel = Window(contentRect: .zero, styleMask: style, backing: .buffered, defer: true)
        super.init()
        panel.title = name.said
        panel.isFloatingPanel = true
        panel.becomesKeyOnlyIfNeeded = true
        panel.isReleasedWhenClosed = false
        // It comes to where the document is, also when that is as large as the screen.
        panel.collectionBehavior = [.moveToActiveSpace, .fullScreenAuxiliary]
        panel.delegate = self
        panel.autorecalculatesKeyViewLoop = true
        Look.put(content, in: panel)
        Look.fit(panel, to: size ?? content.fittingSize)
        panel.setFrameAutosaveName(name)
    }

    /// Goes, for another in its place; where its top left corner was, if it was open.
    fileprivate func retire() -> NSPoint? {
        let place = isOpen ? NSPoint(x: panel.frame.minX, y: panel.frame.maxY) : nil
        panel.delegate = nil
        panel.setFrameAutosaveName("")
        panel.orderOut(nil)
        return place
    }

    func reopen(at corner: NSPoint) {
        panel.setFrameTopLeftPoint(corner)
        panel.orderFront(nil)
        update()
    }

    var isOpen: Bool { panel.isVisible }

    func open() {
        if !panel.setFrameUsingName(name), let window = front?.window { place(at: window.frame) }
        panel.orderFront(nil)
        bringReaderBack()
    }

    /// Where it opens unless it has been moved before: below the top right corner of the document.
    func place(at document: NSRect) {
        panel.setFrameTopLeftPoint(NSPoint(x: document.maxX - 40, y: document.maxY - 90))
    }

    /// Whether it opens without the keyboard: what is typed goes on into the document.
    var leavesKeyboard: Bool { false }

    /// VoiceOver goes to a window that comes, and stays there: this brings it back to the text, where the keyboard is.
    fileprivate func bringReaderBack() {
        guard Voice.isOn(), leavesKeyboard else { return }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            guard let self, isOpen, !panel.isKeyWindow, let page = front?.page, page.window?.firstResponder === page else { return }
            NSAccessibility.post(element: page, notification: .focusedUIElementChanged)
        }
    }

    /// Shows what the front document has now.
    func update() {}

    /// Escape, ⌘. or ⌘W, where there is a Cancel for it; the other panels close, if they have a box for that.
    func cancel() -> Bool { false }
}

/// The panels there are; they follow the front document.
enum Panels {
    private(set) static var find = FindPanel()
    private(set) static var spelling = SpellingPanel()
    private(set) static var style = StylePanel()
    private(set) static var table = TablePalette()
    private(set) static var merge = MergeHelper()
    private(set) static var clipboard = ClipboardWindow()
    private static var all: [ToolPanel] { [find, spelling, merge, clipboard, style, table] }

    /// Above all windows, or among them, as long as the guide is in front.
    static func float(_ isAbove: Bool) {
        for panel in all { panel.panel.isFloatingPanel = isAbove }
    }

    /// The look has been changed: other panels come where these were, with the same in them.
    static func renew() {
        let (before, helper) = (find, merge)
        let places = all.map { $0.retire() }
        (find, spelling, merge, clipboard) = (FindPanel(), SpellingPanel(), MergeHelper(), ClipboardWindow())
        // These two open by themselves.
        (style, table) = (StylePanel(), TablePalette())
        find.take(before)
        merge.take(helper)
        for (panel, place) in zip([find, spelling, merge, clipboard] as [ToolPanel], places) {
            if let place { panel.reopen(at: place) }
        }
    }

    /// Something changed in `controller`'s document, or it came to the front.
    static func update(_ controller: DocumentWindowController) {
        guard controller === DocumentWindowController.front else { return }
        style.update()
        table.update()
        if spelling.isOpen { spelling.update() }
    }
}

private func stack(_ views: [NSView], across: Bool = false, spacing: Double = 8) -> NSStackView {
    let stack = NSStackView(views: views)
    stack.orientation = across ? .horizontal : .vertical
    stack.alignment = across ? .centerY : .leading
    stack.spacing = spacing
    return stack
}

private func framed(_ stack: NSStackView, by edge: Double = 14) -> NSStackView {
    stack.edgeInsets = NSEdgeInsets(top: edge, left: edge, bottom: edge, right: edge)
    for view in stack.views {
        view.trailingAnchor.constraint(lessThanOrEqualTo: stack.trailingAnchor, constant: -edge).isActive = true
    }
    return stack
}

private func label(_ text: String, width: Double? = nil) -> NSTextField {
    let label = Look.label(text)
    if let width {
        label.alignment = .right
        Look.align([label], least: width)
    }
    return label
}

/// Labels as wide as each other.
private func labels(_ texts: [String], least: Double) -> [NSTextField] {
    let labels = texts.map { Look.label($0) }
    for label in labels { label.alignment = .right }
    Look.align(labels, least: least)
    return labels
}

// MARK: Find/Replace

extension NSTextView {
    /// Pastes into a field of the panel, with the signs for what it cannot hold: ^R a return, ^T a tab, ^^ the
    /// sign itself (spec/find.md).
    func pasteWithSigns() {
        guard var text = NSPasteboard.general.string(forType: .string) else { return NSSound.beep() }
        for (what, sign) in [("^", "^^"), ("\t", "^T"), ("\r\n", "^R"), ("\n", "^R"), ("\r", "^R")] {
            text = text.replacingOccurrences(of: what, with: sign)
        }
        insertText(text, replacementRange: selectedRange())
    }
}

/// What the panel's fields are typed in; Classic's have an editor of their own.
private final class SignEditor: NSTextView {
    override func paste(_ sender: Any?) { pasteWithSigns() }
}

/// Edit ▸ Find/Replace… One for all documents, as in WriteNow: what is looked for in one can be
/// looked for in the next.
final class FindPanel: ToolPanel {
    private let text = Look.field()
    private let replacement = Look.field()
    private let boxes = ["Find Backward", "Wrap Around", "Whole Word", "Match Case"].map { Look.checkBox($0) }
    private let editor = SignEditor()

    init() {
        editor.isFieldEditor = true
        for field in [text, replacement] { (field as? ClassicField)?.hasSigns = true }
        // In Modern Find goes round all of the document anyway.
        boxes[1].isHidden = !Look.isClassic
        let titles = ["Find", "Replace", "Replace, then Find", "Replace All"]
        let buttons = titles.map { Look.button($0) }
        for field in [text, replacement] { field.widthAnchor.constraint(equalToConstant: 330).isActive = true }
        text.setAccessibilityLabel("Find text".said)
        replacement.setAccessibilityLabel("Replace with".said)
        let names = labels(["Find text:", "Replace with:"], least: Look.isClassic ? 100 : 90)
        let rows = [
            stack([names[0], text], across: true), stack([names[1], replacement], across: true),
            stack(boxes, across: true, spacing: 14), stack(buttons, across: true),
        ]
        super.init("Find/Replace", framed(stack(rows, spacing: 12)))
        for (n, button) in buttons.enumerated() {
            (button.tag, button.target, button.action) = (n + 1, self, #selector(press))
        }
        buttons[0].keyEquivalent = "\r"
        panel.initialFirstResponder = text
    }

    override func open() {
        super.open()
        panel.makeKeyAndOrderFront(nil)
        panel.makeFirstResponder(text)
        text.selectText(nil)
    }

    /// For the self-test: pastes into the first field and gives what it has then.
    func paste() -> String {
        open()
        NSApp.sendAction(#selector(NSText.paste), to: text.currentEditor(), from: nil)
        return text.stringValue
    }

    func windowWillReturnFieldEditor(_ sender: NSWindow, to client: Any?) -> Any? {
        client as? NSTextField === text || client as? NSTextField === replacement ? editor : nil
    }

    @objc private func press(_ sender: NSButton) { run(Session.FindAction(rawValue: Int32(sender.tag)) ?? .find) }

    /// Whether it has the keyboard: ⌘F is Find Next then (spec/menus.md, "Dimmed items").
    var isInUse: Bool { panel.isKeyWindow }

    func next() { run(.find) }

    /// Edit ▸ Find Again; with nothing looked for yet it opens the window, as in WriteNow.
    func again() {
        if text.stringValue.isEmpty { open() } else { run(.find) }
    }

    private func run(_ action: Session.FindAction) {
        guard let front else { return NSSound.beep() }
        let bits = boxes.enumerated().reduce(0) { $0 + ($1.element.state == .on ? 1 << $1.offset : 0) }
        front.act {
            $0.find(
                text.stringValue, replacement: replacement.stringValue, options: FindOptions(rawValue: bits), action)
        }
    }

    fileprivate func take(_ other: FindPanel) {
        (text.stringValue, replacement.stringValue) = (other.text.stringValue, other.replacement.stringValue)
        for (box, old) in zip(boxes, other.boxes) { box.state = old.state }
    }

    /// For the self-test: fills the fields and presses a button.
    func fill(_ find: String, _ replace: String, _ action: Session.FindAction) {
        (text.stringValue, replacement.stringValue) = (find, replace)
        run(action)
    }
}

// MARK: Check Spelling

/// Edit ▸ Check Spelling… The wrong word is the selection in the document, which keeps the keys.
final class SpellingPanel: ToolPanel {
    private static let kept = "LearnedWords"

    private let guesses = stack([], spacing: 4)
    private let message = label("")
    private let after = Look.checkBox("Check after replace")
    private let loading = Look.button("Load…")
    private let removing = Look.button("Remove")
    private let language = Look.popUp()

    init() {
        let buttons = ["Check", "Ignore", "Learn", "Forget"].map { Look.button($0) }
        guesses.widthAnchor.constraint(equalToConstant: 190).isActive = true
        guesses.heightAnchor.constraint(equalToConstant: 170).isActive = true
        let left = stack(buttons + [loading, removing])
        Look.align(buttons + [loading, removing], least: 90)
        let columns = stack([left, guesses], across: true, spacing: 14)
        columns.alignment = .top
        language.addItems(withTitles: WordLists.choices.map(\.said))
        language.setAccessibilityLabel("Language".said)
        let languages = stack([label("Language:"), language], across: true)
        super.init("Check Spelling", framed(stack([columns, message, after, languages], spacing: 10)))
        (language.target, language.action) = (self, #selector(chooseLanguage))
        for (n, button) in buttons.enumerated() {
            (button.tag, button.target, button.action) = (n + 1, self, #selector(press))
        }
        buttons[0].keyEquivalent = "\r"
        (after.target, after.action, after.tag) = (self, #selector(press), 5)
        (loading.target, loading.action) = (self, #selector(chooseWords))
        (removing.target, removing.action) = (self, #selector(removeWords))
    }

    override var leavesKeyboard: Bool { true }

    /// Gives a document the words before it is checked: those for the paragraph, or for the text `anywhere`.
    @discardableResult static func prepare(_ controller: DocumentWindowController, anywhere: Bool = false) -> Bool {
        guard WordLists.give(controller.session, anywhere: anywhere) else { return false }
        controller.session.learnedWords = UserDefaults.standard.string(forKey: Self.kept) ?? ""
        return true
    }

    private static func prepareAll() {
        for window in NSDocumentController.shared.documents.flatMap(\.windowControllers) {
            if let window = window as? DocumentWindowController { prepare(window, anywhere: window.session.spellingState.open) }
        }
    }

    @objc private func chooseLanguage() { check(in: language.indexOfSelectedItem) }

    /// Checks in another of the languages from now on, by its number in the pop-up, and looks up again what is selected.
    func check(in language: Int) {
        WordLists.choice = language
        if isOpen { lookAgain() }
    }

    private func lookAgain() {
        Self.prepareAll()
        front?.act { $0.spelling(.lookUpSelected) }
        update()
    }

    override func open() {
        guard let front, Self.prepare(front, anywhere: true) else { return NSSound.beep() }
        front.act { $0.spelling(.open) }
        super.open()
        update()
    }

    @objc private func press(_ sender: NSButton) {
        run(Session.SpellingAction(rawValue: Int32(sender.tag)) ?? .check)
    }

    func run(_ action: Session.SpellingAction) {
        guard let front, front.session.spellingState.open || Self.prepare(front, anywhere: true) else { return NSSound.beep() }
        front.act { $0.spelling(action) }
        // A word may be wrong only because the paragraph was written in another language since the panel opened.
        if WordLists.isOneLeft, front.session.isInAnotherLanguage(anywhere: false) {
            lookAgain()
            // It is right after all.
            if front.session.spellingState.dimmed == 1 { front.act { $0.spelling(.check) } }
        }
        if action == .learn || action == .forget {
            UserDefaults.standard.set(front.session.learnedWords, forKey: Self.kept)
            // The other documents know them too: what one of those learns next is kept instead of this.
            Self.prepareAll()
        }
        update()
    }

    @objc private func use(_ sender: NSButton) {
        front?.act { $0.useGuess(sender.tag) }
        update()
    }

    @objc private func chooseWords() {
        let open = NSOpenPanel()
        open.prompt = "Load".said
        open.beginSheetModal(for: panel) { [weak self] answer in
            guard answer == .OK, let url = open.url else { return }
            // Once this sheet is gone: there may be an alert.
            RunLoop.main.perform { self?.loadWords(url) }
        }
    }

    func loadWords(_ url: URL) {
        changeWords {
            let count = try WordLists.load(url)
            return "\(url.lastPathComponent): \(count.formatted(.number.locale(Language.locale))) words, for every language.".said
        }
    }

    @objc func removeWords() {
        let name = WordLists.name ?? ""
        changeWords {
            try WordLists.removeOwn()
            return "\(name) is not used any more.".said
        }
    }

    /// Every document gets the words after `change`, and the panel says what that returns.
    private func changeWords(_ change: () throws -> String) {
        do {
            let told = try change()
            Self.prepareAll()
            update()
            guesses.views.forEach { $0.removeFromSuperview() }
            message.stringValue = told
        } catch {
            Question.ask(error.localizedDescription, on: panel)
        }
    }

    override func update() {
        guard let state = front?.session.spellingState else {
            // The last document is closed: the words in here were for that.
            guesses.views.forEach { $0.removeFromSuperview() }
            return message.stringValue = ""
        }
        after.state = state.check_after_replace ? .on : .off
        (removing.isHidden, removing.toolTip) = (WordLists.name == nil, WordLists.name)
        language.selectItem(at: WordLists.choice)
        message.stringValue = (state.message ?? "").said
        guesses.views.forEach { $0.removeFromSuperview() }
        for (n, guess) in state.guesses.enumerated() {
            let button = Look.button("", self, #selector(use))
            (button.title, button.tag, button.isEnabled) = (guess, n, n >= state.dimmed)
            guesses.addView(button, in: .top)
        }
    }

    @objc func windowWillClose(_ notification: Notification) { front?.act { $0.spelling(.close) } }
}

// MARK: Merge Helper

/// File ▸ Merge Helper: pop-up menus that put commands and field names in a form letter.
final class MergeHelper: ToolPanel {
    private static let commands: [(String, String?)] = [
        ("IF", "«IF fieldname > value»text«ENDIF»"),
        ("IF ELSE", "«IF fieldname > value»text1«ELSE»text2«ENDIF»"),
        ("SET", "«SET fieldname =?»"), ("ASK", "«ASK fieldname =?message»"), ("INCLUDE", "«INCLUDE ?»"),
        ("OMIT", "«OMIT»"), ("NEXT", "«NEXT»"), ("DATA…", nil), ("«", "«"), ("»", "»"),
    ]
    private let command = Look.popUp(pullsDown: true)
    private let field = Look.popUp(pullsDown: true)
    /// The data document's field names, and the letter they are for.
    private var names: [String]?
    private weak var letter: DocumentWindowController?

    init() {
        command.addItems(withTitles: ["Insert Command".said] + Self.commands.map(\.0))
        field.addItem(withTitle: "Insert Fieldname".said)
        Look.align([command, field], least: 160)
        command.setAccessibilityLabel("Insert Command".said)
        field.setAccessibilityLabel("Insert Fieldname".said)
        super.init("Merge Helper", framed(stack([command, field], across: true, spacing: 12)))
        for popup in [command, field] { (popup.target, popup.action) = (self, #selector(choose)) }
        fill()
    }

    fileprivate func take(_ other: MergeHelper) {
        (names, letter) = (other.names, other.letter)
        fill()
    }

    private func fill() {
        field.removeAllItems()
        field.addItem(withTitle: "Insert Fieldname".said)
        // One by one: two fields of the same name are two items.
        for name in names ?? [] { field.menu?.addItem(withTitle: name, action: nil, keyEquivalent: "") }
        field.isEnabled = names?.isEmpty == false
    }

    /// It asks for the data document first, unless the letter names one that is there.
    override func open() {
        guard let front else { return NSSound.beep() }
        if let name = front.session.dataCommand, let file = Merging.file(name, for: front) {
            names = Merging.source(file)?.fieldNames
        } else if names == nil || letter !== front {
            chooseData()
        }
        letter = front
        fill()
        super.open()
    }

    private func chooseData() {
        guard let front else { return }
        names = nil
        let file = Merging.chooseData()
        let source = file.flatMap(Merging.source)
        names = source?.fieldNames
        front.act { $0.insertDataCommand(source == nil ? nil : file?.lastPathComponent) }
        fill()
    }

    @objc private func choose(_ sender: NSPopUpButton) {
        guard sender.indexOfSelectedItem > 0 else { return }
        if sender === field { return insert(field: sender.indexOfSelectedItem - 1) }
        insert(command: sender.indexOfSelectedItem - 1)
    }

    /// Also for the self-test.
    func insert(command index: Int) {
        guard let text = Self.commands[index].1 else { return chooseData() }
        front?.act { $0.insertMergeText(text.said) }
    }

    func insert(field index: Int) {
        guard let names, names.indices.contains(index) else { return }
        front?.act { $0.insertMergeText("«\(names[index])»") }
    }
}

// MARK: The styles' dialogs

/// The Paragraph Style, Character Style and Edit/Delete Style dialogs: open as long as the core
/// says so. The Font, Size and Style menus and the ruler define the style meanwhile.
final class StylePanel: ToolPanel {
    private static let affects = [
        "Font", "Size", "Style", "Color", "Super/Sub", "Left Margin", "First Line Indent", "Right Margin", "Alignment",
        "Line Spacing", "Tabs",
    ]
    private let nameField = Look.field()
    private let (key, next, base) = (Look.popUp(), Look.popUp(), Look.popUp())
    private var boxes: [NSButton] = []
    private let definition = Look.words("", width: 320)
    private let list = NSTableView()
    private let deleting = Look.button("Delete")
    /// A style's dialog has no OK without a name.
    private var ok: NSButton?
    private var rows: [Styles.List.Row?] = []
    private var content = NSView()
    /// What it was made for: with another kind of dialog it is made anew.
    private var made = ""
    private var updating = false

    init() {
        super.init("Style", NSView(), closable: false)
        for popup in [key, next, base] {
            (popup.target, popup.action) = (self, #selector(choose))
            popup.widthAnchor.constraint(equalToConstant: 200).isActive = true
        }
        nameField.delegate = self
        nameField.widthAnchor.constraint(equalToConstant: 200).isActive = true
        definition.font = Look.now.smallFont
        definition.widthAnchor.constraint(equalToConstant: 320).isActive = true
        boxes = Self.affects.enumerated().map { n, title in
            let box = Look.checkBox(title, self, #selector(toggle))
            box.tag = n
            return box
        }
        (deleting.target, deleting.action, deleting.tag) = (self, #selector(listPress), 1)
        let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("name"))
        column.width = 300
        list.addTableColumn(column)
        list.headerView = nil
        list.setAccessibilityLabel("Styles".said)
        definition.setAccessibilityLabel("Definition".said)
        (list.dataSource, list.delegate) = (self, self)
        (list.target, list.doubleAction) = (self, #selector(edit))
        if Look.isClassic { (list.style, list.rowHeight, list.focusRingType) = (.plain, 18, .none) }
    }

    var bases: [String] { base.itemTitles }

    /// The document whose dialog shows: closing one style's dialog is not for another document.
    private var styles: Styles? { front?.session.styles }

    override func update() {
        guard let styles, styles.dialog != nil || styles.list != nil else {
            made = ""
            if isOpen { panel.orderOut(nil) }
            return
        }
        updating = true
        defer { updating = false }
        let kind = styles.dialog.map { "\($0.kind) \($0.editing) \($0.marker) \($0.affects != nil)" } ?? "list"
        let new = kind != made
        if new { layOut(styles) }
        made = kind
        if let dialog = styles.dialog { fill(dialog, styles) } else if let list = styles.list { fill(list) }
        Look.fit(panel, to: content.fittingSize)
        guard new else { return }
        open()
        // It has the keyboard, in the name or the list, as on the web page, so that Escape comes to its Cancel.
        let isNamed = styles.dialog?.fixed == false
        panel.makeKeyAndOrderFront(nil)
        panel.makeFirstResponder(isNamed ? nameField : styles.list != nil ? list : nil)
        if isNamed { nameField.selectText(nil) }
    }

    private func layOut(_ styles: Styles) {
        let texts = ["Name:", "⌘ Key:", "Next paragraph use:", "Base this style on:"]
        let names = labels(texts, least: Look.isClassic ? 150 : 130)
        let line = { (n: Int, view: NSView) in
            view.setAccessibilityLabel(texts[n].said.withoutColon)
            return stack([names[n], view], across: true)
        }
        var views: [NSView] = []
        var buttons = [Look.button("Cancel", self, #selector(press))]
        buttons[0].keyEquivalent = "\u{1b}"
        if let dialog = styles.dialog {
            name =
                dialog.marker ? "Footnote Style" : dialog.kind == .paragraph ? "Paragraph Style" : "Character Style"
            views = [line(0, nameField)]
            if !dialog.marker {
                views.append(line(1, key))
                if dialog.kind == .paragraph { views.append(line(2, next)) }
                views.append(line(3, base))
            }
            if let affects = dialog.affects {
                let shown = Array(boxes.prefix(affects.count))
                let columns = stride(from: 0, to: shown.count, by: 4).map {
                    stack(Array(shown[$0..<min($0 + 4, shown.count)]), spacing: 4)
                }
                let table = stack(columns, across: true, spacing: 16)
                table.alignment = .top
                views += [label("Affects:"), table]
            }
            views.append(definition)
            buttons.append(Look.button("OK", self, #selector(press)))
        } else {
            name = "Edit/Delete Style"
            let scroll = NSScrollView()
            scroll.documentView = list
            scroll.hasVerticalScroller = true
            scroll.widthAnchor.constraint(equalToConstant: 320).isActive = true
            scroll.heightAnchor.constraint(equalToConstant: 200).isActive = true
            views = [Look.framed(scroll), definition]
            buttons += [deleting, Look.button("Edit…", self, #selector(edit))]
        }
        buttons[buttons.count - 1].keyEquivalent = "\r"
        if styles.dialog != nil { buttons[1].tag = 1 }
        ok = styles.dialog.map { _ in buttons[1] }
        let row = stack([NSView()] + buttons, across: true, spacing: Look.isClassic ? 16 : 8)
        views.append(row)
        content = framed(stack(views, spacing: 10))
        row.widthAnchor.constraint(equalTo: content.widthAnchor, constant: -28).isActive = true
        Look.put(content, in: panel)
    }

    private func fill(_ dialog: Styles.Dialog, _ styles: Styles) {
        if nameField.stringValue != dialog.name { nameField.stringValue = dialog.name }
        nameField.isEnabled = !dialog.fixed
        ok?.isEnabled = !dialog.name.isEmpty
        let same = dialog.kind == .paragraph ? styles.paragraph : styles.character.filter { $0.number != 0 }
        let listed: [(String, Int)?] = [nil] + same.map { (String(repeating: "    ", count: $0.depth ?? 0) + $0.name, $0.number) }
        let keys = front?.session.styleKeys ?? []
        let named = { (key: Styles.Key) in key.from.map { "\(key.label) (instead of \($0))".said } ?? key.label }
        fill(key, keys.map { $0.map { ($0.key == 0 ? "None".said : named($0), $0.key) } }, dialog.key)
        key.autoenablesItems = false
        for (item, key) in zip(key.itemArray, keys) { item.isEnabled = key?.taken != true }
        fill(next, [("This Style".said, 0)] + listed, dialog.next)
        next.autoenablesItems = false
        next.itemArray.first { $0.tag == dialog.number && dialog.editing }?.isEnabled = false
        // Not itself or a style based on it. Body Style has none.
        base.isEnabled = dialog.number != 1
        fill(base, [("None".said, 0)] + listed.filter { $0.map { dialog.bases.contains($0.1) } ?? true }, dialog.based_on)
        for (box, on) in zip(boxes, dialog.affects ?? []) { box.state = on ? .on : .off }
        definition.stringValue = words(dialog.definition)
    }

    private func fill(_ popup: NSPopUpButton, _ items: [(String, Int)?], _ chosen: Int) {
        popup.menu?.items = items.map { item in
            guard let item else { return .separator() }
            let made = NSMenuItem(title: item.0, action: nil, keyEquivalent: "")
            made.tag = item.1
            return made
        }
        if popup.menu?.items.contains(where: { !$0.isSeparatorItem && $0.tag == chosen }) == true {
            popup.select(popup.menu?.items.first { !$0.isSeparatorItem && $0.tag == chosen })
        }
    }

    private func fill(_ now: Styles.List) {
        rows = now.rows
        list.reloadData()
        if let row = rows.firstIndex(where: { $0?.number == now.selected }) {
            list.selectRowIndexes([row], byExtendingSelection: false)
            list.scrollRowToVisible(row)
        }
        deleting.isEnabled = now.deletable
        definition.stringValue = words(now.definition)
    }

    /// The style in words; the dotted lines between its parts are empty lines here.
    private func words(_ definition: [String?]) -> String { definition.map { $0 ?? "" }.joined(separator: "\n") }

    // MARK: Its controls

    private func act(_ change: (Session) -> Void) { front?.act(change) }

    @objc private func choose(_ sender: NSPopUpButton) {
        let tag = sender.selectedItem?.tag ?? 0
        act {
            if sender === key {
                $0.chooseInStyle(key: tag)
            } else if sender === next {
                $0.chooseInStyle(next: tag)
            } else {
                $0.chooseInStyle(base: tag)
            }
        }
    }

    @objc private func toggle(_ sender: NSButton) { act { $0.toggleAffects(sender.tag) } }

    /// Cancel, or OK with 1.
    @objc private func press(_ sender: NSButton) { leave(sender.tag == 1 ? "Return" : "alt+period") }

    override func cancel() -> Bool {
        leave("alt+period")
        return true
    }

    private func leave(_ key: String) {
        let list = styles?.list != nil
        act { if list { $0.styleList(.cancel) } else { $0.key(key) } }
    }

    @objc private func listPress(_ sender: NSButton) { act { $0.styleList(.delete) } }
    @objc private func edit(_ sender: Any?) { act { $0.styleList(.edit) } }
}

extension StylePanel: NSTextFieldDelegate, NSTableViewDataSource, NSTableViewDelegate {
    func controlTextDidChange(_ notification: Notification) {
        front?.session.nameStyle(nameField.stringValue)
        ok?.isEnabled = !nameField.stringValue.isEmpty
    }

    func numberOfRows(in tableView: NSTableView) -> Int { rows.count }

    func tableView(_ tableView: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? {
        guard let style = rows[row] else { return Look.line(dotted: true) }
        let row = label("")
        row.stringValue = String(repeating: "    ", count: style.depth) + style.name
        return row
    }

    func tableView(_ tableView: NSTableView, rowViewForRow row: Int) -> NSTableRowView? {
        Look.isClassic ? ClassicRow() : nil
    }

    func tableView(_ tableView: NSTableView, shouldSelectRow row: Int) -> Bool { rows[row] != nil }

    func tableViewSelectionDidChange(_ notification: Notification) {
        guard !updating, rows.indices.contains(list.selectedRow), let style = rows[list.selectedRow] else { return }
        front?.act { $0.styleList(.select, style.number) }
    }
}

// MARK: The table palette

/// The tools for the chosen cells of a table, there while the insertion point is in one. They stand beside the paper
/// and go along with it, until a hand puts them elsewhere.
final class TablePalette: ToolPanel {
    private let join: NSButton
    private static let kept = "Table Tools"
    private var isByHand = false

    private static let tools: [(String, Session.TableTool)] = [
        ("Add Columns", .addColumns), ("Add Rows", .addRows), ("Remove Columns", .removeColumns),
        ("Remove Rows", .removeRows), ("Split Cells into Rows", .cutIntoRows),
        ("Split Cells into Columns", .cutIntoColumns), ("Join Cells", .join),
    ]

    /// The same for the menu at the pointer.
    static var commands: [CommandItem] {
        tools.map { title, tool in
            CommandItem(title, state: { .init(enabled: tool != .join || $0.session.canJoin) }) { $0.act { $0.use(tool) } }
        } + [CommandItem("Fill…") { fill($0) }, CommandItem("Borders…") { Dialogs.borders($0) }]
    }

    private static func fill(_ window: DocumentWindowController) {
        Dialogs.colour(window, title: "Fill", cells: true) { session, colour in session.fillCells(colour) }
    }

    init() {
        let buttons = Self.tools.map { title, tool in
            let button = Look.button(title, nil, #selector(use))
            button.tag = Int(tool.rawValue)
            return button
        }
        let (fill, borders) = (
            Look.button("Fill…", nil, #selector(fillCells)), Look.button("Borders…", nil, #selector(drawBorders))
        )
        join = buttons[6]
        Look.shrink(buttons + [fill, borders])
        Look.align(buttons + [fill, borders], least: Look.isClassic ? 190 : 150)
        super.init("Table", framed(stack(buttons + [fill, borders], spacing: 6), by: 10), closable: false)
        for button in buttons + [fill, borders] { button.target = self }
        panel.setFrameAutosaveName("")
    }

    override var leavesKeyboard: Bool { true }

    override func open() {
        isByHand = panel.setFrameUsingName(Self.kept)
        follow()
        panel.orderFront(nil)
        bringReaderBack()
    }

    func follow() {
        guard !isByHand, isOpen || front?.shown.palette == true, let place = front?.besidePaper else { return }
        let most: Double = (front?.window?.screen?.visibleFrame.maxX ?? .infinity) - panel.frame.width
        panel.setFrameTopLeftPoint(NSPoint(x: min(place.x + 10, most), y: place.y))
    }

    /// Only a hand on its title makes AppKit say so.
    @objc func windowWillMove(_ notification: Notification) {
        isByHand = true
        panel.setFrameAutosaveName(Self.kept)
    }

    override func update() {
        let wanted = front?.shown.palette == true
        if wanted != isOpen { if wanted { open() } else { panel.orderOut(nil) } }
        if wanted {
            follow()
            join.isEnabled = front?.session.canJoin ?? false
        }
    }

    @objc private func use(_ sender: NSButton) {
        guard let tool = Session.TableTool(rawValue: Int32(sender.tag)) else { return }
        front?.act { $0.use(tool) }
    }

    @objc private func fillCells(_ sender: Any?) { front.map(Self.fill) }
    @objc private func drawBorders(_ sender: Any?) { front.map(Dialogs.borders) }
}
