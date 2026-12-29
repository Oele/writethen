import AppKit
import Core

/// What macOS does with a program's windows and menus by itself: tabs, full screen, Open Recent.
extension SelfTest {
    func windowsOfTheMac() throws {
        let documents = try ["First", "Second"].map { (text: String) -> Document in
            let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
            (document.windowControllers.first as? DocumentWindowController)?.act { $0.type(text) }
            return document
        }
        defer { documents.forEach { $0.close() } }
        let controllers = documents.compactMap { $0.windowControllers.first as? DocumentWindowController }
        guard controllers.count == 2 else { return expect(false, "two documents have windows") }
        controllers[0].comeToFront()
        ownItems()
        tabs(controllers[0], controllers[1])
        fullScreen(controllers[0])
    }

    /// AppKit's own items, which it adds to the menus that a program has made.
    private func ownItems() {
        MainMenu.shared.bar.update()
        let menus = MainMenu.shared.bar.items.compactMap(\.submenu)
        expect(MainMenu.shared.openRecent != nil, "File has Open Recent: \(menus[1].items.map(\.title))")
        let full = menus.flatMap(\.items).contains { $0.action == #selector(NSWindow.toggleFullScreen) }
        print("      full screen in the menus: \(full), the program in front: \(NSApp.isActive)")
        let others = menus[0].items.first { $0.action == #selector(NSApplication.hideOtherApplications) }
        let held: NSEvent.ModifierFlags = [.command, .option]
        expect(others?.keyEquivalent == "h" && others?.keyEquivalentModifierMask == held, "⌥⌘H hides the others")
    }

    /// Two documents as tabs of one window.
    private func tabs(_ first: DocumentWindowController, _ second: DocumentWindowController) {
        guard let window = first.window, let other = second.window else { return }
        let place = window.frame
        window.addTabbedWindow(other, ordered: .above)
        second.comeToFront()
        wait { window.tabGroup?.windows.count == 2 && other.frame == window.frame }
        expect(window.tabGroup?.windows.count == 2 && other.frame == window.frame, "two tabs in one place: \(other.frame), \(window.frame)")
        let ruler = second.ruler.convert(second.ruler.bounds, to: nil)
        expect(ruler.maxY <= other.contentLayoutRect.maxY + 0.5, "the ruler is below the tabs: \(ruler.maxY), \(other.contentLayoutRect.maxY)")
        shot(other, "windows-tabs")
        type("!", in: second)
        other.selectNextTab(nil)
        wait { window.tabGroup?.selectedWindow === window && DocumentWindowController.front === first }
        expect(window.tabGroup?.selectedWindow === window && DocumentWindowController.front === first, "the next tab is the front document")
        type("?", in: first)
        let texts = [first, second].map(\.session.reading.text)
        expect(texts == ["First?", "Second!"], "what is typed goes where it shows: \(texts)")
        other.moveTabToNewWindow(nil)
        wait { (other.tabGroup?.windows.count ?? 1) == 1 }
        wait()
        expect((other.tabGroup?.windows.count ?? 1) == 1, "and a window of its own again")
        window.setFrame(place, display: true)
        expect(Guide.shared.window.tabbingMode == .disallowed, "the guide is no tab")
    }

    /// The document as large as the screen, with a panel over it, and back.
    private func fullScreen(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        controller.comeToFront()
        let place = window.frame
        let isOpen = Panels.find.isOpen
        Panels.find.open()
        // The window says that it is as large as the screen before it is, and macOS does not turn it back on its way.
        var arrived: [Notification.Name] = []
        let watches = [NSWindow.didEnterFullScreenNotification, NSWindow.didExitFullScreenNotification].map { name in
            NotificationCenter.default.addObserver(forName: name, object: window, queue: nil) { _ in arrived.append(name) }
        }
        defer { watches.forEach { NotificationCenter.default.removeObserver($0) } }
        window.toggleFullScreen(nil)
        wait { arrived == [NSWindow.didEnterFullScreenNotification] }
        for _ in 0..<2 { wait() }
        guard window.styleMask.contains(.fullScreen) else { return print("      no full screen here") }
        print("      a panel that was open is there: \(Panels.find.panel.isOnActiveSpace)")
        Panels.find.open()
        wait { window.isOnActiveSpace && Panels.find.panel.isOnActiveSpace }
        expect(window.isOnActiveSpace && Panels.find.panel.isOnActiveSpace, "a panel comes over a document in full screen")
        type("!", in: controller)
        expect(controller.session.reading.text == "First?!", "typed there: \(controller.session.reading.text)")
        picture(controller, "windows-full-screen")
        let items = MainMenu.shared.bar.items.first { $0.name == "Window" }?.submenu?.items ?? []
        let cleanUp = items.first { $0.name == "Clean Up Windows…" }
        expect(cleanUp.map { controller.validateMenuItem($0) } == false, "it has no place to be given there")
        if !isOpen { Panels.find.panel.close() }
        window.toggleFullScreen(nil)
        wait { arrived.count == 2 && window.frame == place }
        wait()
        expect(window.frame == place, "and back where it was: \(window.frame), \(place)")
        expect(cleanUp.map { controller.validateMenuItem($0) } == true, "where Clean Up Windows… can be chosen")
    }
}
