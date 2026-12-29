import AppKit
import Core

// Look & Feel where everyone finds it: two pop-ups in a document's title bar, and the window that asks for a look at
// the first start. The web page has the same (web/page/menus.js, web/page/looks.js).

extension Kept {
    /// Whether the user has ever chosen between the two looks.
    static var lookIsChosen: Bool {
        get { UserDefaults.standard.bool(forKey: "LookChosen") }
        set { UserDefaults.standard.set(newValue, forKey: "LookChosen") }
    }
}

/// The pop-ups at the right of the title: how large the pages show, and Modern or Classic.
final class TitlePopUps: NSTitlebarAccessoryViewController, NSMenuDelegate {
    let zoom = Look.popUp(pullsDown: true)
    let look = Look.popUp(pullsDown: true)

    init() {
        super.init(nibName: nil, bundle: nil)
        layoutAttribute = .right
        let row = NSStackView()
        row.spacing = Look.isClassic ? 6 : 2
        row.translatesAutoresizingMaskIntoConstraints = false
        for (popup, title) in [(zoom, "Zoom"), (look, "Look & Feel")] {
            Look.shrink([popup])
            popup.isBordered = Look.isClassic
            popup.toolTip = title.said
            popup.setAccessibilityLabel(title.said)
            // The first item is what the button shows; the others are made when it opens.
            popup.addItem(withTitle: "")
            popup.menu?.delegate = self
            row.addView(popup, in: .leading)
        }
        look.item(at: 0)?.title = LookChoice.looks[Look.isClassic ? 1 : 0].name.said
        tell(look)
        // AppKit takes the size it has, and puts it at the bottom of the title bar.
        view = NSView()
        view.addSubview(row)
        NSLayoutConstraint.activate([
            row.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 8),
            row.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -8),
            row.centerYAnchor.constraint(equalTo: view.centerYAnchor),
        ])
        fit()
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// So large the pages show now.
    func show(zoom now: Double) {
        let title = "\(Int((now * 100).rounded()))%"
        guard let shown = zoom.item(at: 0), shown.title != title else { return }
        shown.title = title
        tell(zoom)
        zoom.invalidateIntrinsicContentSize()
        fit()
    }

    /// VoiceOver says the title of such a button and nothing else: what it is comes behind what it shows.
    private func tell(_ popup: NSPopUpButton) {
        popup.setAccessibilityTitle([popup.item(at: 0)?.title, popup.toolTip].compactMap(\.self).joined(separator: ", "))
    }

    /// As wide as they are, and as high as a title bar.
    private func fit() {
        let title = NSWindow.frameRect(forContentRect: .zero, styleMask: .titled).height
        view.setFrameSize(NSSize(width: view.fittingSize.width, height: title))
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        guard let title = menu.items.first else { return }
        let front = view.window?.windowController as? DocumentWindowController
        menu.removeAllItems()
        menu.items = [title] + (menu === zoom.menu ? sizes(front) : LookChoice.items)
    }

    /// The present one stands among the others, also when a hand has made it.
    private func sizes(_ front: DocumentWindowController?) -> [NSMenuItem] {
        // It shows here, and PageView takes it.
        let whole = front?.session.styles.have("⌘0") == true ? "" : "0"
        let choice = { (zoom: Zoom) in
            CommandItem(
                zoom.name, modern: CommandItem.Key(sign: zoom == .percent(100) ? whole : ""),
                state: { .init(checked: $0.zoom == zoom) }
            ) { $0.choose(zoom) }
        }
        var sizes = Set(Zoom.sizes)
        if case .percent(let now)? = front?.zoom { sizes.insert(now) }
        return (sizes.sorted().map { .percent($0) } + [.fitWidth]).map(choice)
    }

    /// AppKit gives a key to one item alone, and the next window has such a pop-up too.
    func menuDidClose(_ menu: NSMenu) {
        for item in menu.items { item.keyEquivalent = "" }
    }

    func menuHasKeyEquivalent(
        _ menu: NSMenu, for event: NSEvent, target: AutoreleasingUnsafeMutablePointer<AnyObject?>,
        action: UnsafeMutablePointer<Selector?>
    ) -> Bool { false }
}

/// The window with both looks side by side.
enum LookChoice {
    /// What the application says of them: two sentences at most, as the pictures tell the rest. The page has them in
    /// web/page/looks.js.
    static let looks: [(name: String, picture: String, lines: [String])] = [
        ("Modern", "look-modern", [
            "Looks like the other programs on your Mac.",
            "Its keys and its Undo work as they do there.",
        ]),
        ("Classic", "look-classic", [
            "Looks like a program of 1990, in black and white.",
            "Its keys and its Undo are those of WriteNow.",
        ]),
    ]

    /// The pop-up's items.
    static var items: [NSMenuItem] {
        let choice = { (n: Int) in
            CommandItem(looks[n].name, state: { _ in .init(checked: Kept.classic == (n == 1)) }) { _ in
                // Not now: the pop-up goes with the look that it is in.
                RunLoop.main.perform { Kept.classic = n == 1 }
            }
        }
        return [choice(0), choice(1)]
    }

    /// Shows them. Return takes the one that is chosen, and Escape leaves it as it is.
    static func ask(on window: NSWindow) {
        let cards = LookCards(chosen: Look.isClassic ? 1 : 0)
        let sheet = Sheet("Modern or Classic?", on: window, [
            Look.words("Your documents are the same in both.", width: 720), cards,
            Look.words("You can choose again at any time, at the top right of the window.", width: 720),
        ], buttons: ["OK"])
        cards.cancel = { sheet.close(with: -1) }
        sheet.run(focus: cards) { answer in
            Kept.lookIsChosen = true
            if answer == 0 { Kept.classic = cards.chosen == 1 }
        }
        // VoiceOver begins at the button that is chosen, and does not say what is asked.
        let asked = ["Modern or Classic?", "Your documents are the same in both."].map(\.said).joined(separator: " ")
        Voice.sayAtStart(asked, in: sheet.panel)
    }

    private static var observers: [NSObjectProtocol] = []

    /// Once for everyone who has never chosen: on the document's window in front, when what was left behind by a crash
    /// has come back and nothing else is asked, on any window.
    static func start() {
        guard !Kept.lookIsChosen else { return }
        observers = [NSWindow.didUpdateNotification, NSWindow.didEndSheetNotification, Recovery.didLook].map {
            NotificationCenter.default.addObserver(forName: $0, object: nil, queue: .main) { _ in
                DispatchQueue.main.async(execute: askOnce)
            }
        }
    }

    private static func askOnce() {
        guard !observers.isEmpty, Recovery.hasLooked, NSApp.modalWindow == nil, let window = Windows.all.first,
            Windows.all.allSatisfy({ $0.attachedSheet == nil })
        else { return }
        observers.forEach(NotificationCenter.default.removeObserver)
        observers = []
        if !Kept.lookIsChosen { ask(on: window) }
    }
}

/// A picture of each look with its lines, and which one is chosen: by a click on any of it, or by the arrows.
final class LookCards: KeyView {
    private(set) var chosen: Int {
        didSet {
            show()
            noteFocusRingMaskChanged()
            NSAccessibility.post(element: buttons[chosen], notification: .focusedUIElementChanged)
        }
    }
    private(set) var buttons: [NSButton] = []
    private(set) var pictures: [NSImageView] = []
    private var cards: [NSStackView] = []
    /// For Escape.
    var cancel: () -> Void = {}

    init(chosen: Int) {
        self.chosen = chosen
        super.init(frame: .zero)
        for (n, look) in LookChoice.looks.enumerated() {
            let picture = NSImageView()
            // The one of another language has its code behind the name.
            let name = look.picture + (Language.code == "en" ? "" : "-\(Language.code)")
            picture.image = Bundle.main.url(forResource: name, withExtension: "png").flatMap { NSImage(contentsOf: $0) }
            // Two pixels to the point.
            picture.image?.size = NSSize(width: 336, height: 252)
            picture.setAccessibilityLabel("A letter in \(look.name)".said)
            let button = Look.radioButton(look.name, self, #selector(pressed))
            button.tag = n
            button.setAccessibilityHelp(look.lines.map(\.said).joined(separator: " "))
            let lines = look.lines.map { Look.words($0, width: 336) }
            let card = NSStackView(views: [ClassicFrame(picture), button] + lines)
            (card.orientation, card.alignment, card.spacing) = (.vertical, .leading, 6)
            card.edgeInsets = NSEdgeInsets(top: 10, left: 10, bottom: 10, right: 10)
            card.addGestureRecognizer(NSClickGestureRecognizer(target: self, action: #selector(clicked)))
            NSLayoutConstraint.activate([
                picture.widthAnchor.constraint(equalToConstant: 336), picture.heightAnchor.constraint(equalToConstant: 252),
                card.widthAnchor.constraint(equalToConstant: 358),
            ])
            buttons.append(button)
            pictures.append(picture)
            cards.append(card)
        }
        let row = NSStackView(views: cards)
        (row.spacing, row.alignment) = (12, .top)
        row.translatesAutoresizingMaskIntoConstraints = false
        addSubview(row)
        NSLayoutConstraint.activate([
            row.leadingAnchor.constraint(equalTo: leadingAnchor), row.trailingAnchor.constraint(equalTo: trailingAnchor),
            row.topAnchor.constraint(equalTo: topAnchor), row.bottomAnchor.constraint(equalTo: bottomAnchor),
            cards[0].heightAnchor.constraint(equalTo: cards[1].heightAnchor),
        ])
        setAccessibilityElement(true)
        setAccessibilityRole(.radioGroup)
        setAccessibilityLabel("Look & Feel".said)
        show()
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var ring: NSRect { place.insetBy(dx: Look.isClassic ? 3 : 0, dy: Look.isClassic ? 3 : 0) }
    override var accessibilityFocusedUIElement: Any? { buttons[chosen].cell }

    /// Where the chosen one is.
    private var place: NSRect { convert(cards[chosen].bounds, from: cards[chosen]) }

    private func show() {
        for button in buttons { button.state = button.tag == chosen ? .on : .off }
        needsDisplay = true
    }

    override func draw(_ dirty: NSRect) {
        Look.now.accent.setStroke()
        let wide = Look.isClassic ? 1.0 : 2.0
        let border = NSBezierPath(rect: place.insetBy(dx: wide / 2, dy: wide / 2))
        border.lineWidth = wide
        border.stroke()
        drawRing()
    }

    @objc private func pressed(_ sender: NSButton) { chosen = sender.tag }

    @objc private func clicked(_ sender: NSGestureRecognizer) {
        if let n = cards.firstIndex(where: { $0 === sender.view }) { chosen = n }
    }

    override func keyDown(with event: NSEvent) {
        switch event.specialKey {
        case .leftArrow?, .upArrow?: chosen = 0
        case .rightArrow?, .downArrow?: chosen = 1
        default:
            if event.charactersIgnoringModifiers == "\u{1b}" { cancel() } else { super.keyDown(with: event) }
        }
    }
}
