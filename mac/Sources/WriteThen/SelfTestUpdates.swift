import AppKit
import Core
import Sparkle

/// What WriteThen says of new versions, in both looks. Here nothing is looked for and nothing comes from the network:
/// Sparkle has not been started, and what it would say is said to its place. That a new version is found, fetched and
/// put in place is tried out by mac/update-test.sh.
extension SelfTest {
    func newVersions(_ controller: DocumentWindowController) {
        let updates = Updates.shared
        let bar = MainMenu.shared.bar.items[0].submenu
        let item = bar?.items.dropFirst().first
        expect(
            item?.title == "Check for Updates…" && item?.target === updates && updates.validateMenuItem(item!),
            "it can be asked for below About: \(bar?.items.map(\.title) ?? [])")

        // The first and the last button, and a key.
        var answers: [Bool] = []
        let offer = { updates.offer(["Something is new.", "Something else."], asked: true) { answers.append($0) } }
        for key: CGKeyCode in [36, 53] {
            offer()
            wait()
            let panel = updates.sheet?.panel
            expect(panel?.isVisible == true && panel?.sheetParent == nil, "a window of its own")
            if let event = pressed(key, []) { _ = panel?.performKeyEquivalent(with: event) }
            wait()
            expect(panel?.isVisible == false && updates.sheet == nil, "answered, it is gone")
        }
        expect(answers == [true, false], "Return takes the new version, and Escape leaves it: \(answers)")

        // Somebody types in the document: nothing stands over it, and what was asked is not forgotten.
        offer()
        wait()
        let panel = updates.sheet?.panel
        controller.comeToFront()
        if panel?.isKeyWindow == false { updates.typing() }
        expect(updates.sheet == nil && panel?.isVisible == false, "it goes when somebody types")
        updates.look(nil)
        wait()
        expect(updates.sheet?.panel.isVisible == true, "the command brings it back")
        updates.dismissUpdateInstallation()
        expect(updates.sheet == nil && answers.count == 2, "and it goes unanswered when there is no more to say")

        // When nobody has asked for it, it comes without the keyboard.
        controller.comeToFront()
        let front = NSApp.keyWindow
        updates.offer([], asked: false) { _ in }
        expect(updates.sheet == nil, "it waits for its moment")
        updates.show(asked: false)
        wait()
        let frame = updates.sheet?.panel.frame ?? .zero
        let room = updates.sheet?.panel.screen?.visibleFrame ?? .zero
        expect(updates.sheet?.isKey == false && NSApp.keyWindow === front, "it leaves the keyboard where it was")
        expect(room.maxX - frame.maxX < 30 && room.maxY - frame.maxY < 30, "and stands at the top right: \(frame) in \(room)")
        updates.dismissUpdateInstallation()
        expect(!updates.isStarted, "and nothing here has looked for a new version")
    }

    /// All that it can say, with pictures.
    func sayingNewVersions(_ look: String) {
        let updates = Updates.shared
        let some = Language.code == "nl"
            ? ["In het Bestandsmenu staan nu de laatste documenten.", "Een lange tabel die over meer dan één pagina gaat, wordt nu goed afgedrukt."]
            : ["The File menu has the last documents.", "A long table that goes on for more than a page is printed as it should be."]
        let fails = { (code: SUError) in updates.showUpdaterError(NSError(domain: SUSparkleErrorDomain, code: Int(code.rawValue))) {} }
        let all: [(String, () -> Void)] = [
            ("looking", { updates.showUserInitiatedUpdateCheck {} }),
            ("offer", { updates.offer(some, asked: true) { _ in } }),
            ("offer-long", { updates.offer(Array(repeating: some, count: 12).flatMap { $0 }, asked: true) { _ in } }),
            ("none", { updates.showUpdateNotFoundWithError(NSError(domain: SUSparkleErrorDomain, code: 1001)) {} }),
            ("no-network", { fails(.downloadError) }),
            ("move", { fails(.runningTranslocated) }),
            ("getting", {
                updates.showDownloadInitiated {}
                updates.showDownloadDidReceiveExpectedContentLength(200)
                updates.showDownloadDidReceiveData(ofLength: 90)
            }),
            ("failed", { fails(.signatureError) }),
            ("ready", { updates.ready(asked: true) }),
        ]
        for (name, say) in all {
            say()
            wait()
            picture(updates.sheet?.panel.contentView?.superview, "\(look)-update-\(name)")
        }
        updates.dismissUpdateInstallation()
    }
}
