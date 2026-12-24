import AppKit
import Core

/// Look & Feel: the pop-ups in the title bar, and the window with both looks side by side (LookChoice.swift).
extension SelfTest {
    func looks(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let (classic, chosen, zoom) = (Kept.classic, Kept.lookIsChosen, Kept.zoom)
        defer {
            Kept.classic = classic
            Look.isClassic = false
            (Kept.lookIsChosen, Kept.zoom) = (chosen, zoom)
        }
        for name in ["Modern", "Classic"] {
            Look.isClassic = name == "Classic"
            controller.choose(.percent(100))
            wait()
            titlePopUps(controller, name)
            choice(window, name)
        }
        controller.choose(.percent(100))

        // By the pop-up: every window has it, and it counts as a choice.
        Kept.classic = false
        Kept.lookIsChosen = false
        (LookChoice.items[1] as? CommandItem)?.command(controller)
        wait { Look.isClassic }
        expect(Look.isClassic && Kept.classic && Kept.lookIsChosen, "Classic by the pop-up, which is kept")
        expect(title(controller.popUps.look) == "Classic", "and the pop-up says so: \(title(controller.popUps.look))")
    }

    private func title(_ popup: NSPopUpButton) -> String { popup.item(at: 0)?.title ?? "" }

    private func titlePopUps(_ controller: DocumentWindowController, _ look: String) {
        let popUps = controller.popUps
        let titles = { [popUps.zoom, popUps.look].map(self.title) }
        expect(titles() == ["100%", look], "\(look): the title bar says \(titles())")
        guard let window = controller.window, let frame = window.contentView?.superview, let menu = popUps.zoom.menu else { return }
        window.makeKeyAndOrderFront(nil)
        let place = popUps.look.convert(popUps.look.bounds, to: frame)
        let room = frame.bounds.width - place.maxX
        expect(place.width > 40 && (0..<30).contains(room), "\(look): at its right, \(room) from the edge: \(place)")
        let button = window.standardWindowButton(.closeButton).map { $0.convert($0.bounds, to: frame).midY } ?? 0
        expect(abs(place.midY - button) <= 1.5, "\(look): as high as the buttons at the left: \(place.midY), \(button)")
        picture(frame, "\(look.lowercased())-look-1-title")
        shot(window, "\(look.lowercased())-look-shot-title")
        let names = [popUps.zoom, popUps.look].map { $0.accessibilityLabel() ?? "" }
        expect(names == ["Zoom", "Look & Feel"], "\(look): for a screen reader they are \(names)")
        let wide = window.frame
        window.setFrame(NSRect(origin: wide.origin, size: NSSize(width: window.minSize.width, height: wide.height)), display: true)
        wait()
        let left = window.standardWindowButton(.zoomButton).map { $0.convert($0.bounds, to: frame).maxX } ?? 0
        let first = popUps.zoom.convert(popUps.zoom.bounds, to: frame).minX
        expect(first > left + 40, "\(look): there is room for a name in the smallest window: \(left) to \(first)")
        picture(frame, "\(look.lowercased())-look-3-narrow")
        window.setFrame(wide, display: true)
        wait()
        popUps.menuNeedsUpdate(menu)
        let sizes = menu.items.dropFirst().map(\.title)
        expect(sizes == ["50%", "75%", "100%", "125%", "150%", "200%", "300%", "400%", "Fit Width"], "\(look): the sizes: \(sizes)")
        (menu.items.first { $0.title == "150%" } as? CommandItem)?.command(controller)
        expect(controller.zoom == .percent(150) && titles()[0] == "150%", "\(look): the pages show at \(titles()[0])")
        choose("View", "Zoom In", in: controller)
        expect(titles()[0] == "200%", "\(look): the menu's commands show there too: \(titles()[0])")
        controller.choose(.percent(100))
        // Without a mouse: the last part of the window.
        window.makeFirstResponder(controller.page)
        key("F6", .f6, .shift, in: window)
        expect(Ways.focused(in: window) === popUps.zoom, "\(look): ⇧F6 goes there: \(String(describing: Ways.focused(in: window)))")
        key("Tab", .tab, in: window)
        expect(Ways.focused(in: window) === popUps.look, "\(look): Tab to the other: \(String(describing: Ways.focused(in: window)))")
        key("Escape", in: window)
        expect(window.firstResponder === controller.page, "\(look): and Escape back to the text")
    }

    private func choice(_ window: NSWindow, _ look: String) {
        let was = Look.isClassic
        func ask() -> (NSWindow, LookCards)? {
            LookChoice.ask(on: window)
            wait { window.attachedSheet != nil }
            wait()
            guard let sheet = window.attachedSheet, let cards = find(LookCards.self, in: sheet.contentView!) else {
                expect(false, "\(look): the window with both looks")
                return nil
            }
            return (sheet, cards)
        }
        guard let (sheet, cards) = ask() else { return }
        expect(cards.chosen == (was ? 1 : 0), "\(look): it is chosen there: \(cards.chosen)")
        expect(Ways.focused(in: sheet) === cards, "\(look): it has the keyboard: \(String(describing: sheet.firstResponder))")
        let pictures = cards.pictures.map { $0.image?.representations.first.map { [$0.pixelsWide, $0.pixelsHigh] } ?? [] }
        expect(pictures == [[672, 504], [672, 504]], "\(look): both pictures are there: \(pictures)")
        picture(sheet.contentView, "\(look.lowercased())-look-2-choice")
        shot(sheet, "\(look.lowercased())-look-shot-choice")
        key("Right", was ? .leftArrow : .rightArrow, in: sheet)
        expect(cards.chosen == (was ? 0 : 1), "\(look): an arrow goes to the other: \(cards.chosen)")
        key("Escape", in: sheet)
        wait { window.attachedSheet == nil }
        expect(window.attachedSheet == nil && Look.isClassic == was, "\(look): Escape leaves it as it is")
    }
}
