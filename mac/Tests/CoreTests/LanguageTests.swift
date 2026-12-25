import XCTest

@testable import Core

/// The language is the same for all of WriteThen: each test goes back to English.
final class LanguageTests: XCTestCase {
    override func tearDown() { Language.use("en") }

    func testTexts() {
        XCTAssertEqual(Language.all.map(\.name), ["English", "Nederlands"])
        XCTAssertEqual(["Cut".said, 2.5.said], ["Cut", "2.5"])
        Language.use("nl-NL")
        XCTAssertEqual(Language.code, "nl")
        XCTAssertEqual(["Cut", "Undo Typing", "Dotted"].map(\.said), ["Knip", "Herstel typen", "Gestippeld"])
        XCTAssertEqual([2.5, 16, -0.25].map(\.said), ["2,5", "16", "-0,25"])
        XCTAssertEqual(["2.5", "2,5", " 3 "].map { Double(typed: $0) }, [2.5, 2.5, 3])
        XCTAssertEqual(["2,5,1", "1.234,5", "two", ""].map { Double(typed: $0) }, [nil, nil, nil, nil])
        XCTAssertEqual(["12.5", "«", ""].map(\.said), ["12.5", "«", ""])
        XCTAssertEqual("Nothing of the kind".said, "Nothing of the kind")
        Language.use("xx")
        XCTAssertEqual([Language.code, "Cut".said], ["en", "Cut"])
    }

    func testWhatIsBroughtBack() {
        let made = Date(timeIntervalSince1970: 1_798_000_000)
        Language.use("nl")
        let told = UnsavedCopy.message("brief.wn", made: made, moved: true, now: made + 86400 * 3)
        XCTAssertTrue(told.hasPrefix("“brief.wn” was nog niet bewaard. Dit is de tekst van 2"), told)
        XCTAssertTrue(told.contains("december 2026 om "), told)
        XCTAssertTrue(told.hasSuffix("bij Bewaar geef je een nieuwe naam."), told)
        let today = UnsavedCopy.message("brief.wn", made: made, moved: false, now: made)
        XCTAssertTrue(today.hasPrefix("“brief.wn” was nog niet bewaard. Dit is de tekst van "), today)
    }

    func testLooks() throws {
        let session = Session(measurer: Even())
        let before = session.format
        session.setStyle(.bold)
        session.setSize(14)
        Language.use("nl")
        XCTAssertEqual(session.format.looks(since: before), "Vet aan, 14 punten")
    }
}
