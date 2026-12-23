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
        return Session(measurer: Fonts.shared)
    }

    /// Asks as WriteNow does. The way back to a document as WriteThen makes one is a button of
    /// its own: WriteNow has none.
    static func ask(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let alert = NSAlert()
        alert.messageText = "Replace existing WriteThen Default Document with “\(window.title)”?"
        for title in ["Cancel", "Replace"] + (isKept ? ["Restore Original"] : []) { alert.addButton(withTitle: title) }
        alert.beginSheetModal(for: window) { answer in
            do {
                switch answer {
                case .alertSecondButtonReturn: try keep(controller.session)
                case .alertThirdButtonReturn: try restore()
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
