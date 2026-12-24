import AppKit
import Core

/// File ▸ Save As Default Document (spec/export.md): what a new document starts with.
enum DefaultDocument {
    /// SelfTest keeps it somewhere else.
    static var file = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        .appendingPathComponent("WriteThen", isDirectory: true)
        .appendingPathComponent("WriteThen Default Document.wn")

    private static var isKept: Bool { FileManager.default.fileExists(atPath: file.path) }

    /// A new document's session: after the default document, or as WriteThen makes one.
    static func session() -> Session {
        if let kept = try? Data(contentsOf: file), let made = Session(startingWith: kept, measurer: Fonts.shared) {
            return made
        }
        return Session(measurer: Fonts.shared, region: Kept.region)
    }

    /// A text file's, which looks as a new one would.
    static func session(text: String, lineBreaks: Bool) -> Session {
        if let kept = try? Data(contentsOf: file),
            let made = Session(text: text, lineBreaks: lineBreaks, like: kept, measurer: Fonts.shared) {
            return made
        }
        return Session(text: text, lineBreaks: lineBreaks, measurer: Fonts.shared, region: Kept.region)
    }

    /// Asks as WriteNow does, or in Modern in words that say what it is. The way back to a document as WriteThen makes one is a button of
    /// its own: WriteNow has none.
    static func ask(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let classic = Look.isClassic
        let question = classic ? "Replace existing WriteThen Default Document with “\(window.title)”?"
            : "Do you want every new document to begin like “\(window.title)”, with all its words?"
        let more = classic ? nil
            : isKept ? "Now they begin like the document for which you chose this before."
            : "Its styles, paper and margins go with it. Choose this command once more to begin empty again."
        let buttons = classic ? ["Cancel", "Replace"] : ["Begin Like This", "Cancel"]
        let back = !isKept ? [] : [classic ? "Restore Original" : "Begin Empty Again"]
        Question.ask(question, more: more, buttons + back, on: window) { answer in
            do {
                switch answer {
                case classic ? 1 : 0: try keep(controller.session)
                case 2: try restore()
                default: break
                }
            } catch {
                // After the sheet: the alert is a sheet too.
                RunLoop.main.perform { controller.presentError(error) }
            }
        }
    }

    static func keep(_ session: Session) throws {
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        try session.defaultDocument.write(to: file, options: .atomic)
    }

    static func restore() throws { try FileManager.default.removeItem(at: file) }
}
