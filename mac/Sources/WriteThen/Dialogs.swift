import AppKit
import Core

/// A dialog on a document's window: some rows of controls over Cancel and OK.
final class Sheet {
    let panel = Look.isClassic
        ? ClassicDialog(contentRect: .zero, styleMask: [.borderless], backing: .buffered, defer: true)
        : NSPanel(contentRect: .zero, styleMask: [.titled], backing: .buffered, defer: true)
    private let window: NSWindow?
    private let hasCancel: Bool
    /// Of one that stands by itself.
    private var answered: ((Int) -> Void)?

    init(_ title: String, on window: NSWindow?, _ rows: [NSView], buttons: [String] = ["Cancel", "OK"]) {
        self.window = window
        hasCancel = buttons.first == "Cancel"
        Dialogs.alignLabels(in: rows)
        let heading = Look.heading(title)
        // As wide as it is, also where the rest needs less.
        heading.setContentCompressionResistancePriority(.defaultHigh, for: .horizontal)
        let row = NSStackView()
        if Look.isClassic { row.spacing = 16 }
        row.addView(NSView(), in: .leading)
        for (n, name) in buttons.enumerated() {
            let button = Look.button(name, self, #selector(press))
            button.tag = n
            if n == buttons.count - 1 { button.keyEquivalent = "\r" } else if ["Cancel", "Later"].contains(name) { button.keyEquivalent = "\u{1b}" }
            row.addView(button, in: .trailing)
        }
        let stack = NSStackView(views: [heading] + rows + [row])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 12
        stack.edgeInsets = NSEdgeInsets(top: 20, left: 20, bottom: 20, right: 20)
        row.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -40).isActive = true
        stack.widthAnchor.constraint(greaterThanOrEqualToConstant: 280).isActive = true
        for view in rows { view.trailingAnchor.constraint(lessThanOrEqualTo: stack.trailingAnchor, constant: -20).isActive = true }
        // On another window macOS rounds the corners: the outer line would be cut there, and is left out.
        let content = Look.isClassic ? ClassicFrame(stack, window == nil ? [1, 2, 2] : [0, 4, 2]) : stack
        if Look.isClassic { panel.appearance = NSAppearance(named: .aqua) }
        // Nobody sees it, but a screen reader says it.
        panel.title = title.said
        panel.setAccessibilityLabel(title.said)
        panel.autorecalculatesKeyViewLoop = true
        panel.contentView = content
        panel.setContentSize(content.fittingSize)
    }

    /// Shows it; `then` gets the number of the button pressed, 0 for the first.
    func run(focus: NSView? = nil, _ then: @escaping (Int) -> Void) {
        if let focus { panel.initialFirstResponder = focus }
        // It keeps itself until it closes.
        window?.beginSheet(panel) { [self] answer in
            _ = self
            then(answer.rawValue)
        }
    }

    /// Shows it by itself until it is answered.
    func runModal(focus: NSView? = nil) -> Int {
        if let focus { panel.initialFirstResponder = focus }
        panel.isMovableByWindowBackground = true
        panel.center()
        defer { panel.orderOut(nil) }
        return NSApp.runModal(for: panel).rawValue
    }

    /// Shows it by itself while everything else goes on, until it is answered or has to `leave`: in the middle and with
    /// the keyboard, or, when nobody has asked for it, at the top right of the screen and without. `then` is as in `run`.
    func stand(asked: Bool, _ then: @escaping (Int) -> Void) {
        answered = then
        panel.isMovableByWindowBackground = true
        // It stands above the text, where a window without a document says whose it is.
        let title = panel.title
        panel.title = "WriteThen"
        if asked {
            panel.center()
            return panel.makeKeyAndOrderFront(nil)
        }
        let room = (NSApp.mainWindow?.screen ?? NSScreen.main)?.visibleFrame ?? .zero
        panel.setFrameTopLeftPoint(NSPoint(x: room.maxX - panel.frame.width - 20, y: room.maxY - 20))
        panel.orderFront(nil)
        // Who cannot see it hears that it is there.
        let words: [NSAccessibility.NotificationUserInfoKey: Any] = [.announcement: title]
        NSAccessibility.post(element: NSApp.mainWindow ?? panel, notification: .announcementRequested, userInfo: words)
    }

    func leave() {
        answered = nil
        panel.orderOut(nil)
    }

    var isKey: Bool { panel.isKeyWindow }

    @objc private func press(_ sender: NSButton) { close(with: sender.tag) }

    func close(with answer: Int) {
        // Cancel leaves it whatever is in the fields.
        guard answer == 0 && hasCancel || panel.makeFirstResponder(nil) else { return NSSound.beep() }
        if let answered {
            leave()
            return answered(answer)
        }
        let answer = NSApplication.ModalResponse(answer)
        if let window { window.endSheet(panel, returnCode: answer) } else { NSApp.stopModal(withCode: answer) }
    }
}

/// A question or a message of WriteThen's: macOS's alert, or a dialog of Classic. The answer is the
/// number of the button, 0 for the first, which Return presses.
enum Question {
    /// `more` is said below it. `then` gets the place of the button in `buttons`, and a number
    /// below zero when the question went away without one.
    static func ask(
        _ text: String, more: String? = nil, _ buttons: [String] = ["OK"], on window: NSWindow,
        then: @escaping (Int) -> Void = { _ in }
    ) {
        if Look.isClassic {
            // Its last button is the one for Return.
            Sheet(whole(text, more), on: window, [], buttons: buttons.reversed()).run { button in
                then(buttons.indices.contains(button) ? buttons.count - 1 - button : -1)
            }
        } else {
            alert(text, more: more, buttons).beginSheetModal(for: window) { then($0.rawValue - first) }
        }
    }

    /// In the middle of the screen; `field` is to be filled in.
    static func ask(_ text: String, more: String? = nil, _ buttons: [String], field: NSTextField? = nil) -> Int {
        if Look.isClassic {
            field?.widthAnchor.constraint(equalToConstant: 280).isActive = true
            let sheet = Sheet(whole(text, more), on: nil, field.map { [$0] } ?? [], buttons: buttons.reversed())
            return buttons.count - 1 - sheet.runModal(focus: field)
        }
        let alert = alert(text, more: more, buttons)
        if let field {
            field.setFrameSize(NSSize(width: 280, height: field.fittingSize.height))
            alert.accessoryView = field
            alert.window.initialFirstResponder = field
        }
        return alert.runModal().rawValue - first
    }

    /// Classic has one text in a dialog.
    private static func whole(_ text: String, _ more: String?) -> String {
        more.map { "\(text.said) \($0.said)" } ?? text
    }

    private static let first = NSApplication.ModalResponse.alertFirstButtonReturn.rawValue

    private static func alert(_ text: String, more: String? = nil, _ buttons: [String]) -> NSAlert {
        let alert = NSAlert()
        alert.messageText = text.said
        alert.informativeText = more?.said ?? ""
        for title in buttons {
            let button = alert.addButton(withTitle: title.said)
            // Its first button would have Return, also where that is Cancel, which has Escape.
            if title == "Cancel" { button.keyEquivalent = "\u{1b}" }
            button.hasDestructiveAction = title == "Delete"
        }
        return alert
    }
}

extension String {
    /// What stands before a field, as its name.
    var withoutColon: String { hasSuffix(":") ? String(dropLast()) : self }
}

enum Dialogs {
    /// A whole number in a field, with what it is before it.
    private static func field(_ label: String, _ value: Int, _ range: ClosedRange<Int>) -> (row: NSView, field: NSTextField) {
        let field = Look.field()
        field.formatter = Numbers(Double(range.lowerBound)...Double(range.upperBound), decimals: 0)
        field.integerValue = value
        field.alignment = .right
        field.widthAnchor.constraint(equalToConstant: 60).isActive = true
        return (labelled(label, field), field)
    }

    /// What stands before a control, with a room of its own that the longest of a dialog says the width of.
    private final class RowLabel: NSView {
        let label: NSTextField
        let least: Double

        init(_ text: String, least: Double) {
            (label, self.least) = (Look.label(text), least)
            super.init(frame: .zero)
            label.translatesAutoresizingMaskIntoConstraints = false
            addSubview(label)
            NSLayoutConstraint.activate([
                label.trailingAnchor.constraint(equalTo: trailingAnchor), label.topAnchor.constraint(equalTo: topAnchor),
                label.bottomAnchor.constraint(equalTo: bottomAnchor),
            ])
        }

        required init?(coder: NSCoder) { fatalError("made in code") }
    }

    fileprivate static func alignLabels(in rows: [NSView]) {
        var labels: [RowLabel] = []
        func look(in view: NSView) {
            if let label = view as? RowLabel { labels.append(label) }
            view.subviews.forEach(look)
        }
        rows.forEach(look)
        let wide = labels.map { max($0.least, $0.label.intrinsicContentSize.width.rounded(.up)) }.max() ?? 0
        for label in labels { label.widthAnchor.constraint(equalToConstant: wide).isActive = true }
    }

    private static func choices(_ names: [String]) -> NSPopUpButton {
        let choice = Look.popUp()
        choice.addItems(withTitles: names.map(\.said))
        return choice
    }

    /// Format ▸ Insert Table…, or Text to Table… with text selected, which has the formats alone.
    static func table(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let fromText = controller.session.tableItem == .textToTable
        let format = TableFormats()
        let (columns, rows) = (field("Columns:", 5, 1...40), field("Rows:", 3, 1...60))
        let sheet = Sheet(
            fromText ? "Text to Table" : "Insert Table", on: window, [format] + (fromText ? [] : [columns.row, rows.row]))
        sheet.run(focus: fromText ? nil : columns.field) {
            guard $0 == 1 else { return }
            controller.act {
                if fromText {
                    $0.textToTable(format: format.chosen)
                } else {
                    $0.insertTable(
                        format: format.chosen, columns: columns.field.integerValue, rows: rows.field.integerValue)
                }
            }
        }
    }

    /// File ▸ Merge…: which records, and where the letters go.
    static func merge(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let range = MergeRange()
        let sheet = Sheet("Merge", on: window, [range], buttons: ["Cancel", "New Document", "Printer"])
        sheet.run { answer in
            guard answer > 0 else { return }
            let (from, to) = range.chosen
            // After the sheet is gone: the merge has dialogs of its own. Not on the main queue, which would
            // then stand still while they are open.
            RunLoop.main.perform { Merging.merge(controller, from: from, to: to, print: answer == 2) }
        }
    }

    static func size(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let points = field("Points:", controller.format.size, 1...500)
        Sheet("Size", on: window, [points.row]).run(focus: points.field) {
            if $0 == 1 { controller.command { $0.setSize(points.field.integerValue) } }
        }
    }

    static func page(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let page = field("Go to page:", controller.session.nextPage, 0...99999)
        Sheet("Go to Page", on: window, [page.row]).run(focus: page.field) {
            if $0 == 1 { controller.act { $0.goToPage(page.field.integerValue) } }
        }
    }

    static func date(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        guard Look.isClassic else { return dateForms(controller, window) }
        let (what, how) = (choices(["Date", "Time"]), choices(["Fixed Text", "Updating Marker"]))
        what.setAccessibilityLabel("What to insert".said)
        how.setAccessibilityLabel("As".said)
        Sheet("Insert Date/Time", on: window, [what, how]).run {
            guard $0 == 1 else { return }
            controller.act { $0.insertDate(time: what.indexOfSelectedItem == 1, updating: how.indexOfSelectedItem == 1) }
        }
    }

    /// Insert Date/Time… in Modern: the forms that a date has in a letter, and those of a marker.
    private static func dateForms(_ controller: DocumentWindowController, _ window: NSWindow) {
        let choice = DateChoice(controller.session)
        Sheet("Insert Date/Time", on: window, [choice]).run {
            if $0 == 1 { controller.act { choice.insert(in: $0) } }
        }
    }

    static func changeCase(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let names = ["Cancel", "Capitalize Words", "Lowercase", "Uppercase"]
        Sheet("Change case of selected text to:", on: window, [], buttons: names).run { answer in
            if answer > 0 { controller.act { $0.changeCase(answer - 1) } }
        }
    }

    static func count(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let count = controller.session.count
        let rows: [(String, String)] = [
            ("Words:", "\(count.words)"), ("Characters:", "\(count.characters)"), ("Paragraphs:", "\(count.paragraphs)"),
            ("Characters per word:", count.characters_per_word.numberSaid.said),
            ("Words per paragraph:", count.words_per_paragraph.numberSaid.said),
        ]
        let grid = NSGridView(views: rows.map { [Look.label($0.0), Look.label($0.1)] })
        grid.column(at: 0).xPlacement = .trailing
        grid.column(at: 1).xPlacement = .trailing
        let title =
            switch count.of {
            case .document: "In the entire document"
            case .headers: "In headers and footers"
            case .footnotes: "In footnotes"
            case .selection: "In the selected text"
            }
        Sheet(title, on: window, [grid], buttons: ["OK"]).run { _ in }
    }

    /// Style ▸ Color…, or a table's fill: WriteNow's palette (spec/menus.md).
    static func colour(
        _ controller: DocumentWindowController, title: String = "Color", cells: Bool = false,
        _ use: @escaping (Session, Colour) -> Void = { $0.setColour($1) }
    ) {
        guard let window = controller.window else { return }
        let palette = Swatches(controller.session.palette(cells: cells))
        let sheet = Sheet(title, on: window, [palette], buttons: ["Cancel"])
        palette.choose = { colour in
            sheet.close(with: 0)
            controller.act { use($0, colour) }
        }
        sheet.run(focus: palette) { _ in }
    }

    /// The table palette's Borders.
    static func borders(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let names: [Session.Border: String] = [
            .unchanged: "Leave as it is", .none: "None", .hairline: "Hairline", .single: "Line", .thick: "Thick",
            .double: "Double", .dotted: "Dotted",
        ]
        let several = controller.session.chosenCells > 1
        let sides = ["Top:", "Right:", "Bottom:", "Left:"] + (several ? ["Level lines inside:", "Upright lines inside:"] : [])
        guard Look.isClassic else { return borders(controller, on: window, several, sides, names) }
        let lines = sides.map { _ in choices(Session.Border.allCases.map { names[$0] ?? "" }) }
        let rows = zip(sides, lines).map { labelled($0, $1) }
        Sheet("Borders", on: window, rows).run {
            guard $0 == 1 else { return }
            let chosen = lines.map { Session.Border.allCases[max(0, $0.indexOfSelectedItem)] }
            controller.act { $0.setBorders(chosen) }
        }
    }

    /// The same in Modern: with what the lines are now, and a picture of the cells.
    private static func borders(
        _ controller: DocumentWindowController, on window: NSWindow, _ several: Bool, _ sides: [String],
        _ names: [Session.Border: String]
    ) {
        let now = controller.session.borders
        let styles = Session.Border.allCases.filter { $0 != .unchanged }
        // The last item is there while the lines differ only.
        let list = { choices(styles.map { names[$0] ?? "" } + ["Different"]) }
        let choose = { (popup: NSPopUpButton, style: Session.Border) in
            popup.lastItem?.isHidden = style != .unchanged
            popup.selectItem(at: styles.firstIndex(of: style) ?? styles.count)
        }
        let chosen = { (popup: NSPopUpButton) -> Session.Border in
            styles.indices.contains(popup.indexOfSelectedItem) ? styles[popup.indexOfSelectedItem] : .unchanged
        }
        let (round, lines) = (list(), sides.map { _ in list() })
        zip(lines, now).forEach { choose($0, $1) }
        let picture = CellsPicture(several)
        let tell = {
            picture.styles = lines.map(chosen)
            let around = Set(picture.styles.prefix(4))
            choose(round, around.count == 1 ? around.first! : .unchanged)
        }
        tell()
        let one = ActionWatcher(tell)
        let all = ActionWatcher {
            let style = chosen(round)
            if style != .unchanged { lines.prefix(4).forEach { choose($0, style) } }
            tell()
        }
        (round.target, round.action) = (all, #selector(ActionWatcher.fire))
        for line in lines { (line.target, line.action) = (one, #selector(ActionWatcher.fire)) }
        let rows = [labelled("All round:", round)] + zip(sides, lines).map { labelled($0, $1) }
        Sheet("Borders", on: window, [picture] + rows).run {
            _ = (one, all)
            guard $0 == 1 else { return }
            let changed = zip(lines, now).map { chosen($0) == $1 ? .unchanged : chosen($0) }
            controller.act { $0.setBorders(changed) }
        }
    }

    private static func labelled(_ label: String, _ view: NSView, _ width: Double = 160) -> NSStackView {
        view.setAccessibilityLabel(label.said.withoutColon)
        return NSStackView(views: [RowLabel(label, least: width + (Look.isClassic ? 10 : 0)), view])
    }

    /// Format ▸ Insert Horizontal Line…: its Line and Fill pop-ups, and how it will look.
    static func line(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let picture = { (line: Int, fill: Int, across: Int) -> NSImage in
            guard let (pixels, width, height) = Session.picture(ofLine: line, fill: fill, across: across),
                let image = CGImage.of(pixels, width: width, height: height)
            else { return NSImage(size: NSSize(width: across, height: 1)) }
            return NSImage(cgImage: image, size: NSSize(width: width, height: height))
        }
        let popup = { (count: Int, chosen: Int, look: (Int) -> NSImage) -> NSPopUpButton in
            let popup = Look.popUp()
            popup.menu?.items = (0..<count).map { n in
                let item = NSMenuItem(title: "\(n + 1)", action: nil, keyEquivalent: "")
                item.image = look(n)
                return item
            }
            popup.selectItem(at: chosen)
            popup.widthAnchor.constraint(equalToConstant: 200).isActive = true
            return popup
        }
        let last = controller.session.lastLine
        let lines = popup(Session.lines, last.line) { picture($0, 0, 110) }
        let fills = popup(Session.fills, last.fill) { picture(8, $0, 110) }
        let view = NSImageView()
        view.widthAnchor.constraint(equalToConstant: 300).isActive = true
        view.heightAnchor.constraint(equalToConstant: 30).isActive = true
        view.setAccessibilityLabel("The line as it will look".said)
        let show = { view.image = picture(lines.indexOfSelectedItem, fills.indexOfSelectedItem, 290) }
        show()
        let watcher = ActionWatcher(show)
        for popup in [lines, fills] { (popup.target, popup.action) = (watcher, #selector(ActionWatcher.fire)) }
        let sheet = Sheet("Insert Horizontal Line", on: window, [labelled("Line:", lines, 60), labelled("Fill:", fills, 60), view])
        sheet.run {
            _ = watcher
            guard $0 == 1 else { return }
            controller.act { $0.insertLine(lines.indexOfSelectedItem, fill: fills.indexOfSelectedItem) }
        }
    }

    /// File ▸ WriteThen Preferences…: the settings of WriteNow's that still have a use.
    /// On the window of a document, or by themselves if none is there.
    static func preferences(_ controller: DocumentWindowController?) {
        let window = controller?.window
        let now = Kept.preferences
        let marks = choices(["Curly: “ ”", "Straight: \" \""])
        let increments = choices(["Inches", "Centimeters"])
        marks.selectItem(at: now.straightQuotes ? 1 : 0)
        increments.selectItem(at: now.centimetres ? 1 : 0)
        let pointer = choices(["Thin", "Thick"])
        pointer.selectItem(at: Kept.thickPointer ? 1 : 0)
        let looks = choices(["Modern", "Classic"])
        looks.selectItem(at: Kept.classic ? 1 : 0)
        let languages = Language.all
        let language = choices(["As the computer has it"] + languages.map(\.name))
        let spoken = Kept.language.flatMap { code in languages.firstIndex { $0.code == code } }.map { $0 + 1 } ?? 0
        language.selectItem(at: spoken)
        let keeps = check("Keep changes by hand when a style is edited", !now.dropsChanges)
        let fonts = check("Actual fonts in the Font menu", Kept.actualFonts)
        let updates = check("Look for a new version once a day", Updates.shared.isOn)
        let rows: [NSView] = [
            labelled("Language:", language), labelled("Quotation marks:", marks), labelled("Ruler increments:", increments),
            labelled("Look & Feel:", looks), labelled("Text pointer:", pointer), keeps, fonts, updates,
        ]
        let sheet = Sheet("WriteThen Preferences", on: window, rows)
        let take = { (answer: Int) in
            guard answer == 1 else { return }
            Kept.thickPointer = pointer.indexOfSelectedItem == 1
            Kept.actualFonts = fonts.state == .on
            Updates.shared.isOn = updates.state == .on
            Kept.preferences = Preferences(
                straightQuotes: marks.indexOfSelectedItem == 1, centimetres: increments.indexOfSelectedItem == 1,
                dropsChanges: keeps.state == .off)
            // After the sheet: it changes the window that the sheet is on.
            RunLoop.main.perform {
                Kept.classic = looks.indexOfSelectedItem == 1
                let chosen = language.indexOfSelectedItem
                if chosen != spoken { Kept.language = chosen == 0 ? nil : languages[chosen - 1].code }
            }
        }
        if window == nil { take(sheet.runModal()) } else { sheet.run(take) }
    }

    // MARK: Page Setup

    private static let papers: [(name: String, width: Double, height: Double)] = [
        ("US Letter", 612, 792), ("US Legal", 612, 1008), ("A4", 595, 842), ("B5", 499, 708),
    ]

    private static func check(_ title: String, _ on: Bool) -> NSButton {
        let box = Look.checkBox(title)
        box.state = on ? .on : .off
        return box
    }

    /// The number of a field, in the language's form. A comma and a point that are typed are both the decimal sign, and
    /// what is no number, or not within `range`, is refused.
    fileprivate final class Numbers: NumberFormatter, @unchecked Sendable {
        private let range: ClosedRange<Double>

        init(_ range: ClosedRange<Double>, decimals: Int = 2) {
            self.range = range
            super.init()
            locale = Language.locale
            numberStyle = .decimal
            usesGroupingSeparator = false
            (minimumFractionDigits, maximumFractionDigits) = (0, decimals)
        }

        required init?(coder: NSCoder) { fatalError("made in code") }

        override func getObjectValue(
            _ value: AutoreleasingUnsafeMutablePointer<AnyObject?>?, for text: String,
            errorDescription: AutoreleasingUnsafeMutablePointer<NSString?>?
        ) -> Bool {
            guard !text.isEmpty else { return super.getObjectValue(value, for: text, errorDescription: errorDescription) }
            guard let number = Double(typed: text), range.contains(number),
                maximumFractionDigits > 0 || number == number.rounded()
            else { return false }
            value?.pointee = number as NSNumber
            return true
        }
    }

    /// A length in the ruler's unit, `unit` points long. One left as it was stays exact.
    private final class Length {
        let field = Look.field()
        private let (before, unit): (Double, Double)
        private let shown: String

        init(_ points: Double, _ unit: Double) {
            (before, self.unit) = (points, unit)
            field.formatter = Numbers(0...50)
            field.doubleValue = points / unit
            field.alignment = .right
            field.widthAnchor.constraint(equalToConstant: 60).isActive = true
            shown = field.stringValue
        }

        var points: Double { field.stringValue == shown ? before : ((Double(typed: field.stringValue) ?? 0) * unit).rounded() }
    }

    /// Format ▸ Space Between Paragraphs…: what the selected paragraphs have in common. What differs between them is
    /// empty, and stays as it is with each unless it is filled in. So does that there is none between those of one
    /// style, which a file can bring along.
    static func paragraphSpace(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let now = controller.session.paragraphSpace
        let field = { (points: Double?) -> NSTextField in
            let field = Look.field()
            field.formatter = Numbers(0...1584)
            if let points { field.doubleValue = points }
            field.alignment = .right
            field.widthAnchor.constraint(equalToConstant: 60).isActive = true
            return field
        }
        let (above, below) = (field(now.above), field(now.below))
        let rows = [labelled("Above, in points:", above), labelled("Below, in points:", below)]
        Sheet("Space Between Paragraphs", on: window, rows).run(focus: above) {
            guard $0 == 1 else { return }
            let new = { (field: NSTextField, before: Double?) -> Double? in
                Double(typed: field.stringValue).flatMap { $0 == before ? nil : $0 }
            }
            let space = ParagraphSpace(above: new(above, now.above), below: new(below, now.below), none: nil)
            controller.act { $0.setParagraphSpace(space) }
        }
    }

    /// File ▸ Page Setup…
    static func pageSetup(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let now = controller.session.pageSetup
        // Ruler Reduction makes the unit longer or shorter here too, as in WriteNow (spec/dialogs.md).
        let centimetres = Kept.preferences.centimetres
        let unit = centimetres ? "cm" : "in."
        let length = { Length($0, controller.format.ruler.number) }
        let upright = [now.paperWidth, now.paperHeight].sorted()
        var papers = Self.papers
        if !papers.contains(where: { $0.width == upright[0] && $0.height == upright[1] }) {
            let size = upright.map { String(format: "%.2f", centimetres ? $0 / 72 * 2.54 : $0 / 72) }
            papers.append(("\(size[0]) × \(size[1]) \(unit)".said(as: "paper"), upright[0], upright[1]))
        }
        let paper = choices(papers.map(\.name))
        paper.selectItem(at: papers.firstIndex { $0.width == upright[0] && $0.height == upright[1] } ?? 0)
        let landscape = check("Landscape", now.paperWidth > now.paperHeight)
        let scale = field("Reduce or enlarge, %:", now.scale, 25...400)
        let columns = field("Number of columns:", now.columns, 1...10)
        let wrap = field("Page wrap factor, pts.:", Int(now.wrap), 6...64)
        let fractional = check("Fractional Widths", now.fractional)
        let ruler = field("Ruler reduction, %:", now.ruler, 25...400)
        let firstPage = field("Starting page number:", now.firstPage, 0...65535)
        let autoNotes = check("Auto-Number Footnotes", now.autoNotes)
        let firstNote = field("Starting number:", now.firstNote, 1...65535)
        let (left, right) = (length(now.bindingLeft), length(now.bindingRight))
        let alternate = check("Alternate", now.alternate)
        let bands = check("Set Header/Footer Height", now.fixedBands)
        let (header, footer) = (length(now.header), length(now.footer))
        let dim = {
            for band in [header, footer] { band.field.isEnabled = bands.state == .on }
            firstNote.field.isEnabled = autoNotes.state == .on
        }
        dim()
        let watcher = ActionWatcher(dim)
        for box in [bands, autoNotes] { (box.target, box.action) = (watcher, #selector(ActionWatcher.fire)) }
        let grid = NSGridView(views: [
            [labelled("Paper:", paper), columns.row], [landscape, wrap.row], [scale.row, fractional],
            [firstPage.row, labelled("Binding margin left, \(unit):", left.field)],
            [autoNotes, labelled("Right, \(unit):", right.field)], [firstNote.row, alternate],
            [bands, labelled("Header, \(unit):", header.field)], [ruler.row, labelled("Footer, \(unit):", footer.field)],
        ])
        grid.columnSpacing = 24
        for column in 0..<2 { grid.column(at: column).xPlacement = .leading }
        Sheet("Page Setup", on: window, [grid]).run {
            _ = watcher
            guard $0 == 1 else { return }
            let sheet = papers[max(0, paper.indexOfSelectedItem)]
            let across = landscape.state == .on
            var setup = now
            (setup.paperWidth, setup.paperHeight) = across ? (sheet.height, sheet.width) : (sheet.width, sheet.height)
            (setup.header, setup.footer) = (header.points, footer.points)
            (setup.bindingLeft, setup.bindingRight) = (left.points, right.points)
            (setup.scale, setup.columns) = (scale.field.integerValue, columns.field.integerValue)
            setup.ruler = ruler.field.integerValue
            if wrap.field.integerValue != Int(now.wrap) { setup.wrap = Double(wrap.field.integerValue) }
            (setup.firstPage, setup.firstNote) = (firstPage.field.integerValue, firstNote.field.integerValue)
            (setup.autoNotes, setup.fixedBands) = (autoNotes.state == .on, bands.state == .on)
            (setup.alternate, setup.fractional) = (alternate.state == .on, fractional.state == .on)
            take(setup, instead: now, controller)
        }
    }

    /// WriteNow asks first when the wrap factor changes.
    private static func take(_ setup: PageSetup, instead now: PageSetup, _ controller: DocumentWindowController) {
        let set = {
            var taken = false
            controller.act { taken = $0.setPageSetup(setup) }
            if !taken { tell("The page cannot be set up that way.", controller) }
        }
        guard setup.wrap != now.wrap, let window = controller.window else { return set() }
        Question.ask("Are you sure you want to change the page wrap factor?", ["OK", "Cancel"], on: window) {
            if $0 == 0 { set() }
        }
    }

    private static func tell(_ message: String, _ controller: DocumentWindowController) {
        if let window = controller.window { Question.ask(message, on: window) }
    }

    /// Custom ▸ Import Styles…
    static func importStyles(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let panel = NSOpenPanel()
        panel.prompt = "Import".said
        panel.beginSheetModal(for: window) {
            guard $0 == .OK, let url = panel.url else { return }
            do {
                let data = try Data(contentsOf: url)
                var done = false
                controller.act { done = $0.importStyles(from: data) }
                if done { return }
                _ = try TextFile.text(data, of: url.shownName, for: .other)
                tell("“\(url.shownName)” has text alone, and no styles.", controller)
            } catch {
                // After the panel: the alert is a sheet too.
                RunLoop.main.perform { controller.presentError(error) }
            }
        }
    }
}

/// The forms of a date or time for Insert Date/Time…: those of the system's language and region as text, and WriteNow's
/// one of each as a marker. The one that was chosen last is the first of its kind.
final class DateChoice: NSStackView {
    private static let kept = "DateForm"
    private struct Form { let name, text: String }
    private let forms: [Form]
    private var buttons: [NSButton] = []

    init(_ session: Session, now: Date = Date()) {
        // One clock for both kinds.
        session.setClock(now)
        // The language that WriteThen speaks, as it is written here.
        let words = Locale.current.language.languageCode?.identifier == Language.code
            ? Locale.current : Locale(identifier: "\(Language.code)_\(Kept.region)")
        func form(_ template: String, _ locale: Locale) -> String {
            let form = DateFormatter()
            form.locale = locale
            form.setLocalizedDateFormatFromTemplate(template)
            return form.string(from: now)
        }
        // As many read English who live elsewhere, a date in numbers is then the region's own: 24-12-2026 in the
        // Netherlands.
        let numbers = Language.code != "en" ? words
            : Locale(identifier: Locale.Language(identifier: "und-\(Kept.region)").maximalIdentifier)
        let texts = [
            Form(name: "long", text: form("dMMMMy", words)), Form(name: "weekday", text: form("EEEEdMMMMy", words)),
            Form(name: "numbers", text: form("dMy", numbers)), Form(name: "time", text: form("jmm", words)),
        ]
        let markers = [
            Form(name: "marker-date", text: session.dateText(time: false)),
            Form(name: "marker-time", text: session.dateText(time: true)),
        ]
        // An older WriteThen may have kept one that is not here.
        let kept = UserDefaults.standard.string(forKey: Self.kept)
        let last = (texts + markers).first { $0.name == kept }?.name ?? "long"
        let groups = [texts, markers].map { group in group.filter { $0.name == last } + group.filter { $0.name != last } }
        forms = groups.flatMap { $0 }
        super.init(frame: .zero)
        (orientation, alignment, spacing) = (.vertical, .leading, 6)
        let names = ["As text, which stays as it is:", "As a marker, which always shows the present date or time:"]
        for (name, group) in zip(names, groups) {
            addArrangedSubview(Look.label(name))
            for form in group {
                let button = Look.radioButton(form.text, self, #selector(pressed))
                button.state = form.name == last ? .on : .off
                buttons.append(button)
                addArrangedSubview(button)
            }
            if let end = arrangedSubviews.last { setCustomSpacing(14, after: end) }
        }
    }

    required init?(coder: NSCoder) { nil }

    // Two groups with a text between them: the system would let one be chosen in each.
    @objc private func pressed(_ sender: NSButton) { buttons.forEach { $0.state = $0 === sender ? .on : .off } }

    func insert(in session: Session) {
        guard let n = buttons.firstIndex(where: { $0.state == .on }) else { return }
        switch forms[n].name {
        case "marker-date": session.insertDate(time: false, updating: true)
        case "marker-time": session.insertDate(time: true, updating: true)
        default: session.insert(dated: forms[n].text)
        }
        UserDefaults.standard.set(forms[n].name, forKey: Self.kept)
    }
}

/// Calls a function when a control is used.
final class ActionWatcher: NSObject {
    private let action: () -> Void
    init(_ action: @escaping () -> Void) { self.action = action }
    @objc func fire(_ sender: Any?) { action() }
}

extension CGImage {
    /// The core's pixels, RGBA from the top, as an image.
    static func of(_ pixels: Data, width: Int, height: Int) -> CGImage? {
        guard width > 0, height > 0, let provider = CGDataProvider(data: pixels as CFData) else { return nil }
        return CGImage(
            width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: 4 * width,
            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.last.rawValue),
            provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }

    /// An image as the core's pixels, 2000 at most either way.
    var pixels: RichText.Pixels {
        let kept = min(1, 2000 / Double(max(width, height)))
        let (across, down) = (max(1, Int(Double(width) * kept)), max(1, Int(Double(height) * kept)))
        var pixels = Data(count: 4 * across * down)
        pixels.withUnsafeMutableBytes {
            let context = CGContext(
                data: $0.baseAddress, width: across, height: down, bitsPerComponent: 8, bytesPerRow: 4 * across,
                space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            // The core's pictures lie on white paper.
            context?.setFillColor(CGColor(gray: 1, alpha: 1))
            context?.fill(CGRect(x: 0, y: 0, width: across, height: down))
            context?.draw(self, in: CGRect(x: 0, y: 0, width: across, height: down))
        }
        return (pixels, across, down)
    }
}

/// The eight table formats, each a small picture of a table of three by three.
final class TableFormats: KeyView {
    private(set) var chosen = 1 {
        didSet {
            needsDisplay = true
            noteFocusRingMaskChanged()
            NSAccessibility.post(element: spots[chosen - 1], notification: .focusedUIElementChanged)
        }
    }
    private lazy var spots = (1...8).map { format in
        Spot(
            .radioButton, "Format \(format)", in: self, at: { [weak self] in self?.place(format) ?? .zero },
            isOn: { [weak self] in self?.chosen == format }, press: { [weak self] in self?.chosen = format })
    }
    private static let cell = NSSize(width: 64, height: 46)

    init() {
        super.init(frame: .zero)
        setAccessibilityElement(true)
        setAccessibilityRole(.radioGroup)
        setAccessibilityLabel("Format".said)
        widthAnchor.constraint(equalToConstant: 4 * 72 - 8).isActive = true
        heightAnchor.constraint(equalToConstant: 2 * 54 - 8).isActive = true
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var ring: NSRect { Look.isClassic ? place(chosen).insetBy(dx: 3, dy: 3) : place(chosen) }
    override func accessibilityChildren() -> [Any]? { spots }
    override var accessibilityFocusedUIElement: Any? { spots[chosen - 1] }

    /// The arrows choose the one beside it, as they do with radio buttons.
    override func keyDown(with event: NSEvent) {
        let ways: [NSEvent.SpecialKey: Int] = [.leftArrow: -1, .rightArrow: 1, .upArrow: -4, .downArrow: 4]
        guard let way = event.specialKey.flatMap({ ways[$0] }) else { return super.keyDown(with: event) }
        if (1...8).contains(chosen + way) { chosen += way }
    }

    private func place(_ format: Int) -> NSRect {
        let (column, row) = ((format - 1) % 4, (format - 1) / 4)
        return NSRect(origin: NSPoint(x: Double(column) * 72, y: Double(row) * 54), size: Self.cell)
    }

    override func draw(_ dirty: NSRect) {
        for format in 1...8 {
            let frame = place(format)
            NSColor.white.setFill()
            frame.fill()
            if format == chosen {
                Look.now.accent.setStroke()
                let border = NSBezierPath(rect: frame.insetBy(dx: 1, dy: 1))
                border.lineWidth = 2
                border.stroke()
            }
            drawTable(format, in: frame.insetBy(dx: 5, dy: 4))
        }
        drawRing()
    }

    /// 1 all lines; 2 and 3 the first column's or row's cells in lines; 4 none; 5 and 7 a
    /// heading over the columns; 6 and 8 the same in black, 8 the first column too.
    private func drawTable(_ format: Int, in frame: NSRect) {
        let (heading, dark) = (format >= 5, format == 6 || format == 8)
        let (width, height) = (frame.width / 3, frame.height / 3)
        for row in 0..<3 {
            for column in 0..<3 where !(heading && row == 0 && column > 0) {
                let cell = NSRect(
                    x: frame.minX + Double(column) * width, y: frame.minY + Double(row) * height,
                    width: heading && row == 0 ? frame.width : width, height: height)
                if dark && (row == 0 || (format == 8 && column == 0)) {
                    NSColor.black.setFill()
                    cell.fill()
                }
                let lined =
                    format == 1 || heading || (format == 2 && column == 0) || (format == 3 && row == 0)
                let border = NSBezierPath(rect: cell)
                border.lineWidth = lined ? 1 : 0.5
                if !lined { border.setLineDash([1, 2], count: 2, phase: 0) }
                (lined ? NSColor.black : NSColor.gray).setStroke()
                border.stroke()
            }
        }
    }

    override func mouseDown(with event: NSEvent) {
        let p = convert(event.locationInWindow, from: nil)
        if let format = (1...8).first(where: { place($0).contains(p) }) { chosen = format }
    }
}

/// The chosen cells with the lines that they would get: one cell, or four for several.
final class CellsPicture: NSView {
    /// As the Borders dialog has them; those that stay as they are and differ are grey.
    var styles: [Session.Border] = [] { didSet { needsDisplay = true } }
    private let several: Bool

    init(_ several: Bool) {
        self.several = several
        super.init(frame: .zero)
        widthAnchor.constraint(equalToConstant: 198).isActive = true
        heightAnchor.constraint(equalToConstant: 132).isActive = true
        setAccessibilityElement(false)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }

    override func draw(_ dirty: NSRect) {
        let frame = bounds.insetBy(dx: 9, dy: 9)
        NSColor.white.setFill()
        frame.fill()
        // Some words in each.
        NSColor(white: 0.8, alpha: 1).setFill()
        let corners: [(CGFloat, CGFloat)] = several ? [(0, 0), (0.5, 0), (0, 0.5), (0.5, 0.5)] : [(0, 0)]
        let words: [(CGFloat, CGFloat)] = [(13, 63), (25, 63), (37, 39)]
        for (across, along) in corners {
            for (down, width) in words {
                let left = frame.minX + across * frame.width + 12
                let top = frame.minY + along * frame.height + down
                NSRect(x: left, y: top, width: width, height: 5).fill()
            }
        }
        let ends = [
            (frame.minX, frame.minY, frame.maxX, frame.minY), (frame.maxX, frame.minY, frame.maxX, frame.maxY),
            (frame.minX, frame.maxY, frame.maxX, frame.maxY), (frame.minX, frame.minY, frame.minX, frame.maxY),
            (frame.minX, frame.midY, frame.maxX, frame.midY), (frame.midX, frame.minY, frame.midX, frame.maxY),
        ]
        for ((x, y, toX, toY), style) in zip(ends, styles) {
            let line = { (width: CGFloat, aside: CGFloat, dashed: Bool) in
                let level = y == toY
                let path = NSBezierPath()
                path.move(to: NSPoint(x: x + (level ? 0 : aside), y: y + (level ? aside : 0)))
                path.line(to: NSPoint(x: toX + (level ? 0 : aside), y: toY + (level ? aside : 0)))
                path.lineWidth = width
                if dashed { path.setLineDash([2, 2], count: 2, phase: 0) }
                path.stroke()
            }
            (style == .unchanged ? NSColor(white: 0.65, alpha: 1) : .black).setStroke()
            switch style {
            case .none: break
            case .hairline: line(0.5, 0, false)
            case .single, .unchanged: line(2, 0, false)
            case .thick: line(6, 0, false)
            case .dotted: line(2, 0, true)
            case .double:
                line(2, -2.5, false)
                line(2, 2.5, false)
            }
        }
    }
}

/// The Color palette: the present colour is framed, and shows below with its name, or the one under the
/// pointer does (PC1), or the one that the arrows have come to.
final class Swatches: KeyView {
    var choose: ((Colour) -> Void)?
    private let palette: Palette
    private var over: Int? { didSet { if over != oldValue { needsDisplay = true } } }
    /// Where the keyboard is.
    private lazy var at = palette.colors.firstIndex { $0.color == palette.now.color } ?? 0 {
        didSet {
            over = nil
            needsDisplay = true
            noteFocusRingMaskChanged()
            NSAccessibility.post(element: spots[at], notification: .focusedUIElementChanged)
        }
    }
    /// Whether the arrows have been used.
    private var moved = false
    private lazy var spots = palette.colors.indices.map { n in
        Spot(
            .radioButton, palette.colors[n].name, in: self, at: { [weak self] in self?.place(n) ?? .zero },
            isOn: { [weak self] in self.map { $0.palette.colors[n].color == $0.palette.now.color } },
            press: { [weak self] in self?.take(n) })
    }
    private static let side = 20.0
    private static let width = side * Double(Palette.columns)
    private var rows: Double { (Double(palette.colors.count) / Double(Palette.columns)).rounded(.up) }

    init(_ palette: Palette) {
        self.palette = palette
        super.init(frame: .zero)
        setAccessibilityElement(true)
        setAccessibilityRole(.radioGroup)
        setAccessibilityLabel("Colors".said)
        widthAnchor.constraint(equalToConstant: Self.width).isActive = true
        heightAnchor.constraint(equalToConstant: Self.side * rows + 62).isActive = true
        addTrackingArea(
            NSTrackingArea(rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .activeAlways, .inVisibleRect], owner: self))
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var ring: NSRect { place(at) }
    override func accessibilityChildren() -> [Any]? { spots }
    override var accessibilityFocusedUIElement: Any? { spots[at] }

    override func keyDown(with event: NSEvent) {
        let ways: [NSEvent.SpecialKey: Int] = [
            .leftArrow: -1, .rightArrow: 1, .upArrow: -Palette.columns, .downArrow: Palette.columns,
        ]
        if let way = event.specialKey.flatMap({ ways[$0] }) {
            moved = true
            if palette.colors.indices.contains(at + way) { at += way }
        } else if event.presses, moved || event.characters == " " {
            take(at)
        } else {
            // Return is Cancel's as long as no colour has been looked for.
            super.keyDown(with: event)
        }
    }

    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        guard moved, event.presses, window?.firstResponder === self else { return super.performKeyEquivalent(with: event) }
        take(at)
        return true
    }

    private func take(_ n: Int) { choose?(palette.colors[n].color) }

    /// The colour shown below the others.
    var told: Palette.Entry { (over ?? (moved ? at : nil)).map { palette.colors[$0] } ?? palette.now }

    func place(_ n: Int) -> CGRect {
        let (row, column) = n.quotientAndRemainder(dividingBy: Palette.columns)
        return CGRect(x: Double(column) * Self.side, y: Double(row) * Self.side, width: Self.side - 1, height: Self.side - 1)
    }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        let look = Look.now
        Look.begin()
        let fill = { (colour: Colour, place: CGRect) in
            context.setFillColor(colour.cg)
            context.fill(place)
            context.setStrokeColor(look.swatch)
            context.stroke(place.insetBy(dx: 0.5, dy: 0.5), width: 1)
        }
        for (n, entry) in palette.colors.enumerated() {
            fill(entry.color, place(n))
            guard entry.color == palette.now.color else { continue }
            // Classic's lines are whole dots.
            let half = Look.isClassic ? 0.5 : 0
            context.setStrokeColor(.white)
            context.stroke(place(n).insetBy(dx: 3 + half, dy: 3 + half), width: 1)
            context.setStrokeColor(look.accent.cgColor)
            context.stroke(place(n).insetBy(dx: 1 + half, dy: 1 + half), width: 3)
        }
        if Look.isClassic, Look.hasKeys(self) {
            // White under the dots, for the dark colours.
            context.setStrokeColor(.white)
            context.stroke(ring.insetBy(dx: 5.5, dy: 5.5), width: 1)
            Classic.dottedBox(ring.insetBy(dx: 5, dy: 5), in: context)
        }
        let top = Self.side * rows + 8
        fill(told.color, CGRect(x: Self.width / 4, y: top, width: Self.width / 2, height: 34))
        let name = NSAttributedString(
            string: told.name,
            attributes: [.font: look.smallFont, .foregroundColor: look.ink])
        name.draw(at: NSPoint(x: (Self.width - name.size().width) / 2, y: top + 38))
    }

    /// The pointer is at a place, or gone.
    func point(at p: NSPoint?) {
        over = p.flatMap { p in palette.colors.indices.first { place($0).contains(p) } }
    }

    override func mouseMoved(with event: NSEvent) { point(at: convert(event.locationInWindow, from: nil)) }
    override func mouseExited(with event: NSEvent) { point(at: nil) }

    override func mouseDown(with event: NSEvent) {
        point(at: convert(event.locationInWindow, from: nil))
        if let over { take(over) }
    }
}

/// The records to merge: All, or From … To …, either of which may be left empty.
final class MergeRange: NSStackView, NSTextFieldDelegate {
    private let all = Look.radioButton("All")
    private let some = Look.radioButton("From")
    private let from = Look.field()
    private let to = Look.field()

    init() {
        super.init(frame: .zero)
        for button in [all, some] { (button.target, button.action) = (self, #selector(press)) }
        all.state = .on
        let format = Dialogs.Numbers(1...65535, decimals: 0)
        for (field, name) in [(from, "From"), (to, "To")] {
            field.formatter = format
            field.delegate = self
            field.alignment = .right
            field.widthAnchor.constraint(equalToConstant: 60).isActive = true
            field.setAccessibilityLabel(name.said)
        }
        setAccessibilityElement(true)
        setAccessibilityRole(.radioGroup)
        setAccessibilityLabel("Range of records to merge".said)
        let row = NSStackView(views: [some, from, Look.label("To"), to])
        orientation = .vertical
        alignment = .leading
        for view in [
            Look.label("Range of records to merge:"), all, row,
            Look.label("Send merged documents to:"),
        ] { addView(view, in: .top) }
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    @objc private func press(_ sender: NSButton) { choose(sender === some) }

    private func choose(_ range: Bool) { (all.state, some.state) = range ? (.off, .on) : (.on, .off) }

    /// Typing a number chooses the range.
    func controlTextDidChange(_ notification: Notification) { choose(true) }

    var chosen: (from: Int?, to: Int?) {
        let number = { (field: NSTextField) in field.stringValue.isEmpty ? nil : field.integerValue }
        return some.state == .on ? (number(from), number(to)) : (nil, nil)
    }

    /// For the self-test: as if typed.
    func fill(from first: Int, to last: Int) {
        (from.integerValue, to.integerValue) = (first, last)
        choose(true)
    }
}
