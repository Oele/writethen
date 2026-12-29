import AppKit
import Core

/// What somebody meets in the first weeks: a letter that came with a message, files of an old Macintosh, a picture from
/// a browser, and a page seen before it is printed.
extension SelfTest {
    func firstWeeks() throws {
        try cameWithALetter()
    }

    private func fresh(_ text: String) throws -> (Document, DocumentWindowController) {
        let document = try NSDocumentController.shared.openUntitledDocumentAndDisplay(true) as! Document
        let controller = document.windowControllers.first as! DocumentWindowController
        type(text, in: controller)
        return (document, controller)
    }

    /// Opens a file by the way of the Finder and of File ▸ Open….
    private func open(_ file: URL) -> (Document, DocumentWindowController)? {
        var end: Error??
        var opened: Document?
        NSDocumentController.shared.openDocument(withContentsOf: file, display: true) { document, _, error in
            (opened, end) = (document as? Document, .some(error))
        }
        wait { end != nil }
        guard let opened, let controller = opened.windowControllers.first as? DocumentWindowController else {
            expect(false, "\(file.lastPathComponent) opens: \(String(describing: end))")
            return nil
        }
        return (opened, controller)
    }

    /// A folder of this test's own, empty.
    private func place(_ name: String) throws -> URL {
        let place = folder.appendingPathComponent(name, isDirectory: true)
        try? FileManager.default.removeItem(at: place)
        try FileManager.default.createDirectory(at: place, withIntermediateDirectories: true)
        return place
    }

    /// Opened out of a message, a file lies in a folder where nobody finds it again: Save asks where to put it.
    private func cameWithALetter() throws {
        let place = FileManager.default.temporaryDirectory.appendingPathComponent("With a letter", isDirectory: true)
        try? FileManager.default.removeItem(at: place)
        try FileManager.default.createDirectory(at: place, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: place) }
        let (written, _) = try fresh("Came with a letter")
        defer { written.close() }
        for format in [Document.Format.writeNow, .word] {
            let file = place.appendingPathComponent("invitation." + (format == .word ? "docx" : "wn"))
            try written.data(ofType: format.rawValue).write(to: file)
            let before = try Data(contentsOf: file)
            guard let (document, controller) = open(file) else { continue }
            defer { document.close() }
            type("Mine. ", in: controller)
            document.save(nil)
            wait { controller.window?.attachedSheet != nil || !document.isDocumentEdited }
            wait()
            let panel = controller.window?.attachedSheet as? NSSavePanel
            let there = panel?.directoryURL?.resolvingSymlinksInPath().path ?? ""
            expect(panel != nil, "\(file.lastPathComponent) of a message: Save asks where to put it")
            expect(there.hasSuffix("/Documents"), "among the user's documents: \(there)")
            let name = panel?.nameFieldStringValue ?? ""
            expect(name.hasPrefix("invitation") && !name.contains("copy"), "with its name: \(name)")
            panel?.cancel(nil)
            wait { controller.window?.attachedSheet == nil }
            expect(try Data(contentsOf: file) == before && document.isDocumentEdited, "and until then nothing is saved")
            // Once it has a place it goes on there.
            let kept = try self.place("letters kept").appendingPathComponent(file.lastPathComponent)
            var end: Error??
            document.save(to: kept, ofType: format.rawValue, for: .saveAsOperation) { end = .some($0) }
            wait { end != nil }
            type("More. ", in: controller)
            document.save(nil)
            wait { !document.isDocumentEdited }
            expect(!document.isDocumentEdited && document.fileURL == kept, "saved elsewhere it stays there")
        }
    }
}
