import CWriteThen

/// The printed pages, in points of the paper, as the document was when they were asked for.
public final class Printed {
    public struct Box {
        public let x, y, width, height: Double
        public let fill: Colour
        public let rules, dotted: [Rect]

        public init(_ rect: Rect, fill: Colour, rules: [Rect] = [], dotted: [Rect] = []) {
            (x, y, width, height) = (rect.x, rect.y, rect.width, rect.height)
            (self.fill, self.rules, self.dotted) = (fill, rules, dotted)
        }

        public var rect: Rect { Rect(x: x, y: y, width: width, height: height) }
    }

    public struct Page {
        public let number: Int
        public let rules: [Rect]
        public let lines: [Line]
        public let boxes: [Box]
    }

    /// `wt_printed_json`.
    private struct About: Decodable {
        let paper: [Double]
        let scale: Double
        let count: Int
    }

    public let paper: [Double]
    public let scale: Double
    private let count: Int
    private let (session, made): (Session, OpaquePointer)
    private(set) var known: [Int: Page] = [:]

    init(_ session: Session) {
        guard let made = wt_printed_new(session.session) else { fatalError("the core gave no pages") }
        (self.session, self.made) = (session, made)
        let about: About = decoded(wt_printed_json(made))
        (paper, scale, count) = (about.paper, about.scale, about.count)
    }

    deinit { wt_printed_free(made) }

    /// Each is read when it is asked for, and the last few are kept: those of a book are tens of megabytes together.
    public var pages: Pages { Pages(printed: self) }

    public struct Pages: RandomAccessCollection {
        let printed: Printed
        public var startIndex: Int { 0 }
        public var endIndex: Int { printed.count }
        public subscript(n: Int) -> Page { printed.page(n) }
    }

    private func page(_ n: Int) -> Page {
        if let page = known[n] { return page }
        let page: Page = read(wt_printed_page_json(made, session.session, UInt32(n)))
        if known.count >= 100 { known = [:] }
        known[n] = page
        return page
    }
}
