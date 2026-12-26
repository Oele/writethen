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

    /// What was left behind, or open when WriteThen restarted, has yet to be opened. As long as that is so AppKit opens no empty document beside it.
    private(set) static var isWaiting = false

    /// Told when all that comes back has done so.
    static let didLook = Notification.Name("WriteThenDidLookForCopies")

    private static let nextTime = "OpenNextTime"
    private static var again: [URL] = []

    /// WriteThen restarts by itself, for a new version. These files open again then, the first one in front, also where
    /// macOS closes the windows for good when a program quits.
    static func openNextTime(_ files: [URL]) { UserDefaults.standard.set(files.map(\.path), forKey: nextTime) }

    private static var looked = false
    /// Everything that comes back has done so.
    static var hasLooked: Bool { looked && !isWaiting }

    /// What comes before that, in either order.
    private static var awaited: Set = [
        NSApplication.didFinishRestoringWindowsNotification, NSApplication.didFinishLaunchingNotification,
    ]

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

    /// After a crash macOS may open the windows of the last time by itself, from these copies too. What it
    /// left is opened when it is done, and not before WriteThen has started: there may be something to ask.
    static func start() {
        again = (UserDefaults.standard.stringArray(forKey: nextTime) ?? []).map { URL(fileURLWithPath: $0) }
        // Once: a document that stops WriteThen does not do so at every start.
        UserDefaults.standard.removeObject(forKey: nextTime)
        isWaiting = !again.isEmpty || !UnsavedCopy.left(in: folder).readable.isEmpty
        for name in awaited {
            _ = NotificationCenter.default.addObserver(forName: name, object: nil, queue: .main) { _ in
                awaited.remove(name)
                if awaited.isEmpty { look() }
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 5) { look() }
    }

    private static func look() {
        guard !looked else { return }
        looked = true
        openAgain {
            bringBack {
                defer { NotificationCenter.default.post(name: didLook, object: nil) }
                guard isWaiting else { return }
                isWaiting = false
                // Nothing of it could be read, or it was given up.
                if NSDocumentController.shared.documents.isEmpty { NSDocumentController.shared.newDocument(nil) }
            }
        }
    }

    /// One after the other, so that the front one comes in front. macOS may have opened them already.
    private static func openAgain(then: @escaping () -> Void) {
        guard let file = again.popLast() else { return then() }
        let documents = NSDocumentController.shared
        guard documents.document(for: file) == nil, FileManager.default.fileExists(atPath: file.path) else {
            return openAgain(then: then)
        }
        documents.openDocument(withContentsOf: file, display: true) { _, _, _ in openAgain(then: then) }
    }

    /// Opens every copy whose program is gone, and says when all of them are open.
    static func bringBack(then: @escaping () -> Void = {}) {
        let documents = NSDocumentController.shared
        let opening = DispatchGroup()
        defer { opening.notify(queue: .main, execute: then) }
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
            opening.enter()
            documents.reopenDocument(for: file, withContentsOf: url, display: true) { document, _, _ in
                defer { opening.leave() }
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
