import XCTest

@testable import Core

/// Every character as wide as half its size.
struct Even: TextMeasurer {
    func width(of character: Character, in font: FontKey) -> Double {
        Double(font.size) / 2 + (font.style.contains(.bold) ? 1 : 0)
    }
    func reach(of font: FontKey) -> (above: Double, below: Double) { (Double(font.size), 3) }
}

final class SessionTests: XCTestCase {
    func testTypingShowsWhatWasTyped() {
        let session = Session(measurer: Even())
        XCTAssertFalse(session.changed)
        asWideAsDrawn(session)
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

    /// Those of its own fonts are as high as in WriteNow, whatever the shell says of them (spec/layout.md).
    func testLinesAreAsHighAsInWriteNow() {
        let session = Session(measurer: Even())
        session.setSize(24)
        for font in ["Geneva", "Times", "Georgia"] {
            session.setFont(font)
            session.type("Alpha\r")
        }
        XCTAssertEqual(session.view.lines.prefix(3).map(\.height), [28, 24, 27])
        XCTAssertEqual(session.view.lines.prefix(3).map(\.baseline), [22, 18, 24])
    }

    func testWhatAScreenReaderFinds() {
        let session = Session(measurer: Even())
        session.type("Alpha\rBrávo 𝄞!")
        let reading = session.reading
        XCTAssertEqual(reading.text, "Alpha\nBrávo 𝄞!")
        XCTAssertEqual(reading.place, "Page 1")
        XCTAssertEqual(reading.selected, NSRange(location: 15, length: 0))
        XCTAssertEqual(reading.lines, [NSRange(location: 0, length: 6), NSRange(location: 6, length: 9)])
        XCTAssertEqual([0, 5, 6, 15].map(reading.line(of:)), [0, 0, 1, 1])
        session.select(read: NSRange(location: 6, length: 5))
        XCTAssertEqual(session.reading.part(session.reading.selected), "Brávo")
        XCTAssertNil(reading.part(NSRange(location: 12, length: 40)))
        XCTAssertEqual(Session(measurer: Even()).reading.lines, [NSRange(location: 0, length: 0)])
    }

    func testWhereSomebodyListensAParagraphIsReadInOnePiece() {
        let session = Session(measurer: Even())
        asWideAsDrawn(session)
        session.type(String(repeating: "word ", count: 40) + "\rend")
        let page = session.reading
        XCTAssertGreaterThan(page.text.split(separator: "\n").count, 3)
        session.setReads(on: true)
        let whole = session.reading
        XCTAssertEqual(whole.text, String(repeating: "word ", count: 40) + "\nend")
        XCTAssertEqual(whole.lines.count, page.lines.count)
        XCTAssertEqual(whole.lines.first?.location, 0)
        XCTAssertEqual(whole.lines.last, NSRange(location: 201, length: 3))
        XCTAssertEqual(whole.line(of: whole.lines[1].location), 1)
        XCTAssertEqual(whole.line(of: whole.lines[1].location - 1), 0)
        // Up to the last page there is more than one of them, and only so many.
        for _ in 0..<400 { _ = session.key("Return") }
        XCTAssertGreaterThan(session.reading.text.utf16.count, 300)
        session.setReads(on: false)
        XCTAssertLessThan(session.reading.text.utf16.count, 100)
    }

    func testHowLettersLookIsSaid() {
        let session = Session(measurer: Even())
        func said(_ change: (Session) -> Void) -> String? {
            let before = session.format
            change(session)
            return session.format.looks(since: before)
        }
        XCTAssertEqual(said { $0.setStyle(.bold) }, "Bold on")
        XCTAssertNil(said { $0.type("Alpha") })
        XCTAssertEqual(said { $0.setStyle(.plain) }, "Bold off")
        XCTAssertEqual(said { $0.setSize(14) }, "14 point")
        XCTAssertEqual(said { $0.setFont("Courier") }, "Courier")
        XCTAssertEqual(said { $0.setStyle(.single) }, "Underline on")
        XCTAssertEqual(said { $0.setStyle(.double) }, "Underline on")
        XCTAssertEqual(said { $0.setStyle(.superscript) }, "Superscript")
        XCTAssertEqual(said { $0.setStyle(.noScript) }, "No superscript or subscript")
        XCTAssertEqual(said { $0.setStyle(.strike) }, "Strike Thru on")
    }

    func testTheRulerByTheKeys() throws {
        let session = Session(measurer: Even())
        var ruler: Format.Ruler { session.format.ruler }
        XCTAssertEqual(ruler.number, 72)
        // A sixteenth of an inch at a time, on whole points.
        var place = ruler.left
        for _ in 0..<2 { place = ruler.moved(place, by: 1, freely: false) }
        XCTAssertEqual(place, ruler.left + 9)
        for _ in 0..<2 { place = ruler.moved(place, by: -1, freely: false) }
        XCTAssertEqual(place, ruler.left)
        XCTAssertEqual(ruler.moved(place, by: 1, freely: true), ruler.left + 1)
        XCTAssertEqual(ruler.moved(0, by: -1, freely: false), 0)
        XCTAssertEqual(ruler.moved(ruler.width, by: 1, freely: true), ruler.width)
        session.dropMarker(.left, at: ruler.moved(ruler.left, by: 1, freely: false), with: .none)
        XCTAssertEqual(ruler.left, 76)
        XCTAssertEqual(ruler.inNumbers(90), 1.25)
        // Behind the last tab.
        let next = ruler.nextTab
        XCTAssertEqual(next, (ruler.tabs.map(\.at).max().map { ($0 / 72).rounded(.down) } ?? 1) * 72 + 72)
        session.dragTab(from: nil, to: next, kind: 2)
        let made = try XCTUnwrap(ruler.tabs.first { $0.at == next })
        XCTAssertEqual(made.kind, 2)
        XCTAssertGreaterThan(ruler.nextTab, next)
    }

    func testAPictureIsDraggedToItsPlace() throws {
        let session = Session(measurer: Even())
        session.key("alt+shift+h")
        session.type("Head")
        session.show(.document)
        session.type("One\rTwo")
        let (caret, first) = (session.view.caret, session.view.lines[0])
        let place = try XCTUnwrap(session.insertion(x: 400, y: first.top + 5))
        XCTAssertEqual(place.x, 72 + 3 * 6, accuracy: 1)
        XCTAssertEqual(session.view.caret, caret)
        let head = try XCTUnwrap(session.view.decorations.first { $0.pieces.first?.text == "Head" })
        XCTAssertNil(session.insertion(x: 100, y: head.top + 5))
        session.drop(x: 400, y: first.top + 5)
        XCTAssertEqual(session.view.caret, place)
    }

    func testWhatIsUnderThePointer() throws {
        let session = Session(measurer: Even())
        session.setWords([Words("the\nquick\nbrown\nfox")])
        session.type("the quik brown fox")
        let line = session.view.lines[0]
        XCTAssertNil(session.point(x: 72 + 6 * 6, y: line.top + 5))
        XCTAssertEqual(session.view.caret?.x ?? 0, 72 + 6 * 6, accuracy: 3)
        XCTAssertEqual(session.guesses.first, "quick")
        session.put(guess: "quick")
        XCTAssertEqual(session.view.lines[0].pieces.map(\.text).joined(), "the quick brown fox")
        XCTAssertEqual(session.guesses, [])
        // A picture is chosen, and can have its own size again.
        session.key("alt+Down")
        XCTAssertTrue(session.insert(pixels: Data(repeating: 99, count: 40 * 30 * 4), width: 40, height: 30, across: 40, down: 30))
        let picture = try XCTUnwrap(session.view.lines[0].pieces.first { $0.graphic != nil })
        XCTAssertNil(session.point(x: picture.x + 20, y: session.view.lines[0].top + 5))
        let corner = try XCTUnwrap(session.view.chosen?.handles.first { $0.kind == .corner }?.rect)
        XCTAssertFalse(session.isPictureChanged)
        session.click(x: corner.x + 1, y: corner.y + 1, count: 1)
        session.extend(x: corner.x + 41, y: corner.y + 31)
        session.release()
        XCTAssertTrue(session.isPictureChanged)
        XCTAssertNotEqual(session.view.chosen?.frame.width, 40)
        session.restorePicture()
        XCTAssertEqual(session.view.chosen?.frame.width, 40)
        // Beside the text nothing moves.
        session.key("alt+shift+h")
        session.type("Head")
        session.show(.document)
        let (caret, head) = (session.view.caret, try XCTUnwrap(session.view.decorations.first { $0.pieces.first?.text == "Head" }))
        XCTAssertEqual(session.point(x: 100, y: head.top + 5), .header)
        XCTAssertEqual(session.view.caret, caret)
    }

    func testStepsForUndo() {
        let session = Session(measurer: Even())
        session.type("Alpha")
        session.endTyping()
        session.type(" bravo")
        XCTAssertTrue(session.key("alt+a") && session.key("alt+c"))
        XCTAssertEqual(session.undoItem, "Undo Copy")
        session.key("alt+z")
        XCTAssertNil(session.clipboard)
        session.key("Right")
        session.type("!")
        session.key("alt+z")
        XCTAssertEqual(session.view.lines[0].pieces.map(\.text), ["Alpha bravo"])
        XCTAssertEqual(session.undoItem, "Redo Typing")
    }

    /// The habits of today: a step for each word, Redo as an item of its own, and Copy is none.
    func testManyStepsForUndo() {
        let session = Session(measurer: Even())
        let text = { session.view.lines[0].pieces.map(\.text).joined() }
        session.setHabits(ofToday: true)
        XCTAssertEqual([session.undoItem, session.redoItem], ["Undo", "Redo"])
        for letter in "One two three" { session.type(String(letter)) }
        session.undo()
        session.undo()
        XCTAssertEqual(text(), "One ")
        XCTAssertEqual([session.undoItem, session.redoItem], ["Undo Typing", "Redo Typing"])
        session.redo()
        session.redo()
        session.redo()
        XCTAssertEqual(text(), "One two three")
        XCTAssertEqual(session.redoItem, "Redo")
        session.markSaved()
        session.type("!")
        XCTAssertTrue(session.changed)
        session.undo()
        XCTAssertFalse(session.changed)
        session.undo()
        XCTAssertTrue(session.changed)
        session.redo()
        XCTAssertFalse(session.changed)
        XCTAssertTrue(session.key("Left") && session.key("super+shift+Left") && session.key("alt+c"))
        XCTAssertEqual(session.undoItem, "Undo Typing")
        XCTAssertTrue(session.key("alt+x"))
        XCTAssertEqual([text(), session.undoItem], ["One two e", "Undo Cut"])
        session.undo()
        XCTAssertEqual(text(), "One two three")
        XCTAssertNotNil(session.clipboard)

        // WriteNow's have one step, which ⌘Z does again.
        session.setHabits(ofToday: false)
        XCTAssertEqual([session.undoItem, session.redoItem], ["Undo Typing", "Can't Redo"])
        session.undo()
        XCTAssertEqual([session.undoItem, text()], ["Redo Typing", "One two "])
        session.redo()
        XCTAssertEqual(text(), "One two ")
        session.undo()
        XCTAssertEqual(text(), "One two three")
    }

    /// The core has the arithmetic, and its tests.
    func testWindowsAreArranged() {
        let frames = Arrangement.beside.frames([630, 630], on: (740, 555), smallest: (185, 130), title: 10)
        XCTAssertEqual(frames, [Rect(x: 0, y: 0, width: 370, height: 555), Rect(x: 370, y: 0, width: 370, height: 555)])
        XCTAssertEqual(Arrangement.fanned.frames([630, 48.5], on: (740, 555), smallest: (185, 130), title: 10)[1].width, 48.5)
        XCTAssertEqual(Arrangement.small.frames([], on: (740, 555), smallest: (185, 130), title: 10), [])
    }

    func testACharacterTypedWhileTabIsHeldFillsItsRoom() {
        let session = Session(measurer: Even())
        session.type("One")
        session.key("Tab")
        session.holdTab(true)
        session.type(".")
        session.holdTab(false)
        session.type("two.")
        let texts = session.view.lines[0].pieces.map(\.text)
        XCTAssertEqual([texts.first, texts.last], ["One", "two."])
        XCTAssertGreaterThan(texts.count, 2)
        XCTAssertTrue(texts.dropFirst().dropLast().allSatisfy { $0 == "." })
        XCTAssertEqual(session.text(lineBreaks: false), "One\ttwo.")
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

    func testAnOlderFileIsReadBack() throws {
        let session = Session(measurer: Even())
        session.type("One\rTwo")
        XCTAssertFalse(Session.isOlder(session.file))
        let older = try XCTUnwrap(session.olderFile)
        XCTAssertTrue(Session.isOlder(older))
        let again = try XCTUnwrap(Session(document: older, measurer: Even()))
        XCTAssertTrue(again.changed)
        XCTAssertEqual(again.view.lines.map { $0.pieces.map(\.text).joined() }, ["One", "Two"])
    }

    func testAMacWriteFileIsReadBack() throws {
        let session = Session(measurer: Even())
        session.type("One\rTwo → 3")
        let file = try XCTUnwrap(session.macWriteFile)
        XCTAssertTrue(session.changed && Session.isOlder(file))
        let again = try XCTUnwrap(Session(document: file, measurer: Even()))
        // The format has no place for what Mac OS Roman lacks.
        XCTAssertEqual(again.view.lines.map { $0.pieces.map(\.text).joined() }, ["One", "Two ? 3"])
        XCTAssertEqual(
            session.saidOfCopy,
            "1 character that MacWrite does not have became a question mark in the copy. The document itself has not changed.")
        session.type(String(repeating: "\r", count: 4100))
        XCTAssertNil(session.macWriteFile)
        XCTAssertEqual(session.saidOfCopy?.hasPrefix("This document is too long for MacWrite, "), true)
    }

    /// What Mac OS Roman lacks is a question mark in the file's text and stands in a record beside it.
    func testOtherCharactersAreReadBack() throws {
        let text = "Naar Łódź → 😀, 12 €"
        let session = Session(measurer: Even())
        session.type(text)
        XCTAssertNotNil(session.file.range(of: Data("d? ? ?, 12 ".utf8)))
        for file in [session.file, try XCTUnwrap(session.olderFile)] {
            let again = try XCTUnwrap(Session(document: file, measurer: Even()))
            XCTAssertEqual(again.text(lineBreaks: false), text)
        }
        let other = Session(measurer: Even())
        XCTAssertTrue(session.key("alt+a") && session.key("alt+c"))
        XCTAssertEqual(session.clipboardText, text)
        XCTAssertTrue(other.setClipboard(try XCTUnwrap(session.clipboard)))
        other.key("alt+v")
        XCTAssertEqual(other.text(lineBreaks: false), text)
    }

    /// A family is five characters for Unicode, and one for a reader.
    func testWhatIsSeenAsOneCharacterIsOne() {
        let session = Session(measurer: Even())
        asWideAsDrawn(session)
        session.type("a👨\u{200d}👩\u{200d}👧b")
        XCTAssertEqual(session.view.caret.map { $0.x - session.view.lines[0].pieces[0].x }, 18, "three of six points")
        XCTAssertTrue(session.key("Left") && session.key("BackSpace"))
        XCTAssertEqual(session.text(lineBreaks: false), "ab")
        session.type("e\u{301}")
        // Swift takes the two for the same, so the characters are counted.
        XCTAssertEqual(session.text(lineBreaks: false).unicodeScalars.count, 3)
    }

    func testPastingInAnotherDocument() throws {
        let (one, other) = (Session(measurer: Even()), Session(measurer: Even()))
        XCTAssertNil(one.clipboard)
        one.setStyle(.italic)
        one.type("copied")
        XCTAssertTrue(one.key("alt+a") && one.key("alt+c"))
        XCTAssertEqual(one.clipboardText, "copied")
        XCTAssertTrue(one.text(lineBreaks: true).contains("copied"))
        XCTAssertTrue(one.rtf.hasPrefix("{\\rtf1"))
        XCTAssertTrue(other.setClipboard(try XCTUnwrap(one.clipboard)))
        other.key("alt+v")
        XCTAssertEqual(other.view.lines[0].pieces.map(\.style), [.italic])
        XCTAssertFalse(other.setClipboard(Data([0, 1, 2])))
        let shown = try XCTUnwrap(other.clipboardSession(measurer: Even())).view.lines
        XCTAssertEqual(shown.map { $0.pieces.map(\.text) }, [["copied"]])
        XCTAssertNil(Session(measurer: Even()).clipboardSession(measurer: Even()))
    }

    func testRichText() throws {
        XCTAssertNil(RichText(Data("no RTF".utf8)) { _ in nil })
        let rtf = Data("{\\rtf1 One {\\b two}{\\pict\\pngblip 0102}\\par}".utf8)
        var asked: [Data] = []
        let richText = try XCTUnwrap(RichText(rtf) {
            asked.append($0)
            return (Data(repeating: 9, count: 4 * 4 * 8), 4, 8)
        })
        XCTAssertEqual(asked, [Data([1, 2])])
        let opened = Session(richText, measurer: Even())
        XCTAssertTrue(opened.changed)
        XCTAssertEqual(opened.view.lines[0].pieces.map(\.text).prefix(2), ["One ", "two"])
        XCTAssertNotNil(opened.view.lines[0].pieces.last?.graphic)
        let session = Session(measurer: Even())
        session.insert(richText)
        XCTAssertEqual(session.undoItem, "Undo Insert")
        session.setClipboard(richText, text: "One two\n")
        session.key("alt+v")
        session.type("x")
        XCTAssertEqual(session.view.lines.last?.pieces.map(\.text), ["x"])
        XCTAssertTrue(session.importStyles(from: rtf))
    }

    /// A .docx as the document's own file, and what would be lost there.
    func testWordInItsPlace() throws {
        let root = (0..<4).reduce(URL(fileURLWithPath: #filePath)) { url, _ in url.deletingLastPathComponent() }
        let file = try Data(contentsOf: root.appendingPathComponent("core/tests/files/edited.docx"))
        let richText = try XCTUnwrap(RichText(file) { _ in nil })
        let opened = Session(richText, measurer: Even())
        opened.ownDocx()
        opened.setHabits(ofToday: true)
        XCTAssertFalse(opened.changed)
        opened.type("x")
        _ = opened.wordFile
        let lost = try XCTUnwrap(opened.docxLost(replaces: true))
        XCTAssertTrue(lost.hasPrefix("2 comments, the tracked changes and "), lost)
        XCTAssertNil(opened.docxLost(replaces: false))
        // The copy for after a crash has it too.
        let copy = try XCTUnwrap(opened.unsavedCopy()).file
        let back = try XCTUnwrap(Session(document: copy, measurer: Even()))
        back.broughtBack(from: richText)
        XCTAssertTrue(back.changed)
        _ = back.wordFile
        XCTAssertEqual(back.docxLost(replaces: true), lost)
        opened.docxAgreed(replaces: true)
        XCTAssertNil(opened.docxLost(replaces: true))
        opened.markDocxSaved()
        XCTAssertFalse(opened.changed)
    }

    func testWord() throws {
        // This file is in mac/Tests/CoreTests.
        let root = (0..<4).reduce(URL(fileURLWithPath: #filePath)) { url, _ in url.deletingLastPathComponent() }
        let file = try Data(contentsOf: root.appendingPathComponent("core/tests/files/edited.docx"))
        XCTAssertNil(RichText(file.prefix(700)) { _ in nil })
        XCTAssertEqual(
            Session.told(of: "a.docx", file.prefix(700), for: .open)?.first,
            "“a.docx” is a document of Word that cannot be read. It may be damaged.")
        let richText = try XCTUnwrap(RichText(file) { _ in (Data(repeating: 9, count: 4 * 4 * 8), 4, 8) })
        XCTAssertNil(richText.said)
        let opened = Session(richText, measurer: Even())
        XCTAssertTrue(opened.changed)
        XCTAssertTrue(opened.text(lineBreaks: false).hasPrefix("The garden\nDear Ann, the new seeds are in.\nBeans\t12\n"))
        XCTAssertEqual(
            richText.said,
            "WriteThen left out 2 comments, the text that was marked as deleted and 1 picture that it cannot show.")
        // The picture is in the copy as the file that it was.
        let decoded = (Data(repeating: 9, count: 4 * 4 * 8), 4, 8)
        let copy = Session(try XCTUnwrap(RichText(opened.wordFile) { _ in decoded }), measurer: Even())
        XCTAssertNil(opened.saidOfCopy)
        XCTAssertEqual(copy.text(lineBreaks: false), opened.text(lineBreaks: false))
        XCTAssertEqual(copy.pictures(.document).ids, [1])
        // Without the PNG file of another picture Word has nothing to show.
        XCTAssertTrue(opened.insert(pixels: Data(repeating: 60, count: 4 * 4 * 8), width: 4, height: 8, across: 4, down: 8))
        XCTAssertNotNil(opened.wordFile)
        XCTAssertEqual(opened.saidOfCopy, "Word cannot show 1 picture in the copy. WriteThen still shows it.")
        XCTAssertEqual(opened.pictures(.document).ids, [1, 2])
        opened.setPNG(Data([1, 2]), ofPicture: 1)
        opened.setPNG(Data([1, 2]), ofPicture: 2)
        XCTAssertNotNil(opened.wordFile)
        XCTAssertNil(opened.saidOfCopy)
    }

    func testANewDocumentAfterTheDefault() throws {
        let one = Session(measurer: Even())
        one.type("ab")
        one.key("Left")
        let made = try XCTUnwrap(Session(startingWith: one.defaultDocument, measurer: Even()))
        XCTAssertFalse(made.changed)
        made.type("X")
        XCTAssertEqual(made.text(lineBreaks: false).trimmingCharacters(in: .newlines), "aXb")
        XCTAssertNil(Session(startingWith: Data([1, 2]), measurer: Even()))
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
        let many = session.preview(width: 676, height: 545, count: 12, view: .many, facing: true, page: 0)
        XCTAssertEqual([many.pages.count, many.blanks.count, many.rows, many.visible], [12, 2, 3, 3])
        let two = session.preview(width: 676, height: 545, count: 12, view: .two, facing: false, page: 0, turn: 1)
        XCTAssertEqual(two.pages.map(\.page), [2, 3])
        XCTAssertEqual(session.previewZoomed(height: 545, at: 792), 263)
        XCTAssertEqual(session.selectionPage, 0)
        XCTAssertEqual(session.count.of, .selection)
        XCTAssertNil(session.view.alert)
    }

    func testAPicture() throws {
        let session = Session(measurer: Even())
        XCTAssertTrue(
            session.insert(pixels: Data(repeating: 255, count: 4 * 6), width: 3, height: 2, across: 3, down: 2))
        let graphic = try XCTUnwrap(session.view.lines[0].pieces[0].graphic)
        XCTAssertEqual(graphic.picture, [-2, 0, 0, 3])
        let picture = try XCTUnwrap(session.picture(graphic.id))
        XCTAssertEqual([picture.width, picture.height, picture.layers.count], [3, 2, 1])
        XCTAssertEqual(picture.layers[0].paint, [0, 0, 3, 2])
        let pixels = try XCTUnwrap(session.pixels(ofPicture: graphic.id, layer: 0))
        XCTAssertEqual([pixels.width, pixels.height, pixels.pixels.count], [3, 2, 24])
        XCTAssertNil(session.pixels(ofPicture: graphic.id, layer: 0))
        XCTAssertNil(session.picture(graphic.id + 1))
    }

    func testAPictureForOtherPrograms() throws {
        let session = Session(measurer: Even())
        // Twice as many pixels as points.
        XCTAssertTrue(
            session.insert(pixels: Data(repeating: 255, count: 4 * 8), width: 4, height: 2, across: 2, down: 1))
        XCTAssertEqual(session.pictures(.document).ids, [1])
        let picture = try XCTUnwrap(session.picture(1))
        XCTAssertEqual([picture.density, Double(picture.width)], [2, 2])
        XCTAssertNil(session.pictures(.document).alone)
        XCTAssertEqual(session.pictures(.clipboard).ids, [])
        session.key("alt+a")
        session.key("alt+c")
        XCTAssertEqual(session.pictures(.clipboard).alone?.id, 1)
        let png = Data([0x89, 0x50, 0x4e, 0x47, 13, 10, 26, 10, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 4, 0, 0, 0, 2])
        session.setPNG(png, ofPicture: 1)
        XCTAssertTrue(session.hasPNG(ofPicture: 1))
        for rtf in [session.rtf, session.clipboardRTF ?? ""] {
            XCTAssertTrue(rtf.contains("{\\*\\shppict{\\pict\\pngblip\\picw4\\pich2\\picwgoal40\\pichgoal20\n89504e47"), rtf)
            XCTAssertTrue(rtf.contains("}}{\\nonshppict{\\pict\\macpict"), rtf)
        }
    }

    /// A QuickDraw picture of 80 by 40 with the word "Hi" on the baseline 30, from 20 on.
    func testTextInAPicture() throws {
        let session = Session(measurer: Even())
        let file: [UInt8] = [0, 0, 0, 0, 0, 0, 0, 40, 0, 80, 0x11, 1, 0x28, 0, 30, 0, 20, 2, 72, 105, 0xff]
        XCTAssertTrue(session.insert(file: Data(file)))
        let graphic = try XCTUnwrap(session.view.lines[0].pieces[0].graphic)
        let text = try XCTUnwrap(session.picture(graphic.id)?.layers.first?.text)
        XCTAssertEqual([text.x, text.y, text.across, text.down], [20, 30, 1, 1])
        XCTAssertEqual(text.pieces.map(\.text), ["Hi"])
        XCTAssertNil(session.pixels(ofPicture: graphic.id, layer: 0))
    }

    func testFindingAndReplacing() {
        let session = Session(measurer: Even())
        session.type("one two one")
        session.find("one", replacement: "1", options: [.wrapAround, .matchCase], .replaceAll)
        XCTAssertEqual(session.view.lines[0].pieces.map(\.text).joined(), "1 two 1")
        let state = session.findState
        XCTAssertEqual([state.find, state.replace], ["one", "1"])
        XCTAssertEqual(state.options, [.wrapAround, .matchCase])
        session.find(nil, replacement: nil, options: nil, .find)
        XCTAssertEqual(session.view.alert, "Text not found.")
    }

    func testEachParagraphInItsLanguage() {
        let session = Session(measurer: Even())
        let english = Words("the\nquick\nbrown\nfiets\n")
        session.setWords([english])
        session.type("the quick brown fietz\nsnelle bruine fietz")
        XCTAssertTrue(session.isInAnotherLanguage(anywhere: false))
        session.setWords([english, Words("#language nl\nsnelle\nbruine\nfiep\nfier\nfietsen\n")])
        XCTAssertFalse(session.isInAnotherLanguage(anywhere: true))
        session.spelling(.check)
        XCTAssertEqual(session.spellingState.guesses, ["fiets"])
        session.spelling(.check)
        XCTAssertEqual(session.spellingState.guesses.contains("fiets"), false)
    }

    func testCheckingSpelling() {
        let session = Session(measurer: Even())
        session.setWords([Words("the\nquick\nfox\n")])
        session.type("the quick fxo ")
        session.key("Home")
        session.key("alt+Up")
        session.spelling(.open)
        session.spelling(.check)
        XCTAssertTrue(session.spellingState.open)
        XCTAssertEqual(session.spellingState.guesses, ["fox"])
        session.useGuess(0)
        XCTAssertEqual(session.view.lines[0].pieces.map(\.text).joined(), "the quick fox ")
        session.learnedWords = "fxo\n"
        XCTAssertEqual(session.learnedWords.split(separator: "\n"), ["fxo"])
    }

    func testPageSetup() {
        let session = Session(measurer: Even())
        var setup = session.pageSetup
        XCTAssertEqual([setup.paperWidth, setup.paperHeight], [612, 792])
        (setup.paperWidth, setup.paperHeight, setup.columns, setup.alternate) = (595, 842, 2, true)
        XCTAssertTrue(session.setPageSetup(setup))
        XCTAssertEqual(session.pageSetup, setup)
        XCTAssertEqual(session.printed.paper, [595, 842])
        setup.ruler = 80
        XCTAssertTrue(session.setPageSetup(setup))
        XCTAssertEqual([session.format.ruler.left, session.format.ruler.number], [90, 90])
        setup.bindingLeft = 700
        XCTAssertFalse(session.setPageSetup(setup))
    }

    func testAPageNumberedZero() {
        let session = Session(measurer: Even())
        session.setWindow(height: 500, above: 0)
        session.type(String(repeating: "a\r", count: 200))
        var setup = session.pageSetup
        setup.firstPage = 0
        XCTAssertTrue(session.setPageSetup(setup))
        session.goToPage(1)
        XCTAssertGreaterThan(session.view.scroll, 700)
        session.goToPage(0)
        XCTAssertEqual(session.view.scroll, 0)
    }

    func testFractionalWidths() throws {
        let session = Session(measurer: Even())
        XCTAssertFalse(session.pageSetup.fractional)
        session.setFont("Courier")
        session.type("ab cd")
        // Six points wide each, and seven in WriteNow.
        var piece = try XCTUnwrap(session.view.lines[0].pieces.first)
        XCTAssertEqual(piece.spread.map(\.text), ["ab cd"])
        XCTAssertEqual([piece.spread[0].x, piece.spread[0].by], [72, 1])
        XCTAssertEqual(session.view.caret?.x, 72 + 35)
        session.click(x: 72 + 15, y: session.view.lines[0].top + 5, count: 1)
        XCTAssertEqual(session.view.caret?.x, 72 + 14)
        XCTAssertEqual(session.printed.pages[0].lines.flatMap(\.pieces).first { $0.text == "ab cd" }?.spread[0].by, 1)
        asWideAsDrawn(session)
        piece = try XCTUnwrap(session.view.lines[0].pieces.first)
        XCTAssertEqual([piece.spread[0].x, piece.spread[0].by], [72, 0])
        XCTAssertEqual(session.view.caret?.x, 72 + 12)
        // Bold is a point wider in WriteNow: the letters are, by as much as looks well, and the rest is between them.
        var setup = session.pageSetup
        setup.fractional = false
        XCTAssertTrue(session.setPageSetup(setup))
        session.key("alt+a")
        session.setStyle(.bold)
        piece = try XCTUnwrap(session.view.lines[0].pieces.first)
        XCTAssertEqual([piece.spread[0].by, piece.spread[0].wide], [0.44, 1.08])
    }

    /// Page Setup's Fractional Widths on: text is as wide as the measurer says.
    private func asWideAsDrawn(_ session: Session) {
        var setup = session.pageSetup
        setup.fractional = true
        XCTAssertTrue(session.setPageSetup(setup))
    }

    func testThePreferences() {
        let session = Session(measurer: Even())
        session.set(Preferences(straightQuotes: true, centimetres: true))
        session.type("\"a\"")
        XCTAssertEqual(session.view.lines[0].pieces.map(\.text).joined(), "\"a\"")
        XCTAssertEqual(session.format.ruler.ticks, 5)
    }

    func testAFileOfAnotherProgram() {
        XCTAssertNil(Session.told(of: "a.txt", Data("Dear Ann".utf8), for: .open))
        let told = Session.told(of: "a.pdf", Data("%PDF-1.4".utf8), for: .open)
        XCTAssertEqual(told?.first, "“a.pdf” is a PDF, which is made to be read and printed, and not to be changed.")
        XCTAssertEqual(told?.count, 2)
    }

    func testTheTextOfAFile() {
        XCTAssertEqual(Session.text(in: Data([0x4a, 0x6f, 0x73, 0xe9, 0x0d, 0x0a])), "José\r\n")
        XCTAssertEqual(Session.text(in: Data("\u{feff}Name".utf8)), "Name")
        XCTAssertNil(Session.text(in: Data([0, 1, 2])))
    }

    func testTheRegion() {
        let paper = { (session: Session) in [session.pageSetup.paperWidth, session.pageSetup.paperHeight] }
        XCTAssertEqual(paper(Session(measurer: Even())), [612, 792])
        let own = Session(measurer: Even(), region: "NL")
        XCTAssertEqual(paper(own), [595, 842])
        XCTAssertEqual(paper(Session(text: "One", lineBreaks: false, measurer: Even(), region: "NL")), [595, 842])
        let like = Session(text: "One", lineBreaks: false, like: own.defaultDocument, measurer: Even())
        XCTAssertEqual(like.map(paper), [595, 842])
        XCTAssertEqual(like?.view.lines[0].pieces.map(\.text), ["One"])
        XCTAssertTrue(Session.hasCentimetres("NL"))
        XCTAssertFalse(Session.hasCentimetres("US"))
    }

    func testTheSpacingButtons() {
        let session = Session(measurer: Even())
        session.type("Alpha")
        session.addSpacing(1)
        for _ in 0..<3 { session.addSpacing(1, goingOn: true) }
        XCTAssertEqual(session.format.ruler.spacing, 20)
        _ = session.key("alt+z")
        XCTAssertEqual(session.format.ruler.spacing, 16)
    }

    func testSpaceBetweenParagraphs() {
        let session = Session(measurer: Even())
        session.type("One\rTwo")
        XCTAssertEqual(session.paragraphSpace, ParagraphSpace(above: 0, below: 0, none: false))
        session.setParagraphSpace(ParagraphSpace(above: 6.5, below: nil, none: nil))
        session.key("alt+a")
        XCTAssertEqual(session.paragraphSpace, ParagraphSpace(above: nil, below: 0, none: false))
        session.setParagraphSpace(ParagraphSpace(above: nil, below: 8, none: true))
        XCTAssertEqual(session.paragraphSpace, ParagraphSpace(above: nil, below: 8, none: true))
        session.key("Right")
        XCTAssertEqual(session.paragraphSpace, ParagraphSpace(above: 6.5, below: 8, none: true))
    }

    func testDefiningAStyle() {
        let session = Session(measurer: Even())
        session.newParagraphStyle()
        XCTAssertEqual(session.styles.dialog?.kind, .paragraph)
        session.nameStyle("Quote")
        session.setStyle(.italic)
        session.chooseInStyle(key: session.styleKeys.compactMap { $0 }.last?.key)
        XCTAssertEqual(session.format.style, .italic)
        session.key("Return")
        XCTAssertNil(session.styles.dialog)
        let made = session.styles.paragraph.first { $0.name == "Quote" }
        XCTAssertNotNil(made?.key)
        session.openStyleList()
        session.styleList(.select, made?.number ?? 0)
        XCTAssertEqual(session.styles.list?.deletable, true)
        session.styleList(.cancel)
        session.openStyle(made?.number ?? 0)
        XCTAssertEqual(session.styles.dialog?.number, made?.number)
        XCTAssertEqual(session.styles.dialog?.bases, session.styles.paragraph.map(\.number).filter { $0 != made?.number })
        session.chooseInStyle(base: 2)
        session.key("Return")
        XCTAssertEqual(session.styles.paragraph.first { $0.name == "Quote" }?.depth, 2)
        let other = Session(measurer: Even())
        XCTAssertTrue(other.importStyles(from: session.file))
        XCTAssertTrue(other.styles.paragraph.contains { $0.name == "Quote" })
        XCTAssertFalse(other.importStyles(from: Data([1, 2])))
    }

    func testTheTablePalette() {
        let session = Session(measurer: Even())
        session.insertTable(format: 1, columns: 2, rows: 2)
        // A new table's cells are all chosen.
        XCTAssertEqual(session.chosenCells, 4)
        session.fillCells(Colour(red: 65535, green: 0, blue: 0))
        XCTAssertEqual(session.view.fills.map(\.color), Array(repeating: Colour(red: 65535, green: 0, blue: 0), count: 4))
        session.use(.addRows)
        session.setBorders([.thick, .unchanged, .none])
        XCTAssertEqual(session.undoItem.prefix(4), "Undo")
    }

    func testMerging() throws {
        let letter = Session(text: "«ASK Word =?Which»«Word» «Name»«Street»", lineBreaks: false, measurer: Even())
        letter.insertDataCommand("people")
        letter.insertMergeText("«NEXT»")
        letter.insertDataCommand("others")
        XCTAssertTrue(letter.text(lineBreaks: false).hasPrefix("«DATA others»«NEXT»«ASK"))
        XCTAssertEqual(letter.dataCommand, "others")
        letter.key("alt+z")
        let people = MergeSource.text("Name\tCity\nAnn\tParis\nBob\tRome\nCarla\tOslo", lineBreaks: false)
        XCTAssertEqual(people.fieldNames, ["name", "city"])
        XCTAssertNil(MergeSource.document(Data([1, 2])).fieldNames)
        XCTAssertNil(letter.merge(from: 2, to: 1))
        let merge = try XCTUnwrap(letter.merge(from: 2, to: nil))
        XCTAssertEqual(merge.step(), .document(name: "people", data: true))
        merge.provide(people)
        XCTAssertEqual(merge.step(), .ask(message: "Which", before: ""))
        merge.answer("Dear")
        XCTAssertEqual(merge.step(), .problem("Merge error:  Unrecognized field name.  It may be misspelled."))
        XCTAssertEqual(merge.step(), .done)
        let merged = merge.finish()
        XCTAssertEqual(merged.text(lineBreaks: false).prefix(17), "Dear Carla«Street")
        XCTAssertTrue(merged.changed)
    }

    func testAHorizontalLine() throws {
        let session = Session(measurer: Even())
        session.insertLine(7, fill: 3)
        XCTAssertEqual(session.lastLine.line, 7)
        XCTAssertEqual(session.lastLine.fill, 3)
        let id = try XCTUnwrap(session.view.lines.flatMap(\.pieces).compactMap(\.graphic).first?.id)
        XCTAssertNotNil(session.picture(id))
        for line in 0..<Session.lines { XCTAssertNotNil(Session.picture(ofLine: line, fill: 0, across: 100)) }
        for fill in 0..<Session.fills { XCTAssertNotNil(Session.picture(ofLine: 8, fill: fill, across: 100)) }
    }

    func testADateAsText() {
        let session = Session(measurer: Even())
        session.setClock(Date(timeIntervalSince1970: 0), calendar: Calendar(identifier: .gregorian))
        session.insert(dated: "24-12-2026")
        XCTAssertEqual(session.text(lineBreaks: false), "24-12-2026")
        XCTAssertNotNil(session.dateText(time: false).range(of: #"^\w{3}, \w{3} \d+, \d{4}$"#, options: .regularExpression))
        XCTAssertNotNil(session.dateText(time: true).range(of: #"^\d+:\d\d [AP]M$"#, options: .regularExpression))
    }

    func testWhetherLinesWereBrokenByHand() {
        XCTAssertEqual(Session.lineBreaks(in: "Milk\nBread\nApples")?.byHand, false)
        let note = Session.lineBreaks(in: "This is the first line of a note, which goes on in\nthe second.")
        XCTAssertNotNil(note)
        XCTAssertNil(note?.byHand)
        XCTAssertEqual(note?.likely, true)
        XCTAssertEqual(note?.samples.map(\.count), [2, 1])
    }
}
