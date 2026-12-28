// What the core says a window shows, prints and has set: its JSON (see writethen.h) as values. What is not Decodable is
// read by Fast.swift.

public struct Rect: Decodable, Equatable {
    public var x, y, width, height: Double

    public init(x: Double, y: Double, width: Double, height: Double) {
        (self.x, self.y, self.width, self.height) = (x, y, width, height)
    }

    public var right: Double { x + width }
    public var bottom: Double { y + height }

    public func contains(x: Double, y: Double) -> Bool { x >= self.x && x < right && y >= self.y && y < bottom }
}

/// Red, green and blue, 16 bits each.
public struct Colour: Decodable, Equatable {
    public let red, green, blue: UInt16

    public init(red: UInt16, green: UInt16, blue: UInt16) {
        (self.red, self.green, self.blue) = (red, green, blue)
    }

    public init(from decoder: Decoder) throws {
        var parts = try decoder.unkeyedContainer()
        red = try parts.decode(UInt16.self)
        green = try parts.decode(UInt16.self)
        blue = try parts.decode(UInt16.self)
    }
}

/// The Color palette (`wt_palette_json`): its colours in rows of eight, and the present one, which need
/// not be among them.
public struct Palette: Decodable {
    public struct Entry: Decodable {
        public let color: Colour
        public let name: String
    }

    public static let columns = 8
    public let colors: [Entry]
    public let now: Entry
}

public struct Piece: Decodable {
    public struct Graphic: Decodable {
        public let id: Int
        /// Top, left, bottom and right, from where the picture stands.
        public let frame, picture: [Double]
    }

    public let x: Double
    public let text: String
    /// Its width where that is not the text's own: a word of a justified line and the space after it.
    public let width: Double?
    /// Where its words stand, if that is not where the characters' own widths put them, as with Fractional
    /// Widths off: for each its place in `text`, in UTF-16, how far right of `x` it starts, and how much
    /// further apart than they are wide its characters are drawn. A fourth number is how many times as wide as
    /// the font has them they are drawn, before that.
    public let words: [[Double]]?
    public let font: String
    public let size: Int
    public let style: FontStyle
    public let color: Colour
    /// How many points it is raised.
    public let vertical: Double
    /// 0 none, 1 single, 2 double, 3 thick, 4 gray, 5 charcoal, 6 dashed, 7 dotted.
    public let underline: Int
    public let strike: Bool
    public let graphic: Graphic?

    public var fontKey: FontKey { FontKey(name: font, size: size, style: style) }

    /// The words to draw, each with its x, how much further apart its characters are drawn, and how much wider.
    public var spread: [(text: String, x: Double, by: Double, wide: Double)] {
        guard let words else { return [(text, x, 0, 1)] }
        let letters = text.utf16
        // Where a word ends, the next one begins.
        var from = letters.index(letters.startIndex, offsetBy: Int(words.first?.first ?? 0))
        return words.indices.map { n in
            let more = n + 1 < words.count ? Int(words[n + 1][0]) - Int(words[n][0]) : letters.count
            let end = letters.index(from, offsetBy: more, limitedBy: letters.endIndex) ?? letters.endIndex
            defer { from = end }
            return (String(text[from..<end]), x + words[n][1], words[n][2], words[n].count > 3 ? words[n][3] : 1)
        }
    }
}

/// A picture as it was made, in its own points: layers to draw over each other as they come.
public struct Picture: Decodable {
    public struct Layer: Decodable {
        /// Text on the baseline `y`, stretched from `x` and `y` on.
        public struct Text: Decodable {
            public let x, y, across, down: Double
            /// Whether it turns what is below it into its opposite; it is white then.
            public let inverts: Bool
            /// Top, left, bottom and right of what shows of it; nil for all.
            public let clip: [Double]?
            public let pieces: [Piece]
        }

        /// Left, top, width and height of its pixels, if it has any: to draw, or to turn what is below them into
        /// its opposite.
        public let paint, invert: [Int]?
        public let text: Text?
    }

    public let width, height: Int
    /// How many pixels a point needs for all that is in it to show.
    public let density: Double
    public let layers: [Layer]
}

/// The pictures on the clipboard or in the document, by their numbers, and the one that is alone on the
/// clipboard, if one is.
public struct Pictures: Decodable {
    public enum Place: Int32 { case clipboard, document }
    public let ids: [Int]
    public let alone: Piece.Graphic?
}

/// RTF with its pictures as files beside it, as macOS has it in an RTFD package.
public struct PackagedText: Decodable {
    public let rtf: String
    public let files: [Piece.Graphic]
}

public struct Line {
    public struct Icon {
        public enum Marker: String {
            case header, footer, footnote, page, date, time, hyphen
        }
        public let marker: Marker
        public let x, y: Double
    }

    public struct Invisible {
        public enum Kind: String { case space, tab, paragraph }
        public let kind: Kind
        public let x, y, width, height: Double
    }

    public let top, height, baseline: Double
    public let pieces: [Piece]
    public let icons: [Icon]?
    public let invisibles: [Invisible]?
}

/// What a document's window shows (`wt_view_json`), in points from the view's top left.
public struct View {
    public enum Kind: String { case document, headerfooter, footnotes }

    public struct Fill {
        public let rect: Rect
        public let color: Colour
    }

    /// What Show Invisibles shows besides the signs in the lines, by its place on the paper.
    public struct Guide {
        public enum Kind: String {
            /// A side of the area that the printer reaches: every other pixel black.
            case edge
            /// Where the header ends or the footer begins: every fourth one.
            case band
            /// Along the first two rows of what is kept on one page: points down, 8 pixels apart.
            case from
            /// Along its last two rows: points up.
            case to
        }
        public let kind: Kind
        public let rect: Rect

        /// The dots of all but an `edge`, each a pixel.
        public var dots: [Rect] {
            let dot = { (x: Double, y: Double) in Rect(x: x, y: y, width: 1, height: 1) }
            let end = rect.x + rect.width
            if kind == .band { return stride(from: rect.x, to: end, by: 4).map { dot($0, rect.y) } }
            let (wide, tip) = kind == .from ? (rect.y, rect.y + 1) : (rect.y + 1, rect.y)
            return stride(from: (rect.x / 8).rounded(.down) * 8, to: end, by: 8)
                .flatMap { [dot($0 + 3, wide), dot($0 + 4, tip), dot($0 + 5, wide)] }
                .filter { $0.x >= rect.x && $0.x < end }
        }
    }

    public struct Bar {
        public let rect: Rect
        public let footer, even, odd: Bool
    }

    public struct Chosen {
        public struct Handle {
            public enum Kind: String { case right, bottom, corner, inside }
            public let kind: Kind
            public let rect: Rect
        }
        public let frame: Rect
        public let handles: [Handle]

        /// The handles as they show, each with its place for the core: where the page is smaller than on paper they
        /// are as large as there, for the hand, and stay at the frame's edge.
        public func handles(at zoom: Double) -> [(kind: Handle.Kind, rect: Rect, core: Rect)] {
            let grown = max(1 / zoom, 1)
            return handles.map {
                let (r, width, height) = ($0.rect, $0.rect.width * grown, $0.rect.height * grown)
                let x = r.x + (r.width - width) / ($0.kind == .bottom ? 2 : 1)
                let y = r.y + (r.height - height) / ($0.kind == .right ? 2 : 1)
                return ($0.kind, Rect(x: x, y: y, width: width, height: height), r)
            }
        }
    }

    public let view: Kind
    public let lines, decorations: [Line]
    public let highlight, pages, rules, dotted: [Rect]
    public let caret: Rect?
    public let guides: [Guide]
    public let bars: [Bar]
    public let fills: [Fill]
    /// Where a line between two columns of a table can be taken and dragged, in today's habits.
    public let columns: [Rect]
    public let chosen: Chosen?
    /// Whether anything is selected, though it may not be among what is shown.
    public let selected: Bool
    public let scroll: Double
    public let alert: String?
    public let palette: Bool
    /// How far it can be scrolled: to the right and the bottom of everything in it, with the band after the last page as
    /// between two. It is asked for many times, and a book has hundreds of pages: it is worked out once.
    public let size: (width: Double, height: Double)

    /// Whether the alert asks for OK or Cancel; the others only tell something.
    public var alertCancels: Bool { alert?.contains("delete") ?? false }

    /// What is after the last page, as between two.
    public var band: Double { Self.band(bars) }
    private static func band(_ bars: [Bar]) -> Double { bars.isEmpty ? 10 : 0 }

    static func size(_ pages: [Rect], _ bars: [Bar]) -> (width: Double, height: Double) {
        let places = [pages, bars.map(\.rect)].joined()
        return (places.map(\.right).max() ?? 0, (places.map(\.bottom).max() ?? 0) + band(bars))
    }

    /// The pages that reach between `top` and `bottom`: the core gives the lines and all else of the
    /// pages in the window only.
    public func pages(from top: Double, to bottom: Double) -> [Int] {
        pages.indices.filter { pages[$0].y < bottom && pages[$0].bottom > top }
    }
}

/// What the menus check and the ruler shows (`wt_format_json`).
public struct Format: Decodable {
    public struct Tab: Decodable, Equatable {
        public let at: Double
        /// 0 left, 1 centre, 2 right, 3 decimal.
        public let kind: Int
    }

    public struct Ruler: Decodable, Equatable {
        /// Where the ruler's 0 is in the view; its other places are points from there.
        public let origin: Double
        public let width, left, first, right: Double
        /// 0 left, 1 justified, 2 centred, 3 right.
        public let alignment: Int
        public let spacing: Double
        public let fixed: Bool
        /// The scale has a number every so many points, and this many ticks from one to the next,
        /// each at the whole point below its place.
        public let number: Double
        public let ticks: Int
        /// What is dragged goes to the nearest of these, and then to the whole point below.
        public let step: Double
        public let tabs: [Tab]
    }

    public let font: String
    public let size: Int
    public let style: FontStyle
    public let underline: Int
    public let strike: Bool
    public let vertical: Double
    public let color: Colour
    public let ruler: Ruler
}

/// Where Print Preview's pages lie (`wt_preview_json`), in pixels of the room asked for.
public struct PreviewPages: Decodable {
    public struct Page: Decodable {
        /// Counted from 0.
        public let page: Int
        public let rect: Rect
        /// The box with its number.
        public let label: Rect?
    }

    public let pages: [Page]
    /// The empty halves of the first and the last spread.
    public let blanks: [Rect]
    /// The first row shown, how many there are, and how many show at once.
    public let row, rows, visible: Int
    /// The first page shown.
    public let first: Int
}

/// The Custom menu's styles (`wt_styles_json`).
public struct Styles: Decodable {
    public struct Key: Decodable {
        public let key: Int
        public let label: String
        /// Another style has it.
        public let taken: Bool?
        /// In today's habits, the command that a style with this key takes it from, in English.
        public let from: String?
    }

    public struct Style: Decodable {
        public let number: Int
        public let name: String
        public let depth: Int?
        public let checked: Bool
        public let key: Key?
    }

    public struct Dialog: Decodable {
        public enum Kind: String, Decodable { case paragraph, character }
        public let kind: Kind
        public let name: String
        public let editing: Bool
        /// Whether the name cannot be changed.
        public let fixed: Bool
        public let affects: [Bool]?
        /// `number` is the edited style's, 0 for a new one; `bases` are the styles that it can be based on.
        public let number, key, next, based_on: Int
        public let bases: [Int]
        public let transparent, marker: Bool
        public let definition: [String?]
    }

    public struct List: Decodable {
        public struct Row: Decodable {
            public let number: Int
            public let name: String
            public let depth: Int
        }
        public let rows: [Row?]
        public let selected: Int
        public let deletable: Bool
        public let definition: [String?]
    }

    /// What the two pop-ups at the bottom of the window show, in a document with a style of its own:
    /// the names of the paragraph's style and of the character style, empty for none.
    public struct Shown: Decodable { public let paragraph, character: String }

    public let paragraph, character: [Style]
    /// Whether one of them has the key, as "⌘5" or "F6".
    public func have(_ key: String) -> Bool { (paragraph + character).contains { $0.key?.label == key } }
    public let bar: Shown?
    public let dialog: Dialog?
    public let list: List?
}

/// The space above and below the selected paragraphs, in points, and whether there is none between those of the same
/// style (`wt_paragraph_space_json`); nil for what differs between them.
public struct ParagraphSpace: Decodable, Equatable {
    public let above, below: Double?
    public let none: Bool?

    public init(above: Double?, below: Double?, none: Bool?) { (self.above, self.below, self.none) = (above, below, none) }
}

/// What Edit ▸ Count… shows (`wt_count_json`).
public struct Count: Decodable {
    /// What was counted: the selection or, without one, what the view shows.
    public enum Counted: String, Decodable { case document, headers, footnotes, selection }
    public let of: Counted
    public let words, characters, paragraphs: Int
    public let characters_per_word, words_per_paragraph: String
}

/// The Find/Replace window's check boxes.
public struct FindOptions: OptionSet, Decodable {
    public let rawValue: Int
    public init(rawValue: Int) { self.rawValue = rawValue }

    public static let backward = FindOptions(rawValue: 1)
    public static let wrapAround = FindOptions(rawValue: 2)
    public static let wholeWord = FindOptions(rawValue: 4)
    public static let matchCase = FindOptions(rawValue: 8)
}

/// What the Find/Replace window has (`wt_find_json`).
public struct FindState: Decodable {
    public let find, replace: String
    public let options: FindOptions
}

/// What the Check Spelling window shows (`wt_spelling_json`).
public struct SpellingState: Decodable {
    public let open: Bool
    /// Nothing was done in the text since: opening it goes on checking, and so does Return in Modern.
    public let next: Bool
    /// The check has begun by itself, and nothing was done since: typing goes on where the insertion point was.
    public let began: Bool
    public let check_after_replace: Bool
    public let guesses: [String]
    /// How many of the guesses are dimmed, from the first.
    public let dimmed: Int
    /// Stands in the guesses' place.
    public let message: String?
}
