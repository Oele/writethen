import AppKit
import Core

/// What a menu or an item is called in English, by which the core and WriteThen know it; it shows in the language
/// chosen.
extension NSMenuItem {
    var name: String {
        get { identifier?.rawValue ?? title }
        set {
            if newValue == identifier?.rawValue { return }
            (identifier, title) = (NSUserInterfaceItemIdentifier(newValue), newValue.said)
        }
    }

    convenience init(name: String, _ action: Selector? = nil, _ key: String = "") {
        self.init(title: "", action: action, keyEquivalent: key)
        self.name = name
    }
}

extension NSMenu {
    convenience init(name: String) {
        self.init(title: name.said)
        identifier = NSUserInterfaceItemIdentifier(name)
    }

    var name: String { identifier?.rawValue ?? title }
}

/// A menu item that may have another key in each look: in Classic it is WriteNow's.
class KeyedItem: NSMenuItem {
    /// A letter or sign, with Command; `shift` and `option` with those as well.
    struct Key {
        var sign = ""
        var shift = false
        var option = false
        var held: NSEvent.ModifierFlags {
            NSEvent.ModifierFlags.command.union(shift ? .shift : []).union(option ? .option : [])
        }
    }

    private let keys: (classic: Key, modern: Key)
    var key: Key { Look.isClassic ? keys.classic : keys.modern }

    /// What is `shown` is no name of WriteThen's: a font's, or a style's.
    init(_ name: String, shown: String? = nil, _ action: Selector, _ classic: Key, modern: Key?) {
        keys = (classic, modern ?? classic)
        super.init(title: shown ?? "", action: action, keyEquivalent: "")
        if shown == nil { self.name = name }
        takeKey()
    }

    /// Has the key of the look there is now, unless that is another's.
    func takeKey(isFree: Bool = true) {
        let key = isFree ? key : Key()
        (keyEquivalent, keyEquivalentModifierMask) = (key.sign, key.held)
    }

    required init(coder: NSCoder) { fatalError("made in code") }
}

/// A menu item that does something with the front document.
final class CommandItem: KeyedItem {
    struct State {
        var enabled = true
        var checked = false
        /// In English.
        var title: String?
        /// Whether it works while a style's dialog is open, outside the menus that all do (`definesStyles`).
        var definesStyle = false
    }

    let command: (DocumentWindowController) -> Void
    private let look: (DocumentWindowController) -> State

    /// `key` is a letter or sign, with Command; `shift` with Shift as well. `modern` is its key in Modern, where that
    /// is another one. What is `shown` is no name of WriteThen's: a font's, or a style's.
    init(
        _ name: String = "", _ key: String = "", shift: Bool = false, modern: Key? = nil, shown: String? = nil,
        state: @escaping (DocumentWindowController) -> State = { _ in State() },
        command: @escaping (DocumentWindowController) -> Void
    ) {
        (self.command, look) = (command, state)
        super.init(
            name, shown: shown, #selector(DocumentWindowController.runCommand), Key(sign: key, shift: shift), modern: modern)
    }

    required init(coder: NSCoder) { fatalError("made in code") }

    func state(for controller: DocumentWindowController) -> State { look(controller) }

    /// Whether it defines the style while a style's dialog is open: the Font, Size and Style menus.
    var definesStyles: Bool {
        var top = menu
        while let above = top?.supermenu, above.supermenu != nil { top = above }
        return ["Font", "Size", "Style"].contains(top?.name)
    }
}

/// The menu bar: WriteNow's menus and keys (spec/menus.md), with the Mac's own around them. An item's
/// state need not say that it is dimmed where the core does (`Session.dimmed`).
/// In Classic Superscript has Command-H and Merge Helper Command-M, as in WriteNow, so Hide and Minimize have
/// no keys there. In Modern they have, and so has Save As…, unless a style of the document has that key.
final class MainMenu: NSObject, NSMenuDelegate {
    private(set) static var shared = MainMenu()

    /// Another menu bar in the place of this one, when the language has been changed.
    static func renew() {
        let before = shared
        shared = MainMenu()
        // AppKit has put this there when the program started, and does so once.
        if let recent = before.openRecent, let menu = recent.menu, let file = shared.bar.items[1].submenu {
            let place = menu.index(of: recent)
            menu.removeItem(recent)
            file.insertItem(recent, at: place)
        }
        NSApp.mainMenu = shared.bar
    }

    /// File ▸ Open Recent.
    var openRecent: NSMenuItem? {
        let clears = #selector(NSDocumentController.clearRecentDocuments)
        return bar.items[1].submenu?.items.first { $0.submenu?.items.contains { $0.action == clears } == true }
    }

    /// In Modern ⌘. is Superscript, but where there is something to cancel it does that, as anywhere on the Mac.
    private final class Bar: NSMenu {
        override func performKeyEquivalent(with event: NSEvent) -> Bool {
            let held = event.modifierFlags.intersection([.command, .option, .control])
            if held == .command, event.charactersIgnoringModifiers == ".", Self.canCancel { return false }
            MainMenu.shared.makeWayForStyles()
            return super.performKeyEquivalent(with: event)
        }

        /// A dialog, a panel, or a style that is being defined.
        private static var canCancel: Bool {
            let (front, key) = (DocumentWindowController.front, NSApp.keyWindow)
            if front?.styling == true || front?.window?.attachedSheet != nil || NSApp.modalWindow != nil { return true }
            return key != nil && !(key?.windowController is DocumentWindowController)
        }
    }

    let bar: NSMenu = Bar()
    private let fonts = NSMenu(name: "Font")
    private let paragraphStyles = NSMenu(name: "Paragraph Styles")
    private let characterStyles = NSMenu(name: "Character Styles")
    private let sizes = NSMenu(name: "Zoom")
    /// Modern alone has it: in Classic Undo becomes Redo itself.
    private lazy var redo = usual("Can't Redo", #selector(PageView.redo), modern: .init(sign: "z", shift: true))
    /// WriteThen's own, in Modern alone. It defines a paragraph style too, as the ruler does.
    private lazy var paragraphSpace = CommandItem(
        "Space Between Paragraphs…", state: { .init(definesStyle: $0.session.styles.dialog?.kind == .paragraph) }
    ) { Dialogs.paragraphSpace($0) }
    private lazy var aboveSpace = line
    private lazy var saveAs = usual("Save As…", #selector(NSDocument.saveAs), modern: .init(sign: "s", shift: true))
    /// These two have a second key in Modern (KeysOfToday.swift).
    private(set) lazy var pageBreak = CommandItem("Page Break", "b", shift: true) { $0.act { $0.insert(.pageBreak) } }
    private(set) lazy var checkSpelling = CommandItem(
        "Check Spelling…", "e", state: { .init(title: $0.session.spellingState.next ? "Check Next" : "Check Spelling…") }
    ) { _ in Panels.spelling.open() }

    private override init() {
        super.init()
        for menu in [application, file, edit, format, custom, fonts, size, style, view, window, help] { add(menu) }
        for menu in [fonts, paragraphStyles, characterStyles, sizes] { menu.delegate = self }
        takeKeys()
    }

    /// The look has been changed: Modern has the keys of today for a few commands, and two of its own.
    func takeKeys() {
        for item in [redo, aboveSpace, paragraphSpace] { item.isHidden = Look.isClassic }
        let items = bar.items.flatMap { $0.submenu?.items ?? [] }.compactMap { $0 as? KeyedItem }
        // An item gets no key that another one still has, hidden or not: AppKit takes it away again.
        for item in items { item.takeKey(isFree: false) }
        for item in items { item.takeKey() }
        makeWayForStyles()
    }

    /// ⇧⌘S and ⌘0 are among the keys that a style may have. The Zoom menu was filled when it was opened last, perhaps
    /// in the other look.
    private func makeWayForStyles() {
        let styles = DocumentWindowController.front?.session.styles
        saveAs.takeKey(isFree: styles?.have("⇧⌘S") != true)
        for item in sizes.items { (item as? KeyedItem)?.takeKey(isFree: styles?.have("⌘0") != true) }
    }

    private func add(_ menu: NSMenu) { bar.addItem(holding(menu)) }

    private func menu(_ name: String, _ items: [NSMenuItem]) -> NSMenu {
        let menu = NSMenu(name: name)
        menu.items = items
        return menu
    }

    // MARK: Kinds of item

    private var line: NSMenuItem { .separator() }

    /// One of AppKit's own commands, for whatever is in front.
    private func usual(
        _ title: String, _ action: Selector, _ key: String = "", shift: Bool = false, modern: KeyedItem.Key? = nil
    ) -> KeyedItem {
        KeyedItem(title, action, .init(sign: key, shift: shift), modern: modern)
    }

    /// A command that is a key in the core.
    private func pressing(_ title: String, _ name: String, _ key: String, shift: Bool = false) -> NSMenuItem {
        CommandItem(title, key, shift: shift) { $0.act { $0.key(name) } }
    }

    private func item(
        _ title: String, _ key: String = "", shift: Bool = false, modern: CommandItem.Key? = nil,
        checked: @escaping (DocumentWindowController) -> Bool = { _ in false }, _ change: @escaping (Session) -> Void
    ) -> NSMenuItem {
        CommandItem(title, key, shift: shift, modern: modern, state: { .init(checked: checked($0)) }) { $0.act(change) }
    }

    /// An item whose title looks as what it does to the text.
    private func drawn(_ item: NSMenuItem, _ attributes: [NSAttributedString.Key: Any]) -> NSMenuItem {
        let usual: [NSAttributedString.Key: Any] = [.font: NSFont.menuFont(ofSize: 0)]
        item.attributedTitle = NSAttributedString(string: item.title, attributes: usual.merging(attributes) { $1 })
        return item
    }

    private func holding(_ submenu: NSMenu) -> NSMenuItem {
        let item = NSMenuItem(name: submenu.name)
        item.submenu = submenu
        return item
    }

    // MARK: The menus

    private var application: NSMenu {
        let services = NSMenu(name: "Services")
        NSApp.servicesMenu = services
        return menu("WriteThen", [
            usual("About WriteThen", #selector(NSApplication.orderFrontStandardAboutPanel(_:))), line,
            CommandItem("Settings…", ",") { Dialogs.preferences($0) }, line,
            holding(services), line,
            usual("Hide WriteThen", #selector(NSApplication.hide), modern: .init(sign: "h")),
            usual(
                "Hide Others", #selector(NSApplication.hideOtherApplications), modern: .init(sign: "h", option: true)),
            usual("Show All", #selector(NSApplication.unhideAllApplications)), line,
            usual("Quit WriteThen", #selector(NSApplication.terminate), "q"),
        ])
    }

    private var file: NSMenu {
        let made = menu("File", [
            usual("New", #selector(NSDocumentController.newDocument), "n"),
            usual("Open…", #selector(NSDocumentController.openDocument(_:)), "o"),
            CommandItem("Insert Document/Graphic…") { $0.chooseInsertion() }, line,
            usual("Close", #selector(NSWindow.performClose), "w"),
            usual("Save", #selector(NSDocument.save(_:)), "s"),
            saveAs,
            CommandItem("Revert to Saved", state: {
                let item = $0.session.revertItem
                return .init(enabled: item != .none, title: item == .backup ? "Revert to Backup" : "Revert to Saved")
            }) { $0.act { $0.revert() } }, line,
            CommandItem("Page Setup…", "u", shift: true) { Dialogs.pageSetup($0) },
            CommandItem("Print Preview", "p", shift: true) { Preview.show($0) },
            usual("Print…", #selector(NSDocument.printDocument), "p"),
            CommandItem("Merge…") { Dialogs.merge($0) },
            CommandItem("Merge Helper", "m", modern: .init()) { _ in Panels.merge.open() }, line,
            CommandItem("Save As Default Document") { DefaultDocument.ask($0) },
            CommandItem("WriteThen Preferences…") { Dialogs.preferences($0) },
        ])
        made.delegate = self
        return made
    }

    private var edit: NSMenu {
        menu("Edit", [
            usual("Can't Undo", #selector(PageView.undo), "z"), redo, line,
            usual("Cut", #selector(NSText.cut), "x"), usual("Copy", #selector(NSText.copy(_:)), "c"),
            usual("Paste", #selector(NSText.paste), "v"), usual("Clear", #selector(NSText.delete)),
            usual("Select All", #selector(NSResponder.selectAll), "a"), line,
            CommandItem("Find/Replace…", "f", state: { _ in .init(title: Panels.find.isInUse ? "Find Next" : "Find/Replace…") }) { _ in
                if Panels.find.isInUse { Panels.find.next() } else { Panels.find.open() }
            },
            CommandItem("Find Again", "g") { _ in Panels.find.again() }, line,
            checkSpelling,
            CommandItem("Count…", state: { .init(title: $0.hasSelection ? "Count Selection…" : "Count…") }) {
                Dialogs.count($0)
            },
            CommandItem("Change Case…", "w", shift: true) { Dialogs.changeCase($0) }, line,
            CommandItem(
                "Show Clipboard",
                state: { _ in .init(title: Panels.clipboard.isOpen ? "Hide Clipboard" : "Show Clipboard") }
            ) {
                $0.session.endTyping()
                if Panels.clipboard.isOpen { Panels.clipboard.panel.orderOut(nil) } else { Panels.clipboard.open() }
            },
        ])
    }

    private var format: NSMenu {
        let table: (DocumentWindowController) -> CommandItem.State = {
            .init(title: $0.session.tableItem == .textToTable ? "Text to Table…" : "Insert Table…")
        }
        return menu("Format", [
            pressing("Insert New Header", "alt+shift+h", "h", shift: true),
            pressing("Insert New Footer", "alt+shift+f", "f", shift: true),
            pressing("Insert New Footnote", "alt+shift+n", "n", shift: true), line,
            CommandItem("Insert Table…", "t", shift: true, state: table) { Dialogs.table($0) },
            item("Table to Text") { $0.tableToText() }, line,
            item("Insert Page #") { $0.insert(.pageNumber) },
            CommandItem("Insert Date/Time…") { Dialogs.date($0) },
            item("Insert Soft Hyphen", "-", modern: CommandItem.Key(sign: "-", shift: true)) { $0.insert(.softHyphen) }, line,
            CommandItem("Insert Horizontal Line…") { Dialogs.line($0) }, line,
            pageBreak,
            item("Column Break") { $0.insert(.columnBreak) },
            pressing("Keep on Same Page", "alt+shift+k", "k", shift: true),
            pressing("Allow to Cross Page", "alt+shift+a", "a", shift: true), aboveSpace,
            paragraphSpace,
        ])
    }

    private var custom: NSMenu {
        menu("Custom", [
            pressing("Copy Ruler", "alt+1", "1"), pressing("Paste Ruler", "alt+2", "2"), line,
            pressing("Copy Font-Size-Style", "alt+3", "3"), pressing("Paste Font-Size-Style", "alt+4", "4"), line,
            holding(paragraphStyles), holding(characterStyles), line,
            item("Edit/Delete Style…", "e", shift: true) { $0.openStyleList() },
            item("Add to Style", "z", shift: true, modern: .init(sign: "x", shift: true)) { $0.addToStyle() },
            CommandItem("Import Styles…") { Dialogs.importStyles($0) },
        ])
    }

    private var size: NSMenu {
        let sizes = [9, 10, 12, 14, 18, 24, 36, 48, 60, 72].map { points in
            item("\(points) Point", checked: { $0.format.size == points }) { $0.setSize(points) }
        }
        return menu("Size", sizes + [
            line, CommandItem("Other…") { Dialogs.size($0) }, line,
            pressing("Smaller", "alt+j", "j"), pressing("Larger", "alt+k", "k"),
        ])
    }

    private var style: NSMenu {
        let has = { (style: FontStyle) in { (c: DocumentWindowController) in c.format.style.contains(style) } }
        let kinds: [(String, Session.StyleItem)] = [
            ("Single", .single), ("Double", .double), ("Thick", .thick), ("Gray", .gray), ("Charcoal", .charcoal),
            ("Dashed", .dashed), ("Dotted", .dotted),
        ]
        let single = NSUnderlineStyle.single
        let lines: [[NSAttributedString.Key: Any]] = [
            [.underlineStyle: single.rawValue], [.underlineStyle: NSUnderlineStyle.double.rawValue],
            [.underlineStyle: NSUnderlineStyle.thick.rawValue],
            [.underlineStyle: single.rawValue, .underlineColor: NSColor.gray.withAlphaComponent(0.6)],
            [.underlineStyle: single.rawValue, .underlineColor: NSColor.gray],
            [.underlineStyle: single.union(.patternDash).rawValue], [.underlineStyle: single.union(.patternDot).rawValue],
        ]
        // In a menu, up is down for a shadow.
        let shadow = NSShadow()
        (shadow.shadowOffset, shadow.shadowBlurRadius) = (NSSize(width: 1.5, height: 1.5), 0)
        shadow.shadowColor = .gray.withAlphaComponent(0.6)
        let font = NSFont.menuFont(ofSize: 0)
        let bold = NSFontManager.shared.convert(font, toHaveTrait: .boldFontMask)
        let underlines = kinds.enumerated().map { n, kind in
            drawn(item(kind.0, n == 0 ? "u" : "", checked: { $0.format.underline == n + 1 }) { $0.setStyle(kind.1) }, lines[n])
        }
        return menu("Style", [
            opacity("Opaque", false), opacity("Transparent", true), line,
            item("Plain Text", "t", checked: { $0.format.style.isEmpty && !$0.format.strike }) { $0.setStyle(.plain) },
            drawn(item("Bold", "b", checked: has(.bold)) { $0.setStyle(.bold) }, [.font: bold]),
            drawn(item("Italic", "i", checked: has(.italic)) { $0.setStyle(.italic) }, [.obliqueness: 0.2]),
            holding(menu("Underline", underlines)),
            drawn(item("Outline", checked: has(.outline)) { $0.setStyle(.outline) }, [.strokeWidth: 4, .kern: 1]),
            drawn(
                item("Shadow", checked: has(.shadow)) { $0.setStyle(.shadow) }, [.kern: 1, .shadow: shadow]),
            drawn(item("Condense", checked: has(.condense)) { $0.setStyle(.condense) }, [.kern: -1]),
            drawn(item("Extend", checked: has(.extend)) { $0.setStyle(.extend) }, [.kern: 1]),
            drawn(
                item("Strike Thru", checked: { $0.format.strike }) { $0.setStyle(.strike) },
                [.strikethroughStyle: single.rawValue]), line,
            CommandItem("Color…") { Dialogs.colour($0) }, line,
            raising("Superscript", "h", modern: ".", .superscript) { $0.format.vertical > 0 },
            CommandItem("None", state: {
                .init(checked: $0.format.vertical == 0, title: Look.isClassic ? "None" : "No Superscript or Subscript")
            }) { controller in controller.act { $0.setStyle(.noScript) } },
            raising("Subscript", "l", .subscript) { $0.format.vertical < 0 },
        ])
    }

    /// Superscript or Subscript. Their keys move selected text by a point, the menu by three eighths of
    /// the font's height (spec/pictures.md).
    private func raising(
        _ title: String, _ key: String, modern: String? = nil, _ kind: Session.StyleItem,
        checked: @escaping (DocumentWindowController) -> Bool
    ) -> NSMenuItem {
        CommandItem(title, key, modern: modern.map { .init(sign: $0) }, state: { .init(checked: checked($0)) }) { controller in
            let event = NSApp.currentEvent
            let sign = Look.isClassic ? key : modern ?? key
            let pressed = event?.type == .keyDown && event?.charactersIgnoringModifiers?.lowercased() == sign
            controller.act { if pressed { $0.key("alt+\(key)") } else { $0.setStyle(kind) } }
        }
    }

    /// These two show for a character style being defined only.
    private func opacity(_ title: String, _ transparent: Bool) -> NSMenuItem {
        CommandItem(title, state: {
            let dialog = $0.session.styles.dialog
            let shown = dialog?.kind == .character && dialog?.marker == false
            return .init(enabled: shown, checked: shown && dialog?.transparent == transparent)
        }) { $0.act { $0.setTransparent(transparent) } }
    }

    private var view: NSMenu {
        let showing = { (kind: View.Kind) in { (c: DocumentWindowController) in c.shown.view == kind } }
        return menu("View", [
            item("Document View", "d", checked: showing(.document)) { $0.show(.document) },
            item("Header/Footer View", checked: showing(.headerfooter)) { $0.show(.headerfooter) },
            item("Footnote View", checked: showing(.footnotes)) { $0.show(.footnotes) }, line,
            CommandItem(
                "Show Markers", "y", modern: .init(sign: "d", shift: true),
                state: { .init(title: $0.session.showsMarkers ? "Hide Markers" : "Show Markers") }
            ) { $0.act { $0.toggleMarkers() } },
            CommandItem(
                "Show Invisibles", ";",
                state: { .init(title: $0.session.showsInvisibles ? "Hide Invisibles" : "Show Invisibles") }
            ) { $0.act { $0.toggleInvisibles() } },
            CommandItem(
                "Hide Graphics", state: { .init(title: $0.session.hidesGraphics ? "Show Graphics" : "Hide Graphics") }
            ) { $0.act { $0.toggleGraphics() } }, line,
            CommandItem("Go to Selection") { $0.act { $0.goToSelection() } },
            CommandItem("Go to Page…", "g", shift: true) { Dialogs.page($0) }, line,
            zooming("Zoom In", ".", modern: "+", larger: true), zooming("Zoom Out", ",", modern: "-", larger: false),
            holding(sizes),
        ])
    }

    private func zooming(_ title: String, _ key: String, modern: String, larger: Bool) -> NSMenuItem {
        CommandItem(
            title, key, shift: true, modern: CommandItem.Key(sign: modern), state: { .init(enabled: $0.nextZoom(larger: larger) != nil) }
        ) { $0.zoom(larger: larger) }
    }

    /// View ▸ Zoom, also for the pop-up in the window's title bar. The present one stands among the others, also when a
    /// hand has made it.
    func zooms(_ front: DocumentWindowController?) -> [NSMenuItem] {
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
        return sizes.sorted().map { choice(.percent($0)) }
            + [CommandItem("Fit Width", state: { .init(checked: $0.zoom == .fitWidth) }) { $0.choose(.fitWidth) }]
    }

    private var window: NSMenu {
        let made = menu("Window", [
            usual("Minimize", #selector(NSWindow.performMiniaturize), modern: .init(sign: "m")),
            usual("Zoom", #selector(NSWindow.performZoom)), line,
            CommandItem("Clean Up Windows…") { Windows.ask($0) },
            CommandItem("Send Window Behind", "=", modern: CommandItem.Key(), state: { _ in .init(enabled: Windows.all.count > 1) }) {
                Windows.sendBehind($0)
            }, line,
            usual("Bring All to Front", #selector(NSApplication.arrangeInFront)),
        ])
        NSApp.windowsMenu = made
        return made
    }

    private var help: NSMenu {
        let guide = usual("WriteThen Guide", #selector(Guide.open), "?")
        guide.target = Guide.shared
        let made = menu("Help", [guide])
        NSApp.helpMenu = made
        return made
    }

    // MARK: The menus that differ from document to document

    func menuNeedsUpdate(_ menu: NSMenu) {
        let front = NSApp.mainWindow?.windowController as? DocumentWindowController
        if menu === fonts {
            fillFonts(front)
        } else if menu === sizes {
            menu.items = zooms(front ?? .front)
        } else if menu === saveAs.menu {
            makeWayForStyles()
        } else if let front {
            menu.items = styleItems(front.session.styles, paragraphs: menu === paragraphStyles)
        } else {
            menu.removeAllItems()
        }
    }

    private func fillFonts(_ front: DocumentWindowController?) {
        let size = Int(NSFont.menuFont(ofSize: 0).pointSize)
        let choose = { (name: String) in
            let item = CommandItem(shown: name, state: { .init(checked: $0.format.font == name) }) {
                $0.act { $0.setFont(name) }
            }
            if Kept.actualFonts {
                let font = Fonts.shared.face(FontKey(name: name, size: size, style: [])).font.withSize(CGFloat(size))
                item.attributedTitle = NSAttributedString(string: name, attributes: [.font: font])
            }
            return item
        }
        fonts.items = Fonts.classic.map(choose) + [line] + Fonts.others.map(choose)
    }

    /// A submenu of Custom, also for the pop-ups at the bottom of the window.
    func styleItems(_ styles: Styles, paragraphs: Bool) -> [NSMenuItem] {
        let list = paragraphs ? styles.paragraph : styles.character
        let items = list.map { style in
            let item = CommandItem(shown: style.name, state: { _ in .init(checked: style.checked) }) {
                // With Option it is opened, to be changed.
                let edit = NSApp.currentEvent?.modifierFlags.contains(.option) == true
                $0.act {
                    if edit {
                        $0.openStyle(style.number)
                    } else if paragraphs {
                        $0.setParagraphStyle(style.number)
                    } else {
                        $0.setCharacterStyle(style.number)
                    }
                }
            }
            item.indentationLevel = style.depth ?? 0
            // Shown only: the text's own keys apply the style.
            if let sign = style.key?.label.last, style.key?.label.contains("⌘") == true {
                item.keyEquivalent = sign.lowercased()
                item.keyEquivalentModifierMask = style.key?.label.hasPrefix("⇧") == true ? [.command, .shift] : .command
            } else if let label = style.key?.label, label.hasPrefix("F"), let number = Int(label.dropFirst()),
                let sign = UnicodeScalar(NSF1FunctionKey + number - 1)
            {
                (item.keyEquivalent, item.keyEquivalentModifierMask) = (String(sign), [])
            }
            return item
        }
        let new = CommandItem("New…", paragraphs ? "y" : "", shift: true) {
            $0.act { if paragraphs { $0.newParagraphStyle() } else { $0.newCharacterStyle() } }
        }
        let remove = CommandItem("Remove Changes") { $0.act { $0.removeChanges(fromCharacters: !paragraphs) } }
        return [new, remove, line] + items
    }

    /// Without this the styles' menus would be filled for every key pressed.
    func menuHasKeyEquivalent(
        _ menu: NSMenu, for event: NSEvent, target: AutoreleasingUnsafeMutablePointer<AnyObject?>,
        action: UnsafeMutablePointer<Selector?>
    ) -> Bool { false }
}
