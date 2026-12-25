import Foundation

/// Reads the JSON of what is drawn, with its members in the order that the core writes them in: a view comes after every
/// key that is typed, and the printed pages of a book are tens of megabytes. JSONDecoder, with which all else is read, takes
/// many times as long. A test compares the two (`SessionTests`).
struct FastJSON {
    struct Wrong: Error {}

    private var at: UnsafePointer<UInt8>

    /// `text` ends with a zero, and stays where it is meanwhile.
    init(_ text: UnsafePointer<CChar>) { at = UnsafeRawPointer(text).assumingMemoryBound(to: UInt8.self) }

    // MARK: Objects and arrays

    private func isNext(_ sign: Unicode.Scalar) -> Bool { at.pointee == UInt8(ascii: sign) }

    private mutating func take(_ sign: Unicode.Scalar) -> Bool {
        guard isNext(sign) else { return false }
        at += 1
        return true
    }

    private mutating func need(_ sign: Unicode.Scalar) throws { if !take(sign) { throw Wrong() } }

    mutating func open() throws { try need("{") }
    mutating func close() throws { try need("}") }

    /// Whether the next member of an object has this name; it goes to its value then.
    mutating func has(_ name: StaticString) -> Bool {
        let from = isNext(",") ? at + 1 : at
        let (end, count) = (from + 1 + name.utf8CodeUnitCount, name.utf8CodeUnitCount)
        guard from.pointee == UInt8(ascii: "\""), strncmp(from + 1, name.utf8Start, count) == 0, end[0] == UInt8(ascii: "\"")
        else { return false }
        at = end + 2
        return true
    }

    private mutating func go(to name: StaticString) throws { if !has(name) { throw Wrong() } }

    @inline(__always)
    mutating func array<Value>(_ value: (inout FastJSON) throws -> Value) throws -> [Value] {
        try need("[")
        if take("]") { return [] }
        var all: [Value] = []
        repeat {
            // Rust writes one behind each comma of some.
            _ = take(" ")
            all.append(try value(&self))
        } while take(",")
        try need("]")
        return all
    }

    // MARK: Values

    /// The powers of ten that a Double has as they are.
    private static let tens: [Double] = (0...15).map { pow(10, Double($0)) }

    mutating func number() throws -> Double {
        let start = at
        let minus = take("-")
        var (digits, count, behind) = (UInt64(0), 0, 0)
        while true {
            let digit = at.pointee &- UInt8(ascii: "0")
            if digit < 10 {
                (digits, count) = (digits &* 10 &+ UInt64(digit), count + 1)
                if behind > 0 { behind += 1 }
            } else if isNext("."), behind == 0 {
                behind = 1
            } else {
                break
            }
            at += 1
        }
        let isPlain = !isNext("e")
        while isNext("e") || isNext("-") || at.pointee &- UInt8(ascii: "0") < 10 { at += 1 }
        // Both are exact, so what comes of them is the nearest there is.
        if isPlain, 1...15 ~= count {
            let value = behind > 1 ? Double(digits) / Self.tens[behind - 1] : Double(digits)
            return minus ? -value : value
        }
        guard let value = Double(text(from: start, to: at)) else { throw Wrong() }
        return value
    }

    mutating func whole<Whole: FixedWidthInteger>(_: Whole.Type = Whole.self) throws -> Whole {
        guard let whole = Whole(exactly: try number()) else { throw Wrong() }
        return whole
    }

    private func text(from start: UnsafePointer<UInt8>, to end: UnsafePointer<UInt8>) -> String {
        String(decoding: UnsafeBufferPointer(start: start, count: end - start), as: UTF8.self)
    }

    private mutating func string() throws -> String {
        let quote = at
        try need("\"")
        while !isNext("\""), !isNext("\\"), at.pointee != 0 { at += 1 }
        let plain = text(from: quote + 1, to: at)
        if take("\"") { return plain }
        // It has a quotation mark or some other sign in it that is written with a backslash.
        while !isNext("\""), at.pointee != 0 { at += isNext("\\") ? 2 : 1 }
        try need("\"")
        return try JSONDecoder().decode(String.self, from: Data(text(from: quote, to: at).utf8))
    }

    private mutating func isNull() -> Bool {
        guard isNext("n") else { return false }
        at += 4
        return true
    }

    // MARK: Members

    mutating func number(_ name: StaticString) throws -> Double {
        try go(to: name)
        return try number()
    }

    mutating func whole<Whole: FixedWidthInteger>(_ name: StaticString) throws -> Whole {
        try go(to: name)
        return try whole()
    }

    mutating func bool(_ name: StaticString) throws -> Bool {
        try go(to: name)
        let isTrue = isNext("t")
        guard isTrue || isNext("f") else { throw Wrong() }
        at += isTrue ? 4 : 5
        return isTrue
    }

    mutating func string(_ name: StaticString) throws -> String {
        try go(to: name)
        return try string()
    }

    /// One of the names that an enum has.
    mutating func named<Value: RawRepresentable<String>>(_ name: StaticString) throws -> Value {
        guard let value = Value(rawValue: try string(name)) else { throw Wrong() }
        return value
    }

    mutating func one<Value: Fast>(_ name: StaticString) throws -> Value {
        try go(to: name)
        return try Value(from: &self)
    }

    mutating func all<Value: Fast>(_ name: StaticString) throws -> [Value] {
        try go(to: name)
        return try array { try Value(from: &$0) }
    }

    /// What may be `null`.
    mutating func maybe<Value: Fast>(_ name: StaticString) throws -> Value? {
        try go(to: name)
        return isNull() ? nil : try Value(from: &self)
    }

    mutating func maybeString(_ name: StaticString) throws -> String? {
        try go(to: name)
        return isNull() ? nil : try string()
    }

    mutating func numbers(_ name: StaticString) throws -> [Double] {
        try go(to: name)
        return try array { try $0.number() }
    }
}

/// What is read this way (`Shown.swift`).
protocol Fast {
    init(from json: inout FastJSON) throws
}

extension Rect: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (x, y) = (try json.number("x"), try json.number("y"))
        (width, height) = (try json.number("width"), try json.number("height"))
        try json.close()
    }
}

extension Colour: Fast {
    init(from json: inout FastJSON) throws {
        let parts = try json.array { try $0.whole(UInt16.self) }
        guard parts.count == 3 else { throw FastJSON.Wrong() }
        (red, green, blue) = (parts[0], parts[1], parts[2])
    }
}

extension Piece.Graphic: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        id = try json.whole("id")
        (frame, picture) = (try json.numbers("frame"), try json.numbers("picture"))
        try json.close()
    }
}

extension Piece: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (x, text) = (try json.number("x"), try json.string("text"))
        width = json.has("width") ? try json.number() : nil
        words = json.has("words") ? try json.array { try $0.array { try $0.number() } } : nil
        (font, size) = (try json.string("font"), try json.whole("size"))
        style = FontStyle(rawValue: try json.whole("style"))
        (color, vertical) = (try json.one("color"), try json.number("vertical"))
        (underline, strike) = (try json.whole("underline"), try json.bool("strike"))
        graphic = json.has("graphic") ? try Graphic(from: &json) : nil
        try json.close()
    }
}

extension Line.Icon: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (marker, x, y) = (try json.named("marker"), try json.number("x"), try json.number("y"))
        try json.close()
    }
}

extension Line.Invisible: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (kind, x, y) = (try json.named("kind"), try json.number("x"), try json.number("y"))
        (width, height) = (try json.number("width"), try json.number("height"))
        try json.close()
    }
}

extension Line: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (top, height, baseline) = (try json.number("top"), try json.number("height"), try json.number("baseline"))
        pieces = try json.all("pieces")
        // A printed line has neither.
        icons = json.has("icons") ? try json.array { try Icon(from: &$0) } : nil
        invisibles = json.has("invisibles") ? try json.array { try Invisible(from: &$0) } : nil
        try json.close()
    }
}

extension View.Fill: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (rect, color) = (try json.one("rect"), try json.one("color"))
        try json.close()
    }
}

extension View.Bar: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (rect, footer) = (try json.one("rect"), try json.bool("footer"))
        (even, odd) = (try json.bool("even"), try json.bool("odd"))
        try json.close()
    }
}

extension View.Chosen.Handle: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (kind, rect) = (try json.named("kind"), try json.one("rect"))
        try json.close()
    }
}

extension View.Chosen: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (frame, handles) = (try json.one("frame"), try json.all("handles"))
        try json.close()
    }
}

extension View: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (view, lines) = (try json.named("view"), try json.all("lines"))
        (highlight, caret) = (try json.all("highlight"), try json.maybe("caret"))
        (pages, decorations) = (try json.all("pages"), try json.all("decorations"))
        (rules, dotted) = (try json.all("rules"), try json.all("dotted"))
        (bars, fills, columns) = (try json.all("bars"), try json.all("fills"), try json.all("columns"))
        (chosen, selected) = (try json.maybe("chosen"), try json.bool("selected"))
        (scroll, alert) = (try json.number("scroll"), try json.maybeString("alert"))
        palette = try json.bool("palette")
        size = Self.size(pages, bars)
        try json.close()
    }
}

extension Printed.Box: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (x, y) = (try json.number("x"), try json.number("y"))
        (width, height) = (try json.number("width"), try json.number("height"))
        (fill, rules, dotted) = (try json.one("fill"), try json.all("rules"), try json.all("dotted"))
        try json.close()
    }
}

extension Printed.Page: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (number, rules) = (try json.whole("number"), try json.all("rules"))
        (lines, boxes) = (try json.all("lines"), try json.all("boxes"))
        try json.close()
    }
}

extension Printed: Fast {
    init(from json: inout FastJSON) throws {
        try json.open()
        (paper, scale, pages) = (try json.numbers("paper"), try json.number("scale"), try json.all("pages"))
        try json.close()
    }
}
