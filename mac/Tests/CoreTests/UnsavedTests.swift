import XCTest

@testable import Core

final class UnsavedTests: XCTestCase {
    private var folder = URL(fileURLWithPath: "/")
    private var copies: URL { folder.appendingPathComponent("a/Unsaved") }

    override func setUpWithError() throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    }
    override func tearDownWithError() throws { try FileManager.default.removeItem(at: folder) }

    private func mode(_ url: URL) throws -> Int? {
        try FileManager.default.attributesOfItem(atPath: url.path)[.posixPermissions] as? Int
    }
    private var names: [String] { (try? FileManager.default.contentsOfDirectory(atPath: copies.path).sorted()) ?? [] }

    func testACopyOutlivesItsProgram() throws {
        let file = folder.appendingPathComponent("a letter é.wn")
        try Data("saved".utf8).write(to: file)
        var copy: UnsavedCopy? = try UnsavedCopy(in: copies, name: "a letter é.wn", file: file)
        try copy!.keep(Data("first".utf8))
        try copy!.keep(Data("later".utf8))
        let url = copy!.url
        XCTAssertEqual(try mode(copies), 0o700)
        XCTAssertEqual(try names.map { try mode(copies.appendingPathComponent($0)) }, [0o600, 0o600])
        // While its program is there nobody else has it.
        XCTAssertTrue(UnsavedCopy.left(in: copies).readable.isEmpty)
        XCTAssertNil(UnsavedCopy.take(url))
        copy = nil

        XCTAssertEqual(UnsavedCopy.left(in: copies).readable.map(\.url.lastPathComponent), [url.lastPathComponent])
        let taken = try XCTUnwrap(UnsavedCopy.take(url))
        XCTAssertTrue(UnsavedCopy.left(in: copies).readable.isEmpty)
        XCTAssertEqual(taken.about.name, "a letter é.wn")
        XCTAssertEqual(taken.about.file?.same?.path, file.path)
        XCTAssertEqual(try Data(contentsOf: url), Data("later".utf8))
        XCTAssertLessThan(abs(UnsavedCopy.made(url)!.timeIntervalSinceNow), 60)
        try Data("other".utf8).write(to: file)
        try FileManager.default.setAttributes([.modificationDate: Date(timeIntervalSinceNow: 9)], ofItemAtPath: file.path)
        XCTAssertNil(taken.about.file?.same)

        XCTAssertFalse(UnsavedCopy.isTried(url))
        UnsavedCopy.trying(url, true)
        XCTAssertTrue(UnsavedCopy.isTried(url))
        UnsavedCopy.trying(url, false)
        XCTAssertFalse(UnsavedCopy.isTried(url))
        UnsavedCopy.trying(url, true)

        // That of a document of Word is told apart: WriteThens from before would save their own format in its file.
        let ofWord = try UnsavedCopy(in: copies, name: "letter.docx", file: nil, ofWord: true)
        XCTAssertTrue(ofWord.about.format == 2 && ofWord.about.isOfWord && !taken.about.isOfWord)
        ofWord.remove()

        // One that is still being written does not come back.
        taken.remove()
        try taken.keep(Data("late".utf8))
        XCTAssertEqual(names, [])
    }

    func testWhatIsLeft() throws {
        let file = folder.appendingPathComponent("letter.wn")
        // Saved, and then killed before the copy went.
        try Data("old".utf8).write(to: file)
        var copy: UnsavedCopy? = try UnsavedCopy(in: copies, name: "letter.wn", file: file)
        try copy!.keep(Data("text".utf8))
        try Data("text".utf8).write(to: file)
        copy = nil
        // Killed before there was anything.
        copy = try UnsavedCopy(in: copies, name: "Untitled", file: nil)
        try Data("half".utf8).write(to: copy!.url.appendingPathExtension("new"))
        copy = nil
        // Of a later version, and broken.
        for (name, about) in [("later", #"{"format":9,"name":"Plan","pages":[]}"#), ("broken", "{")] {
            try Data(about.utf8).write(to: copies.appendingPathComponent(name + ".json"))
            try Data("?".utf8).write(to: copies.appendingPathComponent(name + ".wn"))
        }
        let left = UnsavedCopy.left(in: copies)
        XCTAssertTrue(left.readable.isEmpty)
        XCTAssertEqual(left.strange.map(\.name).sorted(), ["Plan", "Untitled"])
        XCTAssertNil(UnsavedCopy.take(left.strange[0].url))
        XCTAssertEqual(names, ["broken.json", "broken.wn", "later.json", "later.wn"])
        XCTAssertTrue(UnsavedCopy.left(in: folder.appendingPathComponent("none")).readable.isEmpty)
    }

    /// The first copy of a document is made a while after its file was read (Document.swift `autosave`). What another
    /// program wrote in between is not what the document was read from: Save after a crash would put the document over
    /// it without a question.
    func testAFileChangedBeforeTheFirstCopyIsNotTheSame() throws {
        let file = folder.appendingPathComponent("letter.wn")
        // As the document was opened: AppKit keeps this date as its fileModificationDate.
        try Data("as it was opened".utf8).write(to: file)
        let read = Date(timeIntervalSinceNow: -60)
        try FileManager.default.setAttributes([.modificationDate: read], ofItemAtPath: file.path)
        // Another program writes it, and only then somebody types, and the first copy is made.
        try Data("by another program".utf8).write(to: file)
        var copy: UnsavedCopy? = try UnsavedCopy(in: copies, name: "letter.wn", file: file, read: read)
        let url = try XCTUnwrap(copy).url
        try copy?.keep(Data("typed here".utf8))
        copy = nil  // The program is gone.
        let taken = try XCTUnwrap(UnsavedCopy.take(url))
        XCTAssertNil(taken.about.file?.same, "it is not the file that the document was read from")
    }

    func testWhatTheUserIsTold() {
        let made = Date(timeIntervalSince1970: 1_790_000_000)
        let now = UnsavedCopy.message("letter.wn", made: made, moved: false, now: made.addingTimeInterval(1))
        XCTAssertTrue(now.hasPrefix("“letter.wn” was brought back as it was at "), now)
        XCTAssertTrue(now.hasSuffix(", before it could be saved."), now)
        let later = UnsavedCopy.message("letter.wn", made: made, moved: true, now: made.addingTimeInterval(200_000))
        XCTAssertTrue(later.contains(" as it was on 21 September 2026 at "), later)
        XCTAssertTrue(later.hasSuffix(" Its file is not what it was: Save asks for a name."), later)
    }

    func testBroughtBack() throws {
        let session = Session(measurer: Even())
        session.type("One")
        session.markSaved()
        let file = session.file
        session.type(" Two")
        let copy = try XCTUnwrap(session.unsavedCopy()).file
        XCTAssertNil(session.unsavedCopy())
        let alone = try XCTUnwrap(Session(document: copy, measurer: Even()))
        alone.broughtBack(from: nil)
        XCTAssertTrue(alone.changed)
        XCTAssertEqual(alone.revertItem, .none)
        let back = try XCTUnwrap(Session(document: copy, measurer: Even()))
        back.broughtBack(from: file)
        XCTAssertEqual(back.revertItem, .saved)
        back.revert()
        XCTAssertFalse(back.changed)
        XCTAssertEqual(back.text(lineBreaks: false), "One")
    }
}
