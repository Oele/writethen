import CWriteThen
import XCTest

@testable import Core

/// What is read by hand (`Fast.swift`) is what JSON says.
final class FastTests: XCTestCase {
    private func read<Value>(_ json: String, _ value: (inout FastJSON) throws -> Value) rethrows -> Value {
        try json.withCString {
            var json = FastJSON($0)
            return try value(&json)
        }
    }

    func testNumbersAndTexts() throws {
        var numbers = ["0", "-0", "7", "-12.5", "0.1", "1.0", "100.007", "123456789012345", "72.35849056603774", "0.000001"]
        numbers += ["1e16", "2.5e-7", "-3e300", "9007199254740993", "0.30000000000000004", "123456.7890123456"]
        for n in 1...500 { numbers += ["\(Double(n) / 7)", "\(Double(n * n) / 1024)", "\(-Double(n) / 100)"] }
        for number in numbers {
            XCTAssertEqual(try read(#"{"n":\#(number)}"#) { try $0.open(); return try $0.number("n") }, Double(number), number)
        }
        for text in ["", "a", "Dear “é”, 👨‍👩‍👧", "a \"b\" \\c\\", "\\", "tab\tand\r\n\u{1}", "ends with \""] {
            let json = String(decoding: try JSONEncoder().encode(["t": text, "u": "after"]), as: UTF8.self)
            let first = json.hasPrefix(#"{"t"#) ? ["t", "u"] : ["u", "t"]
            let both = try read(json) { json in
                try json.open()
                return first == ["t", "u"] ? [try json.string("t"), try json.string("u")] : [try json.string("u"), try json.string("t")].reversed()
            }
            XCTAssertEqual(both, [text, "after"])
        }
    }

    func testWhatIsNotAsItShouldBeIsRefused() {
        for json in ["", "{", #"{"x":1}"#, #"{"x":1,"y":2,"width":3}"#, #"{"x":1,"y":2,"width":3,"height":}"#, #"{"x":"1","y":2}"#] {
            XCTAssertThrowsError(try read(json) { try Rect(from: &$0) }, json)
        }
        XCTAssertThrowsError(try read("[1,2]") { try Colour(from: &$0) })
        XCTAssertThrowsError(try read("[1,2,70000]") { try Colour(from: &$0) })
    }

    /// Whether every member of `value` is as `json` has it.
    private func compare(_ value: Any, _ json: Any?, _ place: String) {
        let mirror = Mirror(reflecting: value)
        switch value {
        case let colour as Colour: XCTAssertEqual(json as? [UInt16], [colour.red, colour.green, colour.blue], place)
        case let style as FontStyle: XCTAssertEqual(json as? UInt8, style.rawValue, place)
        case let text as String: XCTAssertEqual(json as? String, text, place)
        case let yes as Bool: XCTAssertEqual(json as? Bool, yes, place)
        // JSONSerialization is a little beside some numbers of 17 digits.
        case let number as Double: XCTAssertEqual(json as? Double ?? .nan, number, accuracy: abs(number) * 1e-14, place)
        case let number as Int: XCTAssertEqual(json as? Int, number, place)
        case let named as any RawRepresentable<String>: XCTAssertEqual(json as? String, named.rawValue, place)
        default:
            switch mirror.displayStyle {
            case .optional:
                guard let some = mirror.children.first else { return XCTAssertTrue(json == nil || json is NSNull, place) }
                compare(some.value, json, place)
            case .collection:
                let all = json as? [Any] ?? []
                XCTAssertEqual(all.count, mirror.children.count, place)
                for (n, (child, there)) in zip(mirror.children, all).enumerated() { compare(child.value, there, "\(place)[\(n)]") }
            default:
                let members = json as? [String: Any] ?? [:]
                let known = mirror.children.compactMap(\.label).filter { !(value is View) || $0 != "size" }
                XCTAssertTrue(Set(members.keys).isSubset(of: known), "\(place): \(members.keys)")
                for child in mirror.children where known.contains(child.label ?? "") {
                    compare(child.value, members[child.label!], "\(place).\(child.label!)")
                }
            }
        }
    }

    private func compare(_ session: Session) throws {
        let read = { (text: UnsafeMutablePointer<CChar>?) in
            try JSONSerialization.jsonObject(with: Data(try XCTUnwrap(taken(text)).utf8))
        }
        compare(session.view, try read(wt_view_json(session.session)), "View")
        let (printed, json) = (session.printed, try XCTUnwrap(read(wt_print_json(session.session)) as? [String: Any]))
        compare(printed.paper, json["paper"], "paper")
        compare(printed.scale, json["scale"], "scale")
        compare(Array(printed.pages), json["pages"], "pages")
    }

    func testViewsAndPrintedPages() throws {
        let session = Session(measurer: Even())
        session.setHabits(ofToday: true)
        try compare(session)
        session.type("Dear “reader” \\,\tthis\r")
        session.setStyle(.dashed)
        session.setColour(Colour(red: 1, green: 200, blue: 65535))
        session.setFont("Helvetica")
        session.align(1)
        session.type(String(repeating: "Some words to fill a line. ", count: 9) + "\r")
        XCTAssertTrue(session.insert(pixels: Data(repeating: 9, count: 4 * 6), width: 3, height: 2, across: 30, down: 20))
        session.toggleMarkers()
        session.toggleInvisibles()
        session.insert(.pageNumber)
        session.insertTable(format: 5, columns: 2, rows: 2)
        session.fillCells(Colour(red: 5, green: 6, blue: 7))
        session.setBorders([.dotted, .double, .thick, .single, .dotted, .dotted])
        session.type("In a cell")
        XCTAssertFalse(session.view.columns.isEmpty || session.view.fills.isEmpty || session.view.dotted.isEmpty)
        XCTAssertEqual(Set(session.view.guides.map(\.kind)), [.edge, .band, .from, .to])
        try compare(session)
        session.key("alt+a")
        XCTAssertNil(session.view.caret)
        try compare(session)
        let line = try XCTUnwrap(session.view.lines.first { $0.pieces.contains { $0.graphic != nil } })
        let piece = try XCTUnwrap(line.pieces.first { $0.graphic != nil })
        session.key("Left")
        XCTAssertNil(session.point(x: piece.x + 5, y: line.top + line.baseline - 5))
        XCTAssertNotNil(session.view.chosen)
        try compare(session)
        session.find("none", replacement: nil, options: nil, .find)
        XCTAssertNotNil(session.view.alert)
        try compare(session)
        session.key("Return")
        session.key("alt+shift+h")
        session.type("A header")
        XCTAssertFalse(session.view.bars.isEmpty)
        try compare(session)
    }

    /// A line's words by the places in it that they begin at, which count an emoji as two.
    func testWords() throws {
        let json = #"{"x":72,"text":"één 😀 twee","words":[[0,0,0.5],[4,30,-0.25],[7,55.5,0,1.08]],"font":"Times","size":12,"#
            + #""style":0,"color":[0,0,0],"vertical":0,"underline":0,"strike":false}"#
        let words = try read(json) { try Piece(from: &$0) }.spread
        XCTAssertEqual(words.map(\.text), ["één ", "😀 ", "twee"])
        XCTAssertEqual(words.map(\.x), [72, 102, 127.5])
        XCTAssertEqual(words.map(\.by), [0.5, -0.25, 0])
        XCTAssertEqual(words.map(\.wide), [1, 1, 1.08])
    }

    /// The dots of what Show Invisibles shows round what is kept on one page go by their place on the paper.
    func testDotsOfGuides() throws {
        let dots = { (kind: String, x: Int, width: Int) in
            let json = #"{"kind":"\#(kind)","rect":{"x":\#(x),"y":10,"width":\#(width),"height":2}}"#
            return try self.read(json) { try View.Guide(from: &$0) }.dots.map { [$0.x, $0.y] }
        }
        XCTAssertEqual(try dots("from", 75, 10), [[75, 10], [76, 11], [77, 10], [83, 10], [84, 11]])
        XCTAssertEqual(try dots("to", 0, 8), [[3, 11], [4, 10], [5, 11]])
        XCTAssertEqual(try dots("band", 2, 9), [[2, 10], [6, 10], [10, 10]])
    }

    /// Of the pages of a book only those are read that are drawn, and they stay as they were.
    func testPrintedPagesOneByOne() throws {
        let session = Session(measurer: Even())
        for n in 1...300 { session.type("Line \(n)\r") }
        let printed = session.printed
        session.key("alt+a")
        session.type("Nothing")
        XCTAssertGreaterThan(printed.pages.count, 4)
        XCTAssertEqual(printed.pages[1].number, 2)
        XCTAssertEqual(printed.pages[0].lines.first?.pieces.first?.text, "Line 1")
        XCTAssertEqual(printed.known.keys.sorted(), [0, 1])
        XCTAssertEqual(session.printed.pages.count, 1)
    }
}
