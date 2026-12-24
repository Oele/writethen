import AppKit
import Core

/// WriteThen Preferences… ▸ Look & Feel: Modern, which is macOS's own look, or Classic, black on white
/// in the manner of Mac programs of around 1990 and drawn for WriteThen (Classic.swift). The one place
/// that says what they draw with, and where the controls of either are made. A document's page is the
/// same in both, but for what is selected. The menus, and the panels to open, save and print, are
/// always macOS's own.
struct Look {
    /// Round the paper, in the window and in Print Preview.
    let desk, table: Ground
    /// The selection with the keyboard and without it; nil: it is inverted.
    let selection: (active: NSColor, inactive: NSColor)?
    /// The line round the paper.
    let edge: CGColor?
    /// The markers, and the bars of headers and footers.
    let marker, bar: CGColor
    let barFont: NSFont
    /// The ruler, and what is chosen or dragged.
    let paper, ink, numbers, accent: NSColor
    /// A page's edge and shadow in Print Preview.
    let sheet, shadow: CGColor
    /// The line round a colour of the palette.
    let swatch: CGColor
    let numberFont, smallFont: NSFont

    enum Ground {
        case plain(CGColor), dots(CGImage)

        func fill(_ place: CGRect, in context: CGContext) {
            switch self {
            case .plain(let colour):
                context.setFillColor(colour)
                context.fill(place)
            case .dots(let dots): Classic.tile(dots, over: place, in: context)
            }
        }
    }

    /// Softer than the ink, and still 4.5 to 1 on the paper: macOS's own second colour is not.
    private static let softer = NSColor(name: nil) {
        NSColor(white: $0.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? 1 : 0, alpha: 0.7)
    }

    private static let modern = Look(
        desk: .plain(.grey(0.545)), table: .plain(.grey(0.545)),
        selection: (.selectedTextBackgroundColor, .unemphasizedSelectedTextBackgroundColor), edge: nil,
        marker: CGColor(srgbRed: 0.14, green: 0.34, blue: 0.65, alpha: 1), bar: CGColor(gray: 0.86, alpha: 1),
        barFont: .systemFont(ofSize: 12), paper: .textBackgroundColor, ink: .labelColor, numbers: softer,
        accent: .controlAccentColor, sheet: CGColor(gray: 0.2, alpha: 1), shadow: CGColor(gray: 0, alpha: 0.4),
        swatch: .grey(0.5), numberFont: .systemFont(ofSize: 9),
        smallFont: .systemFont(ofSize: NSFont.smallSystemFontSize))

    private static let classic = Look(
        desk: .dots(Classic.light), table: .dots(Classic.grey), selection: nil, edge: Classic.black,
        marker: Classic.black, bar: Classic.white, barFont: Classic.font, paper: .white, ink: .black, numbers: .black,
        accent: .black, sheet: Classic.black, shadow: Classic.black, swatch: Classic.black, numberFont: Classic.numbers,
        smallFont: Classic.font)

    static var now: Look { isClassic ? classic : modern }

    /// Kept sets it, and SelfTest, for itself alone. Open windows are laid out anew.
    static var isClassic = Kept.classic {
        didSet {
            guard isClassic != oldValue else { return }
            MainMenu.shared.takeKeys()
            renew()
        }
    }

    /// Lays the open windows out anew.
    static func renew() {
        Panels.renew()
        Preview.renew()
        for window in NSDocumentController.shared.documents.flatMap(\.windowControllers) {
            (window as? DocumentWindowController)?.changeLook()
        }
    }

    /// The grey above the first page and below the last, on the screen: WriteNow has none.
    static var margin: Double { isClassic ? 0 : 20 }

    // MARK: Drawing

    /// At the start of a view's drawing: Classic's edges and letters are not smoothed.
    static func begin() {
        guard isClassic, let context = NSGraphicsContext.current?.cgContext else { return }
        context.setShouldAntialias(false)
        context.setShouldSmoothFonts(false)
    }

    /// Fills a small shape, which is made of whole dots in Classic.
    static func fill(_ shape: NSBezierPath, _ colour: NSColor) {
        guard isClassic, let context = NSGraphicsContext.current?.cgContext else {
            colour.setFill()
            return shape.fill()
        }
        Classic.stamp(shape.bounds.insetBy(dx: -1, dy: -1), in: context) { _ in
            colour.setFill()
            shape.fill()
        }
    }

    // MARK: Controls

    // Their texts are given in English, and shown in the language chosen (Core/Language.swift). What a user wrote is
    // not for these: it is put in them afterwards.

    static func button(_ title: String, _ target: AnyObject? = nil, _ action: Selector? = nil) -> NSButton {
        if isClassic { return ClassicButton(.push, title.said, target, action) }
        return KeyButton(title: title.said, target: target, action: action)
    }

    static func checkBox(_ title: String, _ target: AnyObject? = nil, _ action: Selector? = nil) -> NSButton {
        if isClassic { return ClassicButton(.check, title.said, target, action) }
        return KeyButton(checkboxWithTitle: title.said, target: target, action: action)
    }

    static func radioButton(_ title: String, _ target: AnyObject? = nil, _ action: Selector? = nil) -> NSButton {
        if isClassic { return ClassicButton(.radio, title.said, target, action) }
        return KeyButton(radioButtonWithTitle: title.said, target: target, action: action)
    }

    /// Makes controls as wide as each other: `least`, or more where a text needs it.
    static func align(_ controls: [NSControl], least: Double) {
        let widths: [Double] = controls.map { Double($0.intrinsicContentSize.width).rounded(.up) }
        let wide = max(least, widths.max() ?? 0)
        for control in controls { control.widthAnchor.constraint(equalToConstant: wide).isActive = true }
    }

    static func popUp(pullsDown: Bool = false) -> NSPopUpButton {
        if isClassic { return ClassicPopUp(frame: .zero, pullsDown: pullsDown) }
        return KeyPopUp(frame: .zero, pullsDown: pullsDown)
    }

    static func field(_ text: String = "") -> NSTextField {
        guard isClassic else { return NSTextField(string: text) }
        let field = ClassicField(frame: .zero)
        field.stringValue = text
        return field
    }

    static func label(_ text: String) -> NSTextField {
        guard isClassic else { return NSTextField(labelWithString: text.said) }
        let label = ClassicLabel(labelWithString: text.said)
        (label.font, label.textColor) = (Classic.font, .black)
        return label
    }

    /// Words of more than one line.
    static func words(_ text: String, width: Double) -> NSTextField {
        let text = text.said
        let words = isClassic ? ClassicLabel(wrappingLabelWithString: text) : NSTextField(wrappingLabelWithString: text)
        if isClassic { (words.font, words.textColor, words.isSelectable) = (Classic.font, .black, false) }
        words.preferredMaxLayoutWidth = width
        return words
    }

    /// What a dialog is about; in Classic it may be a question.
    static func heading(_ text: String) -> NSTextField {
        if isClassic { return words(text, width: 380) }
        let heading = NSTextField(labelWithString: text.said)
        heading.font = .boldSystemFont(ofSize: NSFont.systemFontSize)
        return heading
    }

    /// Buttons side by side of which one is chosen.
    static func segments(_ modern: @autoclosure () -> Segments) -> Segments {
        isClassic ? ClassicSegments(frame: .zero) : modern()
    }

    /// The picture of a button: one of macOS's symbols, or Classic's instead of it.
    static func icon(_ symbol: String, _ title: String) -> NSImage? {
        guard isClassic else { return NSImage(systemSymbolName: symbol, accessibilityDescription: title.said) }
        let image = Classic.icon(symbol)
        image?.accessibilityDescription = title.said
        return image
    }

    static func line(dotted: Bool = false) -> NSView {
        if isClassic { return ClassicLine(dotted: dotted) }
        let line = NSBox()
        line.boxType = .separator
        return line
    }

    /// A line across a view, just above `foot`.
    static func addLine(to view: NSView, at foot: NSLayoutYAxisAnchor) {
        let line = line()
        line.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(line)
        NSLayoutConstraint.activate([
            line.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            line.trailingAnchor.constraint(equalTo: view.trailingAnchor), line.bottomAnchor.constraint(equalTo: foot),
        ])
    }

    /// Controls in a bar are smaller; Classic's letters have one size.
    static func shrink(_ controls: [NSControl]) {
        guard !isClassic else { return }
        for control in controls {
            control.controlSize = .small
            control.font = now.smallFont
        }
    }

    /// The line round a list.
    static func framed(_ list: NSScrollView) -> NSView {
        scrollBars(of: list)
        list.borderType = isClassic ? .noBorder : .bezelBorder
        return isClassic ? ClassicFrame(list) : list
    }

    static func scrollBars(of view: NSScrollView) {
        guard isClassic != (view.verticalScroller is ClassicScroller) else { return }
        let across = view.hasHorizontalScroller
        (view.verticalScroller, view.horizontalScroller) =
            isClassic ? (ClassicScroller(), across ? ClassicScroller() : nil) : (NSScroller(), across ? NSScroller() : nil)
        view.scrollerStyle = isClassic ? .legacy : NSScroller.preferredScrollerStyle
    }

    /// The square where the two scroll bars of `scroll` meet, over AppKit's own; `view` holds them.
    static func addCorner(to view: NSView?, of scroll: NSScrollView) {
        guard isClassic, let view else { return }
        let corner = ClassicCorner()
        corner.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(corner)
        NSLayoutConstraint.activate([
            corner.widthAnchor.constraint(equalToConstant: ClassicScroller.wide),
            corner.heightAnchor.constraint(equalToConstant: ClassicScroller.wide),
            corner.trailingAnchor.constraint(equalTo: scroll.trailingAnchor),
            corner.bottomAnchor.constraint(equalTo: scroll.bottomAnchor),
        ])
    }

    /// Whether a view has the keyboard.
    static func hasKeys(_ view: NSView) -> Bool { view.window.map { $0.firstResponder === view && isKey($0) } ?? false }

    /// Whether what is typed goes to a window. (A variable for SelfTest.)
    static var isKey: (NSWindow) -> Bool = { $0.isKeyWindow }

    // MARK: Windows

    /// Whether a window's title bar has its lines. (A variable for SelfTest.)
    static var isInFront: (NSWindow) -> Bool = { $0.isMainWindow || $0 is NSPanel }

    /// Puts `content` in a window below its title bar. Classic draws lines behind the title and the
    /// buttons, which stay macOS's own, with all they can do.
    static func put(_ content: NSView, in window: NSWindow) {
        let (frame, title) = (window.frame, NSWindow.StyleMask.fullSizeContentView)
        if isClassic {
            (window.appearance, window.backgroundColor) = (NSAppearance(named: .aqua), .white)
            window.titlebarAppearsTransparent = true
            window.styleMask.insert(title)
            window.contentView = ClassicWindow(content)
        } else {
            if window.styleMask.contains(title) {
                (window.appearance, window.backgroundColor) = (nil, .windowBackgroundColor)
                window.titlebarAppearsTransparent = false
                window.styleMask.remove(title)
            }
            window.contentView = content
        }
        if window.frame != frame { window.setFrame(frame, display: true) }
    }

    /// Makes a window as large as its content asks, or as `size`.
    static func fit(_ window: NSWindow, to size: NSSize) {
        let title = isClassic ? window.frame.height - window.contentLayoutRect.height : 0
        window.setContentSize(NSSize(width: size.width, height: size.height + title))
    }
}

extension CGColor {
    /// A grey as the web page has it: those of `CGColor(gray:alpha:)` are of a scale that comes out lighter.
    static func grey(_ part: Double) -> CGColor { CGColor(srgbRed: part, green: part, blue: part, alpha: 1) }
}
