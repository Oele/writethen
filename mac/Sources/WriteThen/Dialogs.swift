import AppKit
import Core

/// A dialog on a document's window: some rows of controls over Cancel and OK.
final class Sheet {
    private let panel = NSPanel(contentRect: .zero, styleMask: [.titled], backing: .buffered, defer: true)
    private let window: NSWindow

    init(_ title: String, on window: NSWindow, _ rows: [NSView], buttons: [String] = ["Cancel", "OK"]) {
        self.window = window
        let heading = NSTextField(labelWithString: title)
        heading.font = .boldSystemFont(ofSize: NSFont.systemFontSize)
        let row = NSStackView()
        row.addView(NSView(), in: .leading)
        for (n, name) in buttons.enumerated() {
            let button = NSButton(title: name, target: self, action: #selector(press))
            button.tag = n
            if n == buttons.count - 1 { button.keyEquivalent = "\r" } else if name == "Cancel" { button.keyEquivalent = "\u{1b}" }
            row.addView(button, in: .trailing)
        }
        let stack = NSStackView(views: [heading] + rows + [row])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 12
        stack.edgeInsets = NSEdgeInsets(top: 20, left: 20, bottom: 20, right: 20)
        row.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -40).isActive = true
        stack.widthAnchor.constraint(greaterThanOrEqualToConstant: 280).isActive = true
        panel.contentView = stack
        panel.setContentSize(stack.fittingSize)
    }

    /// Shows it; `then` gets the number of the button pressed, 0 for the first.
    func run(focus: NSView? = nil, _ then: @escaping (Int) -> Void) {
        if let focus { panel.initialFirstResponder = focus }
        // It keeps itself until it closes.
        window.beginSheet(panel) { [self] answer in
            _ = self
            then(answer.rawValue)
        }
    }

    @objc private func press(_ sender: NSButton) { close(with: sender.tag) }

    func close(with answer: Int) {
        guard panel.makeFirstResponder(nil) else { return NSSound.beep() }
        window.endSheet(panel, returnCode: NSApplication.ModalResponse(answer))
    }
}

enum Dialogs {
    /// A whole number in a field, with what it is before it.
    private static func field(_ label: String, _ value: Int, _ range: ClosedRange<Int>) -> (row: NSView, field: NSTextField) {
        let field = NSTextField(string: "")
        let format = NumberFormatter()
        format.allowsFloats = false
        (format.minimum, format.maximum) = (range.lowerBound as NSNumber, range.upperBound as NSNumber)
        field.formatter = format
        field.integerValue = value
        field.alignment = .right
        field.widthAnchor.constraint(equalToConstant: 60).isActive = true
        let name = NSTextField(labelWithString: label)
        name.widthAnchor.constraint(equalToConstant: 110).isActive = true
        name.alignment = .right
        field.setAccessibilityLabel(label)
        return (NSStackView(views: [name, field]), field)
    }

    private static func choices(_ names: [String]) -> NSPopUpButton {
        let choice = NSPopUpButton(frame: .zero, pullsDown: false)
        choice.addItems(withTitles: names)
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

    static func size(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let points = field("Points:", controller.format.size, 1...500)
        Sheet("Size", on: window, [points.row]).run(focus: points.field) {
            if $0 == 1 { controller.act { $0.setSize(points.field.integerValue) } }
        }
    }

    static func date(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let (what, how) = (choices(["Date", "Time"]), choices(["Fixed Text", "Updating Marker"]))
        Sheet("Insert Date/Time", on: window, [what, how]).run {
            guard $0 == 1 else { return }
            controller.act { $0.insertDate(time: what.indexOfSelectedItem == 1, updating: how.indexOfSelectedItem == 1) }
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
            ("Characters per word:", count.characters_per_word), ("Words per paragraph:", count.words_per_paragraph),
        ]
        let grid = NSGridView(views: rows.map { [NSTextField(labelWithString: $0.0), NSTextField(labelWithString: $0.1)] })
        grid.column(at: 0).xPlacement = .trailing
        grid.column(at: 1).xPlacement = .trailing
        Sheet(count.entire ? "In the entire document" : "In the selected text", on: window, [grid], buttons: ["OK"])
            .run { _ in }
    }

    /// Style ▸ Color…: WriteNow's palette (spec/menus.md).
    static func colour(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let palette = Palette()
        let sheet = Sheet("Color", on: window, [palette], buttons: ["Cancel"])
        palette.choose = { colour in
            sheet.close(with: 0)
            controller.act { $0.setColour(colour) }
        }
        sheet.run { _ in }
    }
}

/// The eight table formats, each a small picture of a table of three by three.
final class TableFormats: NSView {
    private(set) var chosen = 1
    private static let cell = NSSize(width: 64, height: 46)

    init() {
        super.init(frame: .zero)
        widthAnchor.constraint(equalToConstant: 4 * 72 - 8).isActive = true
        heightAnchor.constraint(equalToConstant: 2 * 54 - 8).isActive = true
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }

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
                NSColor.controlAccentColor.setStroke()
                let border = NSBezierPath(rect: frame.insetBy(dx: 1, dy: 1))
                border.lineWidth = 2
                border.stroke()
            }
            drawTable(format, in: frame.insetBy(dx: 5, dy: 4))
        }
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
        needsDisplay = true
    }
}

final class Palette: NSView {
    var choose: ((Colour) -> Void)?
    private static let side = 18.0
    private static let columns = 16
    private static let colours: [UInt32] = [
        0x000000, 0xffffff, 0x222222, 0x555555, 0x888888, 0xbbbbbb, 0xdddddd, 0xeeeeee,
        0x440000, 0x770000, 0xaa0000, 0xff0000, 0xff3333, 0xff6666, 0xff9999, 0xffcccc,
        0x663300, 0x993300, 0xcc3300, 0xff3300, 0xff6600, 0xff6633, 0xff9966, 0xffcc99,
        0x996600, 0xcc9900, 0xffcc00, 0xffff00, 0xffff33, 0xffff66, 0xffff99, 0xffffcc,
        0x004400, 0x006600, 0x00bb00, 0x00ff00, 0x66ff66, 0x99ff66, 0x99ff99, 0xccffcc,
        0x003333, 0x336666, 0x006666, 0x009999, 0x00cccc, 0x66cccc, 0x66ffcc, 0x99ffcc,
        0x0033ff, 0x0066ff, 0x00ccff, 0x00ffff, 0x33ffff, 0x66ffff, 0x99ffff, 0xccffff,
        0x000055, 0x000077, 0x0000aa, 0x0000ff, 0x3366ff, 0x3399ff, 0x66ccff, 0x99ccff,
        0x330066, 0x660099, 0x663399, 0x9900cc, 0x9933ff, 0x9966ff, 0x9999ff, 0xccccff,
        0x660066, 0x990066, 0xcc0099, 0xff00ff, 0xff33cc, 0xff66ff, 0xff99ff, 0xffccff,
        0x550000, 0x990000, 0x663333, 0x666633, 0x996633, 0xcc9933, 0xff9900, 0xcc9966,
    ]

    init() {
        super.init(frame: .zero)
        let rows = (Self.colours.count + Self.columns - 1) / Self.columns
        widthAnchor.constraint(equalToConstant: Self.side * Double(Self.columns)).isActive = true
        heightAnchor.constraint(equalToConstant: Self.side * Double(rows)).isActive = true
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }

    private static func colour(_ hex: UInt32) -> Colour {
        let part = { (shift: UInt32) in UInt16((hex >> shift) & 0xff) * 257 }
        return Colour(red: part(16), green: part(8), blue: part(0))
    }

    override func draw(_ dirty: NSRect) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        for (n, hex) in Self.colours.enumerated() {
            let place = CGRect(
                x: Double(n % Self.columns) * Self.side, y: Double(n / Self.columns) * Self.side, width: Self.side - 1,
                height: Self.side - 1)
            context.setFillColor(Self.colour(hex).cg)
            context.fill(place)
            context.setStrokeColor(CGColor(gray: 0.6, alpha: 1))
            context.stroke(place.insetBy(dx: 0.5, dy: 0.5), width: 1)
        }
    }

    override func mouseDown(with event: NSEvent) {
        let p = convert(event.locationInWindow, from: nil)
        let n = Int(p.y / Self.side) * Self.columns + Int(p.x / Self.side)
        if bounds.contains(p), Self.colours.indices.contains(n) { choose?(Self.colour(Self.colours[n])) }
    }
}
