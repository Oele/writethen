import AppKit
import Core

/// Keys that Modern has and its menus do not show, as a menu item has one key only.
extension PageView {
    /// It comes here before the menus.
    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        takes(event) || window?.firstResponder === self && takesInText(event) || super.performKeyEquivalent(with: event)
    }

    /// Those that work in the panels too: the keys that zoom, also those of the number pad, and F7.
    func takes(_ event: NSEvent) -> Bool {
        guard !Look.isClassic, event.type == .keyDown, let controller else { return false }
        // A style may have a key, and keeps it.
        let isFree = { (key: String) in !controller.session.styles.have(key) }
        switch (event.modifierFlags.intersection([.command, .option, .control]), event.charactersIgnoringModifiers) {
        // ⌘+ without Shift.
        case (.command, "+"), (.command, "="): controller.zoom(larger: true)
        case (.command, "-"): controller.zoom(larger: false)
        case (.command, "0") where isFree("⌘0"): controller.choose(.percent(100))
        case ([], _) where event.specialKey == .f7 && isFree("F7"): controller.run(MainMenu.shared.checkSpelling)
        default: return false
        }
        return true
    }

    /// Those for the text: ⌘Y, which is Redo as on other systems, ⌘Return, a page break, and Return, which is Check
    /// with Check Spelling open, until something is done in the text.
    func takesInText(_ event: NSEvent) -> Bool {
        let held = event.modifierFlags.intersection([.command, .option, .control, .shift])
        guard !Look.isClassic, event.type == .keyDown, let controller else { return false }
        switch (held, event.charactersIgnoringModifiers) {
        case (.command, "y"): controller.redo()
        case (.command, "\r"): controller.run(MainMenu.shared.pageBreak)
        case ([], "\r") where Panels.spelling.isOpen && controller.session.spellingState.next: Panels.spelling.run(.check)
        default: return false
        }
        return true
    }
}

/// What the keys for text do in Modern: what they do in other programs for the Mac. AppKit says what each one means, so
/// that it is right for the keys that somebody has chosen for himself too (~/Library/KeyBindings).
extension PageView {
    /// AppKit's names, without "AndModifySelection", and what they are for the core (`wt_key`).
    private static let movements = [
        "moveLeft": "Left", "moveRight": "Right", "moveUp": "Up", "moveDown": "Down",
        "moveBackward": "Left", "moveForward": "Right",
        "moveWordLeft": "word-left", "moveWordRight": "word-right",
        "moveWordBackward": "word-left", "moveWordForward": "word-right",
        "moveToLeftEndOfLine": "alt+Left", "moveToRightEndOfLine": "alt+Right",
        "moveToBeginningOfLine": "alt+Left", "moveToEndOfLine": "alt+Right",
        "moveToBeginningOfParagraph": "this-paragraph-start", "moveToEndOfParagraph": "this-paragraph-end",
        "moveParagraphBackward": "paragraph-start", "moveParagraphForward": "paragraph-end",
        "moveToBeginningOfDocument": "document-start", "moveToEndOfDocument": "document-end",
        "pageUp": "page-up", "pageDown": "page-down",
    ]
    private static let others = [
        "scrollPageUp": "Page_Up", "scrollPageDown": "Page_Down",
        "scrollToBeginningOfDocument": "Home", "scrollToEndOfDocument": "End",
        "deleteBackward": "BackSpace", "deleteForward": "Delete",
        "deleteBackwardByDecomposingPreviousCharacter": "BackSpace",
        "deleteWordBackward": "delete-word-left", "deleteWordForward": "delete-word-right",
        "deleteToBeginningOfLine": "delete-line-start", "deleteToEndOfParagraph": "delete-paragraph-end",
        "insertNewline": "Return", "insertNewlineIgnoringFieldEditor": "Return", "insertLineBreak": "Return",
        "insertTab": "Tab", "insertTabIgnoringFieldEditor": "Tab",
    ]
    /// The Edit menu's commands, for somebody's own keys and the number pad's Clear.
    private static let commands: Set<Selector> = [
        #selector(undo), #selector(redo), #selector(cut), #selector(copy(_:)), #selector(paste), #selector(delete),
        #selector(selectAll),
    ]

    private static func key(_ command: Selector) -> String? {
        let name = NSStringFromSelector(command).dropLast()
        let selects = "AndModifySelection"
        if name.hasSuffix(selects) { return movements[String(name.dropLast(selects.count))].map { "shift+" + $0 } }
        return movements[String(name)] ?? others[String(name)]
    }

    private static let moving: Set<NSEvent.SpecialKey> = [
        .leftArrow, .rightArrow, .upArrow, .downArrow, .home, .end, .pageUp, .pageDown,
    ]
    private static let deleting: Set<NSEvent.SpecialKey> = [.backspace, .delete, .deleteForward]

    /// Whether AppKit has to say what a key does that has a name in the core too. In Classic it is not asked.
    func movesOrDeletes(_ event: NSEvent) -> Bool {
        guard !Look.isClassic, let key = event.specialKey else { return false }
        // It has nothing for ⇧⌫, which deletes as without Shift.
        let isShifted = event.modifierFlags.intersection([.command, .option, .control, .shift]) == .shift
        return Self.moving.contains(key) || Self.deleting.contains(key) && !isShifted
    }

    /// Says what a key means and nothing else: there is no input method in between, which for some keys with ⌘ says
    /// nothing at all.
    private final class Meaning: NSResponder {
        var asked: [Selector] = []
        override func doCommand(by selector: Selector) { asked.append(selector) }
        override func insertText(_ string: Any) {}
    }

    func interpret(_ event: NSEvent) {
        asked = []
        if !hasMarkedText(), event.modifierFlags.contains(.command), movesOrDeletes(event) {
            let meaning = Meaning()
            meaning.interpretKeyEvents([event])
            asked = meaning.asked
        } else {
            interpretKeyEvents([event])
        }
        obey()
        asked = nil
    }

    /// Does what AppKit has said so far.
    func obey() {
        guard let now = asked, !now.isEmpty else { return }
        asked = []
        obey(now)
    }

    /// Does all of it as one, or nothing if some of it is unknown here. In Classic keys that mean something in other
    /// text views mean nothing, as in WriteNow.
    func obey(_ commands: [Selector]) {
        if Look.isClassic { return }
        let keys = commands.compactMap(Self.key)
        if keys.count == commands.count {
            controller?.act { session in
                for key in keys where !session.key(key) { NSSound.beep() }
            }
        } else if commands == [#selector(centerSelectionInVisibleArea)] {
            controller?.centre()
        } else if commands == [#selector(cancelOperation)] {
            // Not of a picture that is being dragged.
            if NSEvent.pressedMouseButtons == 0 { controller?.goBack() }
        } else if let command = commands.first, commands.count == 1, Self.commands.contains(command) {
            NSApp.sendAction(command, to: self, from: self)
        }
    }
}

extension DocumentWindowController {
    /// A menu's command by another key than its item has.
    func run(_ item: CommandItem) {
        if validateMenuItem(item) { runCommand(item) } else { NSSound.beep() }
    }
}
