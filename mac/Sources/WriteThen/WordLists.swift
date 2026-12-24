import AppKit
import Core

/// The words Check Spelling knows: those of the languages it is to check in, and a list of the user's own beside
/// them, with a word on each line, which Load… brings in and which is kept for the next time.
enum WordLists {
    /// The languages by their own names, with the file each has its words in.
    static let languages = [(code: "en", name: "English", file: "english"), (code: "nl", name: "Nederlands", file: "dutch")]
    private static let key = "SpellingLanguage"

    /// The one the user has chosen, for the next time too; nil is whatever each paragraph is in.
    static var chosen: String? {
        get { UserDefaults.standard.string(forKey: key).flatMap { code in languages.first { $0.code == code }?.code } }
        set { UserDefaults.standard.set(newValue, forKey: key) }
    }

    /// What a pop-up offers, and the number of what is chosen in it.
    static var choices: [String] { ["Automatic"] + languages.map(\.name) }
    static var choice: Int {
        get { (languages.firstIndex { $0.code == chosen } ?? -1) + 1 }
        set { chosen = newValue == 0 ? nil : languages[newValue - 1].code }
    }

    /// Those to check in, that of WriteThen's own texts first: where a text's words do not tell, it counts.
    static var checked: [String] {
        if let chosen { return [chosen] }
        let codes = languages.map(\.code)
        return codes.filter { $0 == Language.code } + codes.filter { $0 != Language.code }
    }

    /// Its first line is the name of the file it was. SelfTest keeps it somewhere else.
    static var own = DefaultDocument.file.deletingLastPathComponent().appendingPathComponent("Own Words.txt")
    /// The lists that were needed, by their language, each with the user's own words.
    private static var read: [String: Words] = [:]
    private static var kept: String?? = nil

    /// The text of the user's list.
    private static var ownText: String? {
        if let kept { return kept }
        let text = try? String(contentsOf: own, encoding: .utf8)
        kept = .some(text)
        return text
    }
    /// The name of the user's.
    static var name: String? { ownText.map { String($0.prefix { $0 != "\n" }.dropFirst(2)) } }

    private static func words(_ language: String) -> Words? {
        if read[language] == nil, let file = languages.first(where: { $0.code == language })?.file,
            let url = Bundle.main.url(forResource: file, withExtension: "txt"),
            let list = try? String(contentsOf: url, encoding: .utf8)
        {
            read[language] = Words(list + "\n" + (ownText ?? ""))
        }
        return read[language]
    }

    /// Gives a document the words of the first language, and those of another if they are here already or if the
    /// paragraph with the insertion point, or one `anywhere`, is not in that one. Whether there are any.
    static func give(_ session: Session, anywhere: Bool) -> Bool {
        var lists: [Words] = []
        for language in checked where lists.isEmpty || read[language] != nil || session.isInAnotherLanguage(anywhere: anywhere) {
            guard let words = words(language) else { continue }
            lists.append(words)
            session.setWords(lists)
        }
        return !lists.isEmpty
    }

    /// Whether there is a language whose words were not needed yet.
    static var isOneLeft: Bool { checked.contains { read[$0] == nil } }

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
        (read, kept) = ([:], nil)
        return count
    }

    static func removeOwn() throws {
        try FileManager.default.removeItem(at: own)
        (read, kept) = ([:], nil)
    }
}
