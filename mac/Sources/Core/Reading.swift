import Foundation

/// The text for a screen reader, which finds nothing in what is drawn: the lines round the insertion point
/// (spec/screen.md, "For a screen reader").
public struct Reading: Decodable, Equatable {
    public let text: String
    let start, end: Int
    /// Where the insertion point is: "Page 2", "Footnote 1".
    public let place: String

    public static let nothing = Reading(text: "", start: 0, end: 0, place: "")

    public var selected: NSRange { NSRange(location: start, length: end - start) }

    /// Where each line is, with the break at its end.
    public var lines: [NSRange] {
        var from = 0
        return text.components(separatedBy: "\n").map { line in
            let place = NSRange(location: from, length: line.utf16.count + 1)
            from += place.length
            return from > text.utf16.count ? NSRange(location: place.location, length: place.length - 1) : place
        }
    }

    /// The line with a character, from 0.
    public func line(of character: Int) -> Int { max((lines.firstIndex { $0.location > character } ?? lines.count) - 1, 0) }

    public func part(_ range: NSRange) -> String? { Range(range, in: text).map { String(text[$0]) } }
}
