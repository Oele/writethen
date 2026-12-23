import AppKit
import Core

/// The two pop-ups at the bottom of the window: the paragraph's style, and to its right the character
/// style, empty for none (spec/screen.md). Only a document with a style of its own shows them.
final class StyleBar: NSStackView, NSMenuDelegate {
    private let paragraph = NSPopUpButton(frame: .zero, pullsDown: true)
    private let character = NSPopUpButton(frame: .zero, pullsDown: true)
    private weak var controller: DocumentWindowController?

    init(_ controller: DocumentWindowController) {
        self.controller = controller
        super.init(frame: .zero)
        edgeInsets = NSEdgeInsets(top: 3, left: 10, bottom: 3, right: 10)
        spacing = 6
        for (popup, title) in [(paragraph, "Paragraph style"), (character, "Character style")] {
            popup.controlSize = .small
            popup.font = .systemFont(ofSize: NSFont.smallSystemFontSize)
            popup.toolTip = title
            popup.setAccessibilityLabel(title)
            // The first item is what the button shows; the others are made when it opens.
            popup.addItem(withTitle: "")
            popup.menu?.delegate = self
            popup.widthAnchor.constraint(equalToConstant: 190).isActive = true
            addView(popup, in: .leading)
        }
        isHidden = true
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// Shows the styles; `defining` while a style's dialog or the list of styles is open.
    func show(_ styles: Styles, defining: Bool) {
        isHidden = styles.bar == nil
        guard let bar = styles.bar else { return }
        for (popup, name) in [(paragraph, bar.paragraph), (character, bar.character)] {
            popup.item(at: 0)?.title = name
            popup.isEnabled = !defining
        }
    }

    var titles: [String] { [paragraph, character].map { $0.item(at: 0)?.title ?? "" } }

    func menuNeedsUpdate(_ menu: NSMenu) {
        guard let controller, let title = menu.items.first else { return }
        menu.removeAllItems()
        menu.items = [title] + MainMenu.shared.styleItems(controller.session.styles, paragraphs: menu === paragraph.menu)
    }

    /// The styles' keys are the text's; without this the menus would be filled for every key pressed.
    func menuHasKeyEquivalent(
        _ menu: NSMenu, for event: NSEvent, target: AutoreleasingUnsafeMutablePointer<AnyObject?>,
        action: UnsafeMutablePointer<Selector?>
    ) -> Bool { false }
}
