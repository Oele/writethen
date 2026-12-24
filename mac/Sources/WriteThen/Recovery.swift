import AppKit
import Core

/// What was not saved comes back after a crash, a power cut or a kill. AppKit has this as "autosaving
/// elsewhere": it says when a copy is due (`Document.autosave`) and opens a document from one. Where the
/// copies are, and which of them were left behind, is WriteThen's (`UnsavedCopy`).
enum Recovery {
    /// SelfTest keeps them somewhere else.
    static var folder = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        .appendingPathComponent("WriteThen/Unsaved", isDirectory: true)

    /// In seconds, from the first change that is not in the copy: there is one this often while someone
    /// goes on typing.
    static let delay = 5.0

    /// The copies are written here, so that nobody waits for the disk.
    static let disk = DispatchQueue(label: "org.writethen.unsaved", qos: .utility)

    private(set) static var looked = false

    /// WriteThen ends, and AppKit closes what is still open. Whoever quits was asked before that, and what he gave
    /// up is closed by then. So if macOS ends WriteThen without asking, the copies stay for the next start.
    private(set) static var isEnding = false

    /// Everything that is still changed gets its last copy.
    static func end() {
        for case let document as Document in NSDocumentController.shared.documents where document.session.changed {
            document.autosave(withImplicitCancellability: false) { _ in }
        }
        isEnding = true
        disk.sync {}
    }

    /// Something was left behind, and is to be opened soon.
    static var isWaiting: Bool { !looked && !UnsavedCopy.left(in: folder).readable.isEmpty }

    /// After a crash macOS may open the windows of the last time by itself, from these copies too. What it
    /// left is opened when it is done, which it tells before or after the application has started.
    static func start() {
        let once = {
            guard !looked else { return }
            looked = true
            bringBack()
        }
        let done = NSApplication.didFinishRestoringWindowsNotification
        _ = NotificationCenter.default.addObserver(forName: done, object: nil, queue: .main) { _ in once() }
        DispatchQueue.main.asyncAfter(deadline: .now() + 5) { once() }
    }

    /// Opens every copy whose program is gone.
    static func bringBack() {
        let documents = NSDocumentController.shared
        let left = UnsavedCopy.left(in: folder)
        for (url, about) in left.readable {
            // Without this a document that stops WriteThen would stop it at every start.
            if UnsavedCopy.isTried(url) {
                let answer = Question.ask(UnsavedCopy.triedMessage(about.name), ["Try Again", "Discard", "Cancel"])
                if answer == 1 { UnsavedCopy.remove(url) }
                guard answer == 0 else { continue }
            }
            UnsavedCopy.trying(url, true)
            let file = about.file?.same
            // macOS may have opened the file as it was saved.
            if let file, let there = documents.document(for: file) as? Document, !there.session.changed { there.close() }
            documents.reopenDocument(for: file, withContentsOf: url, display: true) { document, _, _ in
                if document != nil { return }
                UnsavedCopy.trying(url, false)
                tell(about.name, url)
            }
        }
        for (name, url) in left.strange { tell(name, url) }
    }

    /// It stays for a version that can read it, unless the user does not want it.
    private static func tell(_ name: String, _ url: URL) {
        if Question.ask(UnsavedCopy.strangeMessage(name), ["OK", "Discard"]) == 1 { UnsavedCopy.remove(url) }
    }
}
