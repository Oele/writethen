import Foundation

/// The text for a screen reader, which finds nothing in what is drawn: the lines round the insertion point
/// (spec/screen.md, "For a screen reader").
public struct Reading: Decodable, Equatable {
    public let text: String
    let start, end: Int
    /// Where the insertion point is: "Page 2", "Footnote 1".
    public let place: String
    /// Where each line begins, as only a paragraph has a break at its end; nil if every line has (`setReads`).
    let begins: [Int]?

    private enum CodingKeys: String, CodingKey {
        case text, start, end, place
        case begins = "lines"
    }

    public static let nothing = Reading(text: "", start: 0, end: 0, place: "", begins: [0])

    public var selected: NSRange { NSRange(location: start, length: end - start) }

    private var starts: [Int] { begins ?? [0] + text.utf16.enumerated().filter { $0.element == 10 }.map { $0.offset + 1 } }

    /// Where each line is, with the break at its end if it has one.
    public var lines: [NSRange] {
        let starts = starts
        return zip(starts, starts.dropFirst() + [text.utf16.count]).map { NSRange(location: $0, length: $1 - $0) }
    }

    /// The line with a character, from 0.
    public func line(of character: Int) -> Int { max((starts.firstIndex { $0 > character } ?? starts.count) - 1, 0) }

    public func part(_ range: NSRange) -> String? { Range(range, in: text).map { String(text[$0]) } }
}

extension Format {
    /// How letters look now in what differs from `before`, as the web page says it too (`web/page/reader.js`); nil if
    /// nothing does.
    public func looks(since before: Format) -> String? {
        let styles: [(String, FontStyle)] = [
            ("Bold", .bold), ("Italic", .italic), ("Outline", .outline), ("Shadow", .shadow), ("Condense", .condense),
            ("Extend", .extend),
        ]
        let turned = { (name: String, on: Bool) in (on ? "\(name) on" : "\(name) off").said(as: "looks") }
        var looks = styles.filter { before.style.contains($0.1) != style.contains($0.1) }
            .map { turned($0.0, style.contains($0.1)) }
        if before.strike != strike { looks.append(turned("Strike Thru", strike)) }
        if before.underline != underline { looks.append(turned("Underline", underline > 0)) }
        if before.vertical != vertical {
            looks.append((vertical > 0 ? "Superscript" : vertical < 0 ? "Subscript" : "No superscript or subscript").said)
        }
        if before.font != font { looks.append(font) }
        if before.size != size { looks.append("\(size) point".said) }
        if before.ruler.alignment != ruler.alignment {
            let names = ["Align left", "Justify", "Centre", "Align right"]
            if names.indices.contains(ruler.alignment) { looks.append(names[ruler.alignment].said) }
        }
        return looks.isEmpty ? nil : looks.joined(separator: ", ")
    }
}

/// The ruler by the keys (spec/screen.md): where a key takes what is on it.
extension Format.Ruler {
    /// Where something let go at `place` comes to stand, as the core does it.
    public func stepped(_ place: Double) -> Double { ((place / step).rounded() * step).rounded(.down) }

    /// Something moved by one of the steps of a drag, or by a point, up (1) or down (-1), and not off the scale.
    public func moved(_ place: Double, by way: Double, freely: Bool) -> Double {
        let to = freely ? place + way : (((place / step).rounded() + way) * step).rounded(.down)
        return min(max(to, 0), width)
    }

    /// Where a new tab comes: behind the last one, on the next number.
    public var nextTab: Double {
        let last = tabs.reduce(left) { max($0, $1.at) }
        return stepped(min(((last / number).rounded(.down) + 1) * number, width))
    }

    /// A place as the scale has it: 1.25.
    public func inNumbers(_ place: Double) -> Double { (place / number * 100).rounded() / 100 }
}
