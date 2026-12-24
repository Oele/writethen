import AppKit
import Core

/// The words Check Spelling knows: the English list, and one of the user's own beside it, with a word on
/// each line, which Load… brings in and which is kept for the next time.
enum WordLists {
    /// Its first line is the name of the file it was. SelfTest keeps it somewhere else.
    static var own = DefaultDocument.file.deletingLastPathComponent().appendingPathComponent("Own Words.txt")
    private static var read: (words: Words, name: String?)?

    /// Both together, read when they are first needed.
    static var words: Words? { lists?.words }
    /// The name of the user's.
    static var name: String? { lists?.name }

    private static var lists: (words: Words, name: String?)? {
        if read == nil, let file = Bundle.main.url(forResource: "english", withExtension: "txt"),
            let english = try? String(contentsOf: file, encoding: .utf8)
        {
            let kept = try? String(contentsOf: own, encoding: .utf8)
            read = (Words(english + "\n" + (kept ?? "")), kept.map { String($0.prefix { $0 != "\n" }.dropFirst(2)) })
        }
        return read
    }

    /// Puts a file in the place of the one there was; how many words it has.
    static func load(_ url: URL) throws -> Int {
        let data = try Data(contentsOf: url)
        let text = String(data: data, encoding: .utf8) ?? String(data: data, encoding: .macOSRoman) ?? ""
        let count = Words.count(text)
        guard count > 0 else {
            let told = "“\(url.lastPathComponent)” is not a list of words, with one word on each line.".said
            throw CocoaError(.fileReadCorruptFile, userInfo: [NSLocalizedDescriptionKey: told])
        }
        try FileManager.default.createDirectory(at: own.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "# \(url.lastPathComponent)\n\(text)".write(to: own, atomically: true, encoding: .utf8)
        read = nil
        return count
    }

    static func removeOwn() throws {
        try FileManager.default.removeItem(at: own)
        read = nil
    }
}
