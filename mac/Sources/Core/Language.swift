import CWriteThen
import Foundation

/// The language that WriteThen's own texts are shown in. They are written in English in the program, and looked up in
/// the core's table (i18n/) by the functions that put them on the screen: the ones that make menus, labels, buttons,
/// alerts and what a screen reader is told. What a user wrote, such as a file's name, is no text of WriteThen's.
public enum Language: Sendable {
    public struct Named: Decodable, Sendable { public let code, name: String }

    /// Those there are, English first, each by its own name.
    public static let all: [Named] = decoded(wt_languages_json())

    public private(set) static var code = "en"

    /// Shows texts in the language of a code such as "nl" or "nl-BE" from now on; English where there is no table.
    public static func use(_ code: String) {
        let short = code.prefix { $0 != "-" && $0 != "_" }.lowercased()
        self.code = all.first { $0.code == short }?.code ?? "en"
        wt_set_language(self.code, true)
    }

    /// For numbers and dates. English ones are as the Mac's region has them.
    public static var locale: Locale { code == "en" || Locale.current.identifier.hasPrefix(code) ? .current : Locale(identifier: code) }

    /// Whether a text is one of WriteThen's in English while another language is chosen. (For the self-test.)
    public static func isEnglish(_ text: String) -> Bool { taken(wt_say(text, "")).map { $0 != text } ?? false }

    fileprivate static func said(_ text: String, _ context: String) -> String {
        if code == "en" || !text.contains(where: \.isLetter) && context.isEmpty { return text }
        return taken(wt_say(text, context)) ?? text
    }
}

extension Double {
    /// A number as it is shown: 2.5, or 2,5.
    public var said: String { String(format: "%g", self).numberSaid }

    /// What was typed: a point and a comma mean the same.
    public init?(typed text: String) {
        self.init(text.trimmingCharacters(in: .whitespaces).replacingOccurrences(of: ",", with: "."))
    }
}

extension String {
    /// A number written with a decimal point, as it is shown.
    public var numberSaid: String { replacingOccurrences(of: ".", with: ".".said(as: "decimals")) }

    /// A text of WriteThen's as it is shown.
    public var said: String { Language.said(self, "") }

    /// The same for a word that has more than one meaning (i18n/README.md).
    public func said(as context: String) -> String { Language.said(self, context) }
}
