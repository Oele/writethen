import XCTest

@testable import Core

/// Every character as wide as half its size.
struct Even: TextMeasurer {
    func width(of character: Unicode.Scalar, in font: FontKey) -> Double {
        Double(font.size) / 2 + (font.style.contains(.bold) ? 1 : 0)
    }
    func reach(of font: FontKey) -> (above: Double, below: Double) { (Double(font.size), 3) }
}

final class SessionTests: XCTestCase {
    func testTypingShowsWhatWasTyped() {
        let session = Session(measurer: Even())
        XCTAssertFalse(session.changed)
        session.type("Dear “é”,")
        session.setStyle(.bold)
        session.type("x")
        let view = session.view
        XCTAssertEqual(view.lines[0].pieces.map(\.text), ["Dear “é”,", "x"])
        XCTAssertEqual(view.lines[0].pieces[1].x, 72 + 9 * 6)
        XCTAssertEqual(view.lines[0].pieces[1].style, .bold)
        XCTAssertEqual(view.caret?.x, 72 + 9 * 6 + 7)
        XCTAssertEqual(session.undoItem, "Undo Typing")
        XCTAssertTrue(session.changed)
    }

    func testAFileIsReadBack() throws {
        let session = Session(measurer: Even())
        session.type("One\rTwo")
        session.align(2)
        let again = try XCTUnwrap(Session(document: session.file, measurer: Even()))
        XCTAssertEqual(again.view.lines.map { $0.pieces.map(\.text).joined() }, ["One", "Two"])
        session.markSaved()
        XCTAssertFalse(session.changed)
        XCTAssertNil(Session(document: Data("no document".utf8), measurer: Even()))
    }

    func testPastingInAnotherDocument() throws {
        let (one, other) = (Session(measurer: Even()), Session(measurer: Even()))
        XCTAssertNil(one.clipboard)
        one.setStyle(.italic)
        one.type("copied")
        XCTAssertTrue(one.key("alt+a") && one.key("alt+c"))
        XCTAssertEqual(one.clipboardText, "copied")
        XCTAssertTrue(other.setClipboard(try XCTUnwrap(one.clipboard)))
        other.key("alt+v")
        XCTAssertEqual(other.view.lines[0].pieces.map(\.style), [.italic])
        XCTAssertFalse(other.setClipboard(Data([0, 1, 2])))
    }

    func testEverythingTheCoreSaysCanBeRead() {
        let session = Session(measurer: Even())
        session.setClock(Date(timeIntervalSince1970: 0), calendar: Calendar(identifier: .gregorian))
        session.insertTable(format: 1, columns: 2, rows: 2)
        XCTAssertTrue(session.view.palette)
        session.key("alt+d")
        session.key("alt+shift+h")
        session.insertDate(time: true, updating: true)
        session.toggleMarkers()
        session.toggleInvisibles()
        XCTAssertEqual(session.view.view, .headerfooter)
        XCTAssertEqual(session.view.lines.flatMap { $0.icons ?? [] }.map(\.marker), [.time])
        session.show(.document)
        XCTAssertEqual(session.styles.paragraph.count, 5)
        // In a table the ruler is the cell's.
        XCTAssertEqual(session.format.ruler.width, 228)
        XCTAssertEqual(session.printed.paper, [612, 792])
        XCTAssertEqual(session.printed.pages.count, 1)
        XCTAssertFalse(session.count.entire)
        XCTAssertNil(session.view.alert)
    }

    func testAPicture() throws {
        let session = Session(measurer: Even())
        XCTAssertTrue(
            session.insert(pixels: Data(repeating: 255, count: 4 * 6), width: 3, height: 2, across: 3, down: 2))
        let graphic = try XCTUnwrap(session.view.lines[0].pieces[0].graphic)
        XCTAssertEqual(graphic.picture, [-2, 0, 0, 3])
        let picture = try XCTUnwrap(session.picture(graphic.id))
        XCTAssertEqual([picture.width, picture.height, picture.pixels.count], [3, 2, 24])
    }
}
