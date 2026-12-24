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

    /// Those for the text: ⌘Y, which is Redo as on other systems, and ⌘Return, a page break.
    func takesInText(_ event: NSEvent) -> Bool {
        let held = event.modifierFlags.intersection([.command, .option, .control, .shift])
        guard !Look.isClassic, event.type == .keyDown, held == .command, let controller else { return false }
        switch event.charactersIgnoringModifiers {
        case "y": controller.redo()
        case "\r": controller.run(MainMenu.shared.pageBreak)
        default: return false
        }
        return true
    }
}

extension DocumentWindowController {
    /// A menu's command by another key than its item has.
    func run(_ item: CommandItem) {
        if validateMenuItem(item) { runCommand(item) } else { NSSound.beep() }
    }
}
