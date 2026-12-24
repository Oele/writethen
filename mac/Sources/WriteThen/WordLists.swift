import AppKit
import Core

/// The words Check Spelling knows: those of the language it is to check in, and a list of the user's own beside
/// them, with a word on each line, which Load… brings in and which is kept for the next time.
enum WordLists {
    /// The languages by their own names, with the file each has its words in.
    static let languages = [(code: "en", name: "English", file: "english"), (code: "nl", name: "Nederlands", file: "dutch")]
    private static let key = "SpellingLanguage"

    /// The one the user has chosen, for the next time too, nil before that.
    static var chosen: String? {
        get { UserDefaults.standard.string(forKey: key).flatMap { code in languages.first { $0.code == code }?.code } }
        set { UserDefaults.standard.set(newValue, forKey: key) }
    }

    /// The one to check in: that of WriteThen's own texts until the user has chosen.
    static var language: String { languages[number].code }
    /// Its number among them, for a pop-up.
    static var number: Int { languages.firstIndex { $0.code == chosen ?? Language.code } ?? 0 }

    /// Its first line is the name of the file it was. SelfTest keeps it somewhere else.
    static var own = DefaultDocument.file.deletingLastPathComponent().appendingPathComponent("Own Words.txt")
    private static var read: (words: Words, name: String?, language: String)?

    /// Both together, read when they are first needed.
    static var words: Words? { lists?.words }
    /// The name of the user's.
    static var name: String? { lists?.name }

    private static var lists: (words: Words, name: String?, language: String)? {
        let (language, _, name) = languages[number]
        if read?.language != language, let file = Bundle.main.url(forResource: name, withExtension: "txt"),
            let list = try? String(contentsOf: file, encoding: .utf8)
        {
            let kept = try? String(contentsOf: own, encoding: .utf8)
            read = (Words(list + "\n" + (kept ?? "")), kept.map { String($0.prefix { $0 != "\n" }.dropFirst(2)) }, language)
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
