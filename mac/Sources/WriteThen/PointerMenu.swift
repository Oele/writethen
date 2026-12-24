import AppKit
import Core

/// The menu at the pointer in Modern, for the right mouse button or a click with Control. WriteNow has none, and so
/// Classic has none.
extension PageView {
    private var hasPointerMenu: Bool {
        !Look.isClassic && controller?.styling == false && window?.attachedSheet == nil
    }

    /// AppKit asks for it before it shows it. The insertion point goes there first, or stays where it was if what is
    /// under the pointer is selected.
    override func menu(for event: NSEvent) -> NSMenu? {
        guard hasPointerMenu, let controller else { return nil }
        window?.makeFirstResponder(self)
        unmarkText()
        let at = onPaper(convert(event.locationInWindow, from: nil))
        var beside: Session.Beside?
        controller.act { beside = $0.point(x: at.x, y: at.y) }
        guard let beside else { return pointerMenu(controller, items(controller)) }
        let name = [Session.Beside.header: "Edit Header", .footer: "Edit Footer", .footnote: "Edit Footnote"][beside] ?? ""
        let open = CommandItem(name) {
            $0.act {
                $0.click(x: at.x, y: at.y, count: 2)
                $0.release()
            }
        }
        return pointerMenu(controller, [open, .separator()] + editing + everything)
    }

    /// A screen reader asks for it where the insertion point is.
    override func accessibilityPerformShowMenu() -> Bool {
        guard hasPointerMenu, let controller else { return false }
        let shown = controller.shown
        let place = (shown.caret ?? shown.chosen?.frame ?? shown.highlight.first).map(inView) ?? visibleRect
        let under = NSPoint(x: place.minX, y: place.maxY)
        return pointerMenu(controller, items(controller)).popUp(positioning: nil, at: under, in: self)
    }

    private func pointerMenu(_ controller: DocumentWindowController, _ items: [NSMenuItem]) -> NSMenu {
        // Whatever window has the keyboard, they are for this one.
        for item in items {
            let target: NSResponder = item is CommandItem ? controller : self
            item.target = target
        }
        let menu = NSMenu()
        menu.items = items
        // What macOS adds for a text of its own does nothing with this one.
        menu.allowsContextMenuPlugIns = false
        return menu
    }

    /// For what is selected now, or the place of the insertion point.
    private func items(_ controller: DocumentWindowController) -> [NSMenuItem] {
        if controller.shown.chosen != nil {
            let whole = CommandItem("Original Size", state: { .init(enabled: $0.session.isPictureChanged) }) {
                $0.act { $0.restorePicture() }
            }
            return editing + [.separator(), whole]
        }
        if !controller.session.spellingState.open { SpellingPanel.prepare(controller) }
        // A step at a time: GitHub's compiler gives up on all of it in one.
        var items: [NSMenuItem] = []
        let guesses: [String] = controller.session.guesses
        if !guesses.isEmpty {
            items.append(NSMenuItem(title: "Spelling", action: nil, keyEquivalent: ""))
            for guess in guesses { items.append(CommandItem(guess) { $0.act { $0.put(guess: guess) } }) }
            items.append(.separator())
        }
        items.append(contentsOf: editing)
        items.append(contentsOf: everything)
        if controller.shown.palette {
            items.append(.separator())
            for command in TablePalette.commands { items.append(command) }
        }
        return items
    }

    private var editing: [NSMenuItem] {
        [
            NSMenuItem(title: "Cut", action: #selector(cut), keyEquivalent: ""),
            NSMenuItem(title: "Copy", action: #selector(copy(_:)), keyEquivalent: ""),
            NSMenuItem(title: "Paste", action: #selector(paste), keyEquivalent: ""),
            NSMenuItem(title: "Clear", action: #selector(delete), keyEquivalent: ""),
        ]
    }

    private var everything: [NSMenuItem] {
        [.separator(), NSMenuItem(title: "Select All", action: #selector(selectAll), keyEquivalent: "")]
    }
}
