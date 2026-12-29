import AppKit
import Core

/// Typing as macOS does it for a key that is held, a dead key, an input method and dictation.
extension SelfTest {
    func textInput() throws {
        for parts in [[accents], [composing, dictation, dashes]] {
            let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
            defer { document.close() }
            guard let controller = document.windowControllers.first as? DocumentWindowController else {
                return expect(false, "a document has a window")
            }
            controller.comeToFront()
            for part in parts { part(controller) }
        }
    }

    private static let nowhere = NSRange(location: NSNotFound, length: 0)

    /// The text that the system finds round the insertion point.
    private func seen(_ controller: DocumentWindowController) -> String { controller.session.reading.text }

    /// A letter at a time, as from the keyboard.
    private func write(_ text: String, in controller: DocumentWindowController) {
        for letter in text { controller.page.insertText(String(letter), replacementRange: Self.nowhere) }
    }

    /// The accent chosen from the list that shows while a key is held: its letter is there already, right before the
    /// insertion point, and gives way.
    private func choose(accent: String, in controller: DocumentWindowController) {
        let end = controller.page.selectedRange()
        controller.page.insertText(accent, replacementRange: NSRange(location: end.location - 1, length: 1))
    }

    private func accents(_ controller: DocumentWindowController) {
        write("Dear Rene", in: controller)
        expect(controller.page.selectedRange() == NSRange(location: 9, length: 0), "the insertion point: \(controller.page.selectedRange())")
        choose(accent: "é", in: controller)
        expect(seen(controller) == "Dear René", "an accent for the letter of a held key: \(seen(controller))")
        write(".", in: controller)
        controller.undo()
        let left = seen(controller)
        expect(left == (Look.isClassic ? "" : "Dear "), "one step with its word: \(left)")
        controller.act { $0.key("alt+a"); $0.type("👨‍👩‍👧 e") }
        choose(accent: "è", in: controller)
        expect(seen(controller) == "👨‍👩‍👧 è", "behind a character of several: \(seen(controller))")
        let places: [(name: String, go: (Session) -> Void)] = [
            ("Header", { $0.key("alt+shift+h") }),
            ("Footnote", { $0.key("alt+shift+n") }),
            ("Table", { $0.insertTable(format: 1, columns: 2, rows: 1) }),
        ]
        for (name, go) in places {
            controller.act { $0.show(.document) }
            controller.act(go)
            write("cafe", in: controller)
            choose(accent: "é", in: controller)
            let reading = controller.session.reading
            expect(reading.place.hasPrefix(name) && reading.text.hasSuffix("café"), "in \(reading.place): \(reading.text)")
        }
    }

    /// What is composed is seen in its place and comes into the document at the end.
    private func composing(_ controller: DocumentWindowController) {
        let page = controller.page
        write("Rene", in: controller)
        let before = seen(controller)
        let n = before.utf16.count
        page.setMarkedText("´", selectedRange: NSRange(location: 1, length: 0), replacementRange: Self.nowhere)
        let (marked, selected) = (page.markedRange(), page.selectedRange())
        expect(marked == NSRange(location: n, length: 1) && selected == NSRange(location: n + 1, length: 0), "a dead key: \(marked), \(selected)")
        let there = page.attributedSubstring(forProposedRange: NSRange(location: n - 1, length: 99), actualRange: nil)?.string
        expect(there == "e´" && seen(controller) == before, "it is seen, and not in the document yet: \(there ?? "nothing")")
        page.insertText("é", replacementRange: Self.nowhere)
        expect(seen(controller) == "Reneé" && !page.hasMarkedText(), "and with its letter: \(seen(controller))")
        // An input method may show what it offers in the place of the letter first.
        page.setMarkedText("ê", selectedRange: NSRange(location: 1, length: 0), replacementRange: NSRange(location: n, length: 1))
        page.setMarkedText("ë", selectedRange: NSRange(location: 1, length: 0), replacementRange: page.markedRange())
        page.insertText("ë", replacementRange: page.markedRange())
        expect(seen(controller) == "Reneë", "shown before it is chosen: \(seen(controller))")
        // The keyboard's own, where it is one that has them.
        guard let accent = pressed(14, .maskAlternate), let letter = pressed(14, []) else { return }
        // The window has only just come, and the system may not have given it the keyboard yet.
        page.window?.makeFirstResponder(page)
        page.inputContext?.activate()
        print("      the keyboard is \(NSTextInputContext.current === page.inputContext ? "the page's" : "another's")")
        page.keyDown(with: accent)
        let isDead = page.hasMarkedText()
        page.keyDown(with: letter)
        let typed = seen(controller).dropFirst(5)
        print("      ⌥e and e: \(typed), \(isDead ? "composed" : "not composed")")
        expect(isDead ? typed == "é" : typed.hasSuffix("e"), "⌥e and e: \(typed)")
        page.unmarkText()
    }

    /// Dictation says what it has heard so far, then what it was, and puts a word right that is there.
    private func dictation(_ controller: DocumentWindowController) {
        let page = controller.page
        controller.act { $0.key("alt+a") }
        page.setMarkedText("their", selectedRange: NSRange(location: 5, length: 0), replacementRange: Self.nowhere)
        let there = page.firstRect(forCharacterRange: page.markedRange(), actualRange: nil)
        let isInWindow = page.window?.frame.contains(NSPoint(x: there.minX, y: there.midY)) == true
        expect(there.height > 0 && isInWindow, "what comes in the place of a selection has a place on the screen: \(there)")
        page.setMarkedText("There are too of them", selectedRange: NSRange(location: 21, length: 0), replacementRange: page.markedRange())
        page.insertText("There are too of them", replacementRange: page.markedRange())
        expect(seen(controller) == "There are too of them", "what was heard: \(seen(controller))")
        page.insertText("two", replacementRange: NSRange(location: 10, length: 3))
        expect(seen(controller) == "There are two of them", "a word put right: \(seen(controller))")
        page.insertText("", replacementRange: NSRange(location: 13, length: 8))
        expect(seen(controller) == "There are two", "and some taken out: \(seen(controller))")
        page.insertText("!", replacementRange: NSRange(location: 4_000_000_000_000, length: 1))
        expect(seen(controller) == "There are two!", "a range that is nowhere: \(seen(controller))")
    }

    /// ⌥- and ⌥⇧- are the two dashes, on the keyboards where they are.
    private func dashes(_ controller: DocumentWindowController) {
        let withOption: [CGEventFlags] = [.maskAlternate, [.maskAlternate, .maskShift]]
        for held in withOption {
            guard let key = pressed(27, held), let dash = key.characters, ["–", "—"].contains(dash) else { continue }
            controller.page.keyDown(with: key)
            expect(seen(controller).hasSuffix(dash), "a dash from the keyboard: \(seen(controller))")
        }
    }
}
