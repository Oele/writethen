import AppKit
import Core

/// File ▸ Merge… and the documents a letter names (spec/merge.md).
enum Merging {
    /// The files chosen for names that no file beside the letter has.
    private static var chosen: [String: URL] = [:]

    /// The file a letter calls `name`: beside the letter, with or without an extension, or one
    /// chosen before.
    static func file(_ name: String, for controller: DocumentWindowController) -> URL? {
        // WriteNow's names may say where the document is, with colons.
        let last = name.split(separator: ":").last.map(String.init) ?? name
        if let folder = (controller.document as? NSDocument)?.fileURL?.deletingLastPathComponent() {
            let exact = folder.appendingPathComponent(last)
            if FileManager.default.fileExists(atPath: exact.path) { return exact }
            let files = try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)
            let same = { (file: URL) in
                file.deletingPathExtension().lastPathComponent.caseInsensitiveCompare(last) == .orderedSame
            }
            if let file = files?.first(where: same) { return file }
        }
        return chosen[name]
    }

    /// A file's document; nil, after an alert, if it is none.
    static func source(_ file: URL) -> MergeSource? {
        do {
            let data = try Data(contentsOf: file)
            let document = MergeSource.document(data)
            if document.fieldNames != nil { return document }
            guard let text = TextFile.text(data) else {
                throw CocoaError(.fileReadCorruptFile, userInfo: [NSURLErrorKey: file])
            }
            return TextFile.askLineBreaks(file.lastPathComponent).map { .text(text, lineBreaks: $0) }
        } catch {
            NSApp.presentError(error)
            return nil
        }
    }

    /// Asks for a file. (A variable for SelfTest.)
    static var choose: (_ message: String) -> URL? = { message in
        let panel = NSOpenPanel()
        panel.message = message
        return panel.runModal() == .OK ? panel.url : nil
    }

    /// Asks for the data document; its own name stands for it from then on.
    static func chooseData() -> URL? {
        guard let file = choose("Select the Data Document:") else { return nil }
        chosen[file.lastPathComponent] = file
        return file
    }

    /// Runs a merge as far as it goes: the letters, and whether it was stopped; nil if the last
    /// record comes before the first.
    static func run(_ controller: DocumentWindowController, from: Int?, to: Int?) -> (letters: Session, stopped: Bool)? {
        guard let merge = controller.session.merge(from: from, to: to) else { return nil }
        while true {
            switch merge.step() {
            case .done: return (merge.finish(), false)
            case .document(let name, let data):
                var found = file(name, for: controller)
                if found == nil {
                    found = choose(data ? "Select the Data Document “\(name)”:" : "Select the document “\(name)” to include:")
                    chosen[name] = found
                }
                merge.provide(found.flatMap(source))
            case .ask(let message, let before):
                guard let answer = ask(message, before) else { return (merge.finish(), true) }
                merge.answer(answer)
            case .problem(let message):
                if !goOn(message) { return (merge.finish(), true) }
            }
        }
    }

    /// A question of ASK or SET; nil for Stop Merge. (A variable for SelfTest.)
    static var ask: (_ message: String, _ before: String) -> String? = { message, before in
        let alert = NSAlert()
        alert.messageText = message
        for title in ["Continue", "Stop Merge"] { alert.addButton(withTitle: title) }
        let field = NSTextField(string: before)
        field.setFrameSize(NSSize(width: 280, height: field.fittingSize.height))
        field.setAccessibilityLabel(message)
        alert.accessoryView = field
        alert.window.initialFirstResponder = field
        return alert.runModal() == .alertFirstButtonReturn ? field.stringValue : nil
    }

    /// Tells what is wrong in the letter: whether to go on. (A variable for SelfTest.)
    static var goOn: (_ message: String) -> Bool = { message in
        let alert = NSAlert()
        alert.messageText = message
        for title in ["Continue", "Stop Merge"] { alert.addButton(withTitle: title) }
        return alert.runModal() == .alertFirstButtonReturn
    }

    /// Merges, and puts the letters in a new document or prints them.
    static func merge(_ controller: DocumentWindowController, from: Int?, to: Int?, print: Bool) {
        guard let (letters, stopped) = run(controller, from: from, to: to) else { return }
        if !print { return Document.show(letters) }
        guard !stopped, let document = try? Document(letters) else { return }
        document.displayName = controller.document?.displayName
        do {
            // The printer's dialog is modal: the document stays until it is done.
            try document.printOperation(withSettings: [:]).run()
        } catch {
            document.presentError(error)
        }
    }
}
