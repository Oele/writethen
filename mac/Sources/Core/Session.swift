import CWriteThen
import Foundation

/// One document being edited: the Rust core's session.
public final class Session {
    let session: OpaquePointer
    /// The core's measuring functions point at it.
    let measured: MeasuredText

    /// The pictures whose PNG file the core has.
    private var pngs: Set<Int> = []

    init(_ session: OpaquePointer, _ measured: MeasuredText) {
        (self.session, self.measured) = (session, measured)
    }

    /// A new, empty document for a region, as in "NL": on its paper, with margins of an inch or 2.5 cm. Without one
    /// it is WriteNow's.
    public convenience init(measurer: TextMeasurer, region: String? = nil) {
        let measured = MeasuredText(measurer)
        self.init(wt_session_new_for(region, measured.functions), measured)
    }

    /// Whether people in a region measure in centimetres.
    public static func hasCentimetres(_ region: String) -> Bool { wt_region_has_centimetres(region) }

    /// Opens a document of WriteNow or MacWrite; nil if it cannot be read.
    public convenience init?(document: Data, measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        let session = document.withUnsafeBytes {
            wt_session_open($0.bindMemory(to: UInt8.self).baseAddress, $0.count, measured.functions)
        }
        guard let session else { return nil }
        self.init(session, measured)
    }

    /// Whether a document is one of WriteNow 2.2 or older or of MacWrite, which opens as a new document.
    public static func isOlder(_ document: Data) -> Bool {
        document.withUnsafeBytes { wt_is_older($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
    }

    /// Whether a text file's lines were broken by hand: nil where the text does not tell, and then the likelier, with a
    /// few lines as paragraphs, when each line is one and when only an empty line parts them.
    public struct LineBreaks: Decodable {
        public let byHand: Bool?
        public let likely: Bool
        public let samples: [[String]]
    }
    public static func lineBreaks(in text: String) -> LineBreaks? {
        taken(wt_line_breaks_json(text)).flatMap { try? JSONDecoder().decode(LineBreaks.self, from: Data($0.utf8)) }
    }

    /// What a file was to be used for.
    public enum Use: UInt8 { case open, insert, other }

    /// What to say of a file that is none of these: what it is, and what to do, which may be empty. Nil if it has nothing
    /// but text in it.
    public static func told(of name: String, _ file: Data, for use: Use) -> [String]? {
        let told = file.withUnsafeBytes {
            taken(wt_told_of_file(name, $0.bindMemory(to: UInt8.self).baseAddress, $0.count, use.rawValue))
        }
        return told.flatMap { try? JSONDecoder().decode([String].self, from: Data($0.utf8)) }
    }

    /// The text of a text file, in whichever way its letters were written; nil if it holds anything else.
    public static func text(in file: Data) -> String? {
        file.withUnsafeBytes { taken(wt_text_of_file($0.bindMemory(to: UInt8.self).baseAddress, $0.count)) }
    }

    /// A new document that starts with what another's `defaultDocument` was; nil if it was not that.
    public convenience init?(startingWith document: Data, measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        let session = document.withUnsafeBytes {
            wt_session_new_from($0.bindMemory(to: UInt8.self).baseAddress, $0.count, measured.functions)
        }
        guard let session else { return nil }
        self.init(session, measured)
    }

    /// Opens a text file as a new document for a region; with `lineBreaks` its lines were broken by hand.
    public convenience init(text: String, lineBreaks: Bool, measurer: TextMeasurer, region: String? = nil) {
        let measured = MeasuredText(measurer)
        self.init(wt_session_open_text(text, lineBreaks ? 1 : 0, region, measured.functions), measured)
    }

    /// The same as a new document that starts with what another's `defaultDocument` was, without that one's words;
    /// nil if it was not that.
    public convenience init?(text: String, lineBreaks: Bool, like document: Data, measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        let session = document.withUnsafeBytes {
            wt_session_open_text_like(
                $0.bindMemory(to: UInt8.self).baseAddress, $0.count, text, lineBreaks ? 1 : 0, measured.functions)
        }
        guard let session else { return nil }
        self.init(session, measured)
    }

    deinit { wt_session_free(session) }

    // MARK: Editing

    public func type(_ text: String) { wt_type(session, text) }

    /// Whether the Tab key is held: what is typed meanwhile gives tabs their leaders.
    public func holdTab(_ held: Bool) { wt_hold_tab(session, held ? 1 : 0) }

    /// What is typed next is another step for Undo, as after a dialog.
    public func endTyping() { wt_end_typing(session) }

    /// A key by the name the core knows it by: "Left", "shift+Right", "alt+z" (alt is Command,
    /// super Option). Whether it knows the key.
    @discardableResult
    public func key(_ name: String) -> Bool { wt_key(session, name) == 0 }

    public func click(x: Double, y: Double, count: Int) { wt_click(session, x, y, UInt8(min(count, 3))) }
    public func extend(x: Double, y: Double) { wt_extend(session, x, y) }
    public func release() { wt_release(session) }
    public func clear() { wt_clear(session) }

    /// Where a picture that is dragged over the view would go into the text, as `View.caret` is; nil where it cannot
    /// go. Nothing changes.
    public func insertion(x: Double, y: Double) -> Rect? { decoded(wt_insertion_json(session, x, y)) }
    /// It is let go there: what is inserted next comes there.
    public func drop(x: Double, y: Double) { wt_drop_at(session, x, y) }

    public func setFont(_ name: String) { wt_font(session, name) }
    public func setSize(_ points: Int) { wt_size(session, UInt16(clamping: points)) }

    /// The Style menu's items.
    public enum StyleItem: Int32 {
        case plain, bold, italic, underline, outline, shadow, condense, extend, strike
        case superscript, `subscript`, noScript
        case single = 20, double, thick, gray, charcoal, dashed, dotted
    }

    public func setStyle(_ item: StyleItem) { wt_style(session, item.rawValue) }
    public func setColour(_ c: Colour) { wt_color(session, c.red, c.green, c.blue) }

    public func align(_ alignment: Int, with key: MarkerKey = .none) {
        wt_ruler_align(session, UInt32(alignment), key.rawValue)
    }

    public enum Marker: UInt32 { case left, firstLine, right }
    public enum MarkerKey: UInt32 { case none, shift, command }

    public func dropMarker(_ marker: Marker, at place: Double, with key: MarkerKey) {
        wt_ruler_marker(session, marker.rawValue, place, key.rawValue)
    }

    /// Drags a tab stop: from nowhere, a new one; to nowhere, off the ruler.
    public func dragTab(from: Double?, to: Double?, kind: Int, with key: MarkerKey = .none) {
        wt_ruler_tab(session, from ?? -1, to ?? -1, UInt32(kind), key.rawValue)
    }

    public func setSpacing(_ points: Double, with key: MarkerKey = .none) {
        wt_ruler_spacing(session, points, key.rawValue)
    }

    /// A point more (or -1, less) line spacing; `goingOn` for what a button held down does after its
    /// first, which is one step with it for Undo.
    public func addSpacing(_ points: Int, with key: MarkerKey = .none, goingOn: Bool = false) {
        wt_ruler_space_by(session, Int32(points), key.rawValue, goingOn)
    }

    public func setFixedSpacing(_ fixed: Bool, with key: MarkerKey = .none) {
        wt_ruler_fixed(session, fixed, key.rawValue)
    }

    /// Format ▸ Space Between Paragraphs…, or the style's whose dialog is open.
    public var paragraphSpace: ParagraphSpace { decoded(wt_paragraph_space_json(session)) }
    /// What is nil stays as it is with each of the paragraphs.
    public func setParagraphSpace(_ space: ParagraphSpace) {
        wt_set_paragraph_space(session, space.above ?? -1, space.below ?? -1, space.none.map { $0 ? 1 : 0 } ?? -1)
    }

    public enum Insertion: Int32 { case pageNumber, softHyphen, pageBreak, columnBreak }
    public func insert(_ what: Insertion) { wt_insert(session, what.rawValue) }

    /// Format ▸ Insert Date/Time…, with its dialog's choices.
    public func insertDate(time: Bool, updating: Bool) {
        wt_insert(session, 4)
        for action: Int32 in [time ? 2 : 1, updating ? 4 : 3, 5] { wt_date_time(session, action) }
    }

    /// What a marker of the date or the time shows now: it has one form.
    public func dateText(time: Bool) -> String { taken(wt_date_text(session, time ? 1 : 0)) ?? "" }
    /// Puts in a date or time in another form, as text.
    public func insert(dated text: String) { wt_insert_dated(session, text) }

    /// Format ▸ Insert Document/Graphic… with a PICT file or a document of WriteNow or MacWrite.
    public func insert(file: Data) -> Bool {
        file.withUnsafeBytes {
            let bytes = $0.bindMemory(to: UInt8.self).baseAddress
            return wt_insert_document(session, bytes, $0.count) == 0
                || wt_insert_pict(session, bytes, $0.count) == 0
        }
    }

    /// The same with a picture's pixels, RGBA from the top, to show at so many points.
    public func insert(pixels: Data, width: Int, height: Int, across: Int, down: Int) -> Bool {
        pixels.withUnsafeBytes {
            wt_insert_image(
                session, $0.bindMemory(to: UInt8.self).baseAddress, UInt32(width), UInt32(height),
                UInt16(clamping: across), UInt16(clamping: down)) == 0
        }
    }

    /// The same with a text file.
    public func insert(text: String, lineBreaks: Bool) { wt_insert_text(session, text, lineBreaks ? 1 : 0) }

    /// Edit ▸ Change Case…: 0 Capitalize Words, 1 Lowercase, 2 Uppercase.
    /// The number Go to Page… proposes: the next page's.
    public var nextPage: Int { Int(wt_go_to_page(session, 0)) }
    /// The pages can begin with 0, which for the core is the question before it.
    public func goToPage(_ page: Int) {
        if page > 0 { _ = wt_go_to_page(session, UInt32(clamping: page)) } else { showPage(0) }
    }
    /// Print Preview's third tool: a page counted from 0, whatever its number.
    public func showPage(_ page: Int) { wt_show_page(session, UInt32(max(page, 0))) }
    public func goToSelection() { wt_go_to_selection(session) }

    public func changeCase(_ choice: Int) { wt_change_case(session, Int32(choice)) }

    /// Format ▸ Insert Horizontal Line…, with its dialog's choices, both from 0.
    public func insertLine(_ line: Int, fill: Int) { _ = wt_insert_line(session, Int32(line), Int32(fill)) }

    /// The choices made last time.
    public var lastLine: (line: Int, fill: Int) {
        let both = Int(wt_insert_line(session, -1, 0))
        return (both % 256, both / 256)
    }

    public static let lines = 24, fills = 21

    /// How such a line looks, RGBA from the top.
    public static func picture(ofLine line: Int, fill: Int, across: Int) -> (pixels: Data, width: Int, height: Int)? {
        var (width, height): (UInt32, UInt32) = (0, 0)
        let bytes = wt_line_image(UInt8(clamping: line), UInt8(clamping: fill), UInt16(clamping: across), &width, &height)
        guard let bytes else { return nil }
        let count = 4 * Int(width) * Int(height)
        defer { wt_bytes_free(bytes, count) }
        return (Data(bytes: bytes, count: count), Int(width), Int(height))
    }

    // MARK: The menu at the pointer

    /// What of a page is no text there, but opens in a view of its own.
    public enum Beside: Int32 { case header = 1, footer, footnote }
    /// A right click before its menu opens: what is selected there stays so, a picture is chosen, and elsewhere the
    /// insertion point goes there. Nothing moves beside the text, where it says what is there.
    public func point(x: Double, y: Double) -> Beside? { Beside(rawValue: wt_point_at(session, x, y)) }
    /// For the word with the insertion point, five at most, and none if it is right; `setWords` comes first.
    public var guesses: [String] { decoded(wt_guesses_json(session)) }
    public func put(guess: String) { wt_put_guess(session, guess) }
    /// Whether the chosen picture is not as it was put in, and what makes it so again.
    public var isPictureChanged: Bool { wt_original_size(session, 1) }
    public func restorePicture() { _ = wt_original_size(session, 0) }

    // MARK: Find/Replace

    public enum FindAction: Int32 { case none, find, replace, replaceThenFind, replaceAll }

    /// Does what a button of the Find/Replace window does; nil leaves a field, or the options,
    /// as they were.
    public func find(_ text: String?, replacement: String?, options: FindOptions?, _ action: FindAction) {
        wt_find(session, text, replacement, options.map { Int32($0.rawValue) } ?? -1, action.rawValue)
    }

    public var findState: FindState { decoded(wt_find_json(session)) }

    // MARK: Check Spelling

    public enum SpellingAction: Int32 { case open, check, ignore, learn, forget, checkAfterReplace, close, lookUpSelected }

    /// The words to check with, a list for each language. Each paragraph goes by the one that knows more of its words;
    /// where they do not tell, by that of the paragraph before, and at the start by the first.
    public func setWords(_ lists: [Words]) {
        lists.first.map { wt_set_words(session, $0.words) }
        lists.dropFirst().forEach { wt_add_words(session, $0.words) }
    }
    /// Whether the paragraph with the insertion point, or one `anywhere`, is in none of the lists' languages.
    public func isInAnotherLanguage(anywhere: Bool) -> Bool { wt_in_another_language(session, anywhere) != 0 }
    public func spelling(_ action: SpellingAction) { wt_spelling(session, action.rawValue) }
    public func useGuess(_ index: Int) { wt_use_guess(session, UInt32(clamping: index)) }
    public var spellingState: SpellingState { decoded(wt_spelling_json(session)) }
    /// The words Learn has added, a line each.
    public var learnedWords: String {
        get { taken(wt_learned_words(session)) ?? "" }
        set { wt_set_learned_words(session, newValue) }
    }

    // MARK: Page Setup

    public func set(_ preferences: Preferences) {
        wt_set_preferences(session, preferences.straightQuotes, preferences.centimetres, preferences.dropsChanges)
    }

    public var pageSetup: PageSetup {
        var setup = WtPageSetup()
        wt_page_setup(session, &setup)
        return PageSetup(setup)
    }

    /// OK in the dialog; false if a setting cannot be, and nothing changes then.
    public func setPageSetup(_ setup: PageSetup) -> Bool {
        var setup = setup.c
        return wt_set_page_setup(session, &setup) == 0
    }

    // MARK: Styles

    public func setParagraphStyle(_ number: Int) { wt_paragraph_style(session, UInt8(clamping: number)) }
    public func setCharacterStyle(_ number: Int) { wt_character_style(session, Int32(number)) }
    /// Opens the style's dialog, to change it.
    public func openStyle(_ number: Int) { wt_style_list(session, 4, UInt8(clamping: number)) }
    public func addToStyle() { wt_add_to_style(session) }
    public func removeChanges(fromCharacters: Bool) { wt_style_remove(session, fromCharacters) }

    /// New… in the Paragraph Styles and Character Styles submenus. While a style's dialog is open
    /// the Font, Size and Style menus and the ruler change the style; the key "Return" is its OK
    /// and "alt+period" its Cancel.
    public func newParagraphStyle() { wt_paragraph_style(session, 0) }
    public func newCharacterStyle() { wt_character_style(session, -1) }
    public func nameStyle(_ name: String) { wt_style_dialog_name(session, name) }
    /// The ⌘ Key, the style of the next paragraph (0: this one) and the one it is based on (0: none).
    public func chooseInStyle(key: Int? = nil, next: Int? = nil, base: Int? = nil) {
        wt_style_dialog_choose(session, Int32(key ?? -1), Int32(next ?? -1), Int32(base ?? -1))
    }
    /// Clicks an Affects box, from 0 for Font to 10 for Tabs.
    public func toggleAffects(_ index: Int) { wt_style_affects(session, Int32(index)) }
    public func setTransparent(_ transparent: Bool) { wt_style_transparent(session, transparent) }

    /// Custom ▸ Edit/Delete Style…
    public func openStyleList() { wt_edit_delete_style(session) }
    public enum ListAction: Int32 { case select, delete, edit, cancel }
    public func styleList(_ action: ListAction, _ number: Int = 0) {
        wt_style_list(session, action.rawValue, UInt8(clamping: number))
    }

    /// Custom ▸ Import Styles… from a document of WriteNow 4, MacWrite or Word or an RTF file; false if it cannot
    /// be read.
    public func importStyles(from document: Data) -> Bool {
        document.withUnsafeBytes { wt_import_styles(session, $0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
    }

    /// What the ⌘ Key pop-up offers; nil for a line.
    public var styleKeys: [Styles.Key?] { decoded(wt_style_keys_json(session)) }

    // MARK: Tables

    public enum TableItem: Int32 { case none, insert, textToTable, tableToText }
    public var tableItem: TableItem { TableItem(rawValue: wt_table_item(session)) ?? .none }
    public func insertTable(format: Int, columns: Int, rows: Int) {
        wt_insert_table(session, UInt8(format), UInt32(columns), UInt32(rows))
    }
    public func textToTable(format: Int) { wt_text_to_table(session, UInt8(format)) }
    public func tableToText() { wt_table_to_text(session) }

    /// The palette's tools that change the cells at once.
    public enum TableTool: Int32 {
        case addColumns = 1, addRows, removeColumns, removeRows, cutIntoRows, cutIntoColumns, join
    }
    public func use(_ tool: TableTool) { _ = wt_table_tool(session, tool.rawValue) }
    public func fillCells(_ c: Colour) { wt_table_fill(session, c.red, c.green, c.blue) }
    /// How many cells are chosen, 0 outside a table.
    public var chosenCells: Int { wt_chosen_cells(session) }
    /// Whether they can be joined: several that no other cell lies between.
    public var canJoin: Bool { wt_can_join(session) != 0 }

    /// A line round or between cells, as the core numbers them.
    public enum Border: Int32, CaseIterable {
        case unchanged = -1, none = 0, hairline = 225, single = 1, thick = 3, double = 5, dotted = 17
    }
    /// The Borders dialog's OK: top, right, bottom, left, and between cells the level and the
    /// upright lines.
    public func setBorders(_ borders: [Border]) {
        let all = (0..<6).map { borders.indices.contains($0) ? borders[$0].rawValue : -1 }
        wt_table_borders(session, all)
    }

    /// What those are now, without a change where the chosen cells differ.
    public var borders: [Border] { (0..<6).map { Border(rawValue: wt_table_border(session, $0)) ?? .unchanged } }

    // MARK: Views

    public func show(_ kind: View.Kind) {
        wt_show_view(session, kind == .document ? 0 : kind == .headerfooter ? 1 : 2)
    }

    public func toggleMarkers() { _ = wt_markers(session, 0) }
    public func toggleInvisibles() { _ = wt_invisibles(session, 0) }
    public func toggleGraphics() { _ = wt_graphics_hidden(session, 0) }
    public var showsMarkers: Bool { wt_markers(session, 1) }
    public var showsInvisibles: Bool { wt_invisibles(session, 1) }
    public var hidesGraphics: Bool { wt_graphics_hidden(session, 1) }

    /// The part of the view the window shows. So much of its height is `above` the first page at the start.
    public func setWindow(top: Double, height: Double, above: Double = 0) {
        wt_set_scroll(session, top)
        setWindow(height: height, above: above)
    }

    /// How high a part of the view the window shows.
    public func setWindow(height: Double, above: Double) { wt_set_window_height(session, height, above) }

    public func setClock(_ date: Date, calendar: Calendar = .current) {
        let c = calendar.dateComponents([.year, .month, .day, .hour, .minute], from: date)
        wt_set_clock(
            session, UInt16(clamping: c.year ?? 0), UInt8(clamping: c.month ?? 1), UInt8(clamping: c.day ?? 1),
            UInt8(clamping: c.hour ?? 0), UInt8(clamping: c.minute ?? 0))
    }

    // MARK: What there is to show

    public var view: View { read(wt_view_json(session)) }
    public var format: Format { decoded(wt_format_json(session)) }
    public var reading: Reading { decoded(wt_reading_json(session)) }

    /// How much of the text that is: more than the page where somebody listens. Lines have no break at their end, where a
    /// voice would stop.
    public func setReads(on: Bool) { wt_set_reads(session, on, true) }

    /// Selects a part of the text of `reading`.
    public func select(read range: NSRange) {
        let (start, end) = Self.ends(range)
        wt_read_at(session, start, end, false)
    }
    /// Where a part of it shows, or as much as its first line has; nil if it does not.
    public func rect(read range: NSRange) -> Rect? {
        let (start, end) = Self.ends(range)
        return decoded(wt_read_rect_json(session, start, end))
    }
    /// The place in it of the character that shows at a point of the view; nil if none of it does.
    public func character(x: Double, y: Double) -> Int? {
        let n = wt_read_point(session, x, y)
        return n < 0 ? nil : Int(n)
    }
    /// Types in the place of a part of it; an empty text only takes that out.
    public func type(_ text: String, over range: NSRange) {
        let (start, end) = Self.ends(range)
        wt_type_over(session, start, end, text)
    }
    /// The system may name a range that is nowhere.
    private static func ends(_ range: NSRange) -> (UInt32, UInt32) {
        (UInt32(clamping: range.location), UInt32(clamping: NSMaxRange(range)))
    }
    /// What the Color palette shows, of the text or of the chosen cells.
    public func palette(cells: Bool = false) -> Palette { decoded(wt_palette_json(session, cells)) }
    public var printed: Printed { Printed(self) }
    public var styles: Styles { decoded(wt_styles_json(session)) }

    public enum PreviewView: Int32 { case one, two, many }

    /// Print Preview's layout in a room of this size for `count` printed pages: the row that `page`
    /// is on first, moved on by `turn` rows.
    public func preview(
        width: Double, height: Double, count: Int, view: PreviewView, facing: Bool, page: Int, turn: Int = 0
    ) -> PreviewPages {
        let turn = Int32(clamping: turn)
        return decoded(
            wt_preview_json(session, width, height, UInt32(count), view.rawValue, facing, UInt32(max(page, 0)), turn))
    }

    /// How far down a page at full size is scrolled to have the point `at` down it in the middle.
    public func previewZoomed(height: Double, at: Double) -> Double { wt_preview_zoomed(session, height, at) }

    /// The printed page, counted from 0, with the insertion point.
    public var selectionPage: Int { Int(wt_selection_page(session)) }
    public var count: Count { decoded(wt_count_json(session)) }
    /// Many steps to undo and to redo, or WriteNow's one, which a session has at first. It can be changed at any
    /// time; of the steps only the last one stays then.
    public func setHabits(ofToday today: Bool) { wt_set_habits(session, today) }

    /// "Undo Typing", or "Undo" alone, in English; in WriteNow's habits "Can't Undo", and "Redo Typing" after it was
    /// undone.
    public var undoItem: String { taken(wt_undo_item(session)) ?? "Can't Undo" }
    /// "Redo Typing", or "Redo" alone; in WriteNow's habits "Can't Redo" always.
    public var redoItem: String { taken(wt_redo_item(session)) ?? "Can't Redo" }
    public func undo() { wt_undo(session) }
    public func redo() { wt_redo(session) }

    /// The menu items that are dimmed as things are (spec/menus.md, "Dimmed items"), by their English names.
    public var dimmed: Set<String> { decoded(wt_dimmed_json(session)) }

    /// A picture by the number a piece has for it; nil for one the core cannot draw.
    public func picture(_ id: Int) -> Picture? { wt_picture_json(session, id).map { decoded($0) } }

    /// The pixels of one of its layers, RGBA from the top, once after each `picture`; nil for a text.
    public func pixels(ofPicture id: Int, layer: Int) -> (pixels: Data, width: Int, height: Int)? {
        var (width, height): (UInt32, UInt32) = (0, 0)
        guard let bytes = wt_picture_pixels(session, id, layer, &width, &height) else { return nil }
        let count = 4 * Int(width) * Int(height)
        defer { wt_bytes_free(bytes, count) }
        return (Data(bytes: bytes, count: count), Int(width), Int(height))
    }

    public func pictures(_ of: Pictures.Place) -> Pictures { decoded(wt_pictures_json(session, of.rawValue)) }

    /// Gives a picture as a PNG file, for `rtf`, `wordFile` and `clipboardRTF`.
    public func setPNG(_ png: Data, ofPicture id: Int) {
        png.withUnsafeBytes { wt_picture_png(session, id, $0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        pngs.insert(id)
    }
    public func hasPNG(ofPicture id: Int) -> Bool { pngs.contains(id) }

    // MARK: Files and the clipboard

    /// The document as a WriteNow 4 file.
    public var file: Data { bytes(wt_save) ?? Data() }
    /// The same as WriteNow 2.2; nil if it is too long for that.
    public var olderFile: Data? { bytes(wt_save_older) }
    /// The same as MacWrite; nil if it is too long for that.
    public var macWriteFile: Data? { bytes(wt_save_macwrite) }
    /// The same as Word's .docx, with the pictures that `setPNG` gave.
    public var wordFile: Data { bytes(wt_save_docx) ?? Data() }
    /// What to tell the user about the last of these three, once it is saved: what it does not have of the
    /// document, or, if it is nil, why. Nil if there is nothing to tell.
    public var saidOfCopy: String? { taken(wt_copy_said(session)) }
    /// The same with the place of the selection, for new documents to start with.
    public var defaultDocument: Data { bytes(wt_default_document) ?? Data() }
    public var changed: Bool { wt_changed(session) }
    public func markSaved() { wt_saved(session) }

    /// The .docx that it was just opened from is its own file.
    public func ownDocx() { wt_own_docx(session) }
    /// What would be lost with the last `wordFile` as the document's own file, in words; nil for nothing that its user
    /// does not know of. With `replaces` it takes the place of the .docx that the document was opened from.
    public func docxLost(replaces: Bool) -> String? { taken(wt_docx_lost(session, replaces)) }
    /// The user has seen that, and wants it so.
    public func docxAgreed(replaces: Bool) { wt_docx_agreed(session, replaces) }
    /// `markSaved` with the last `wordFile`.
    public func markDocxSaved() { wt_saved_docx(session) }

    /// The document as it is now, for the copy that is kept of a changed one; nil while it is as it was the last time.
    public func unsavedCopy() -> Snapshot? { wt_copy_new(session).map(Snapshot.init) }
    /// The document, just opened from such a copy, counts as changed; `file` is what the file has that it
    /// was saved in, if there is one.
    public func broughtBack(from file: Data?) {
        guard let file else { return wt_brought_back(session, nil, 0) }
        file.withUnsafeBytes { wt_brought_back(session, $0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
    }

    /// What File ▸ Revert does now: to the saved document while there are changes, else to the one
    /// saved the time before.
    public enum RevertItem: Int32 { case none, saved, backup }
    public var revertItem: RevertItem { RevertItem(rawValue: wt_revert_item(session)) ?? .none }
    /// Does it, as one step that Undo takes back.
    public func revert() { wt_revert(session) }

    /// What was copied or cut last, for other programs and for other documents of WriteThen.
    /// The document as text, with a line feed after each paragraph or each line.
    public func text(lineBreaks: Bool) -> String { taken(wt_export(session, lineBreaks ? 1 : 0)) ?? "" }
    public var rtf: String { taken(wt_export(session, 2)) ?? "" }

    public var clipboardText: String? { taken(wt_clipboard_text(session, 0)) }
    public var clipboardRTF: String? { taken(wt_clipboard_text(session, 1)) }
    /// The text of an RTFD package and its pictures, the first of them "Picture 1.png"; nil if there is none that
    /// has a PNG file.
    public var clipboardRTFD: PackagedText? { wt_clipboard_rtfd_json(session).map { decoded($0) } }
    public var clipboard: Data? { bytes(wt_clipboard) }

    /// Gives Paste what another document's `clipboard` was. Whether it was that.
    public func setClipboard(_ data: Data) -> Bool {
        data.withUnsafeBytes {
            wt_set_clipboard(session, $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
    }

    public func setClipboard(text: String) { wt_set_clipboard_text(session, text) }

    /// What Paste would put in, as a document of its own, for Show Clipboard.
    public func clipboardSession(measurer: TextMeasurer) -> Session? {
        let measured = MeasuredText(measurer)
        return wt_clipboard_session(session, measured.functions).map { Session($0, measured) }
    }

    // MARK: Merging

    /// File ▸ Merge…: the document as a letter, with the records `from` to `to` of its data
    /// document, counted from 1; nil: the first, the last. Nothing if the last comes before the first.
    public func merge(from: Int?, to: Int?) -> Merge? { Merge(self, from: from, to: to) }

    /// The Merge Helper: a command or field name in the place of the selection.
    public func insertMergeText(_ text: String) { wt_insert_merge_text(session, text) }

    /// The name in the letter's DATA command.
    public var dataCommand: String? { taken(wt_data_command(session)) }

    /// The command that names the data document, for the letter's own or at its start; nil when
    /// none was chosen.
    public func insertDataCommand(_ name: String?) { wt_insert_data_command(session, name) }

    // MARK: From C

    private func bytes(
        _ give: (OpaquePointer?, UnsafeMutablePointer<Int>?) -> UnsafeMutablePointer<UInt8>?
    ) -> Data? {
        var count = 0
        guard let bytes = give(session, &count) else { return nil }
        defer { wt_bytes_free(bytes, count) }
        return Data(bytes: bytes, count: count)
    }

}

/// A document as it was at some time.
public final class Snapshot {
    private let made: OpaquePointer

    init(_ made: OpaquePointer) { self.made = made }
    deinit { wt_copy_free(made) }

    /// What `Session.file` was then. Of a book it takes some time, and any thread may ask for it.
    public var file: Data {
        var count = 0
        guard let bytes = wt_copy_bytes(made, &count) else { return Data() }
        defer { wt_bytes_free(bytes, count) }
        return Data(bytes: bytes, count: count)
    }
}

/// A string the core gives away.
func taken(_ text: UnsafeMutablePointer<CChar>?) -> String? {
    guard let text else { return nil }
    defer { wt_string_free(text) }
    return String(cString: text)
}

/// The core's JSON; the header and `Shown.swift` say the same, or this stops the program.
func decoded<Value: Decodable>(_ text: UnsafeMutablePointer<CChar>?) -> Value {
    guard let text else { fatalError("the core gave no \(Value.self)") }
    defer { wt_string_free(text) }
    do {
        let json = Data(bytesNoCopy: text, count: strlen(text), deallocator: .none)
        return try JSONDecoder().decode(Value.self, from: json)
    } catch {
        fatalError("the core gave a \(Value.self) that cannot be read: \(error)")
    }
}

/// The same for what `Fast.swift` reads.
func read<Value: Fast>(_ text: UnsafeMutablePointer<CChar>?) -> Value {
    guard let text else { fatalError("the core gave no \(Value.self)") }
    defer { wt_string_free(text) }
    var json = FastJSON(text)
    guard let value = try? Value(from: &json) else { fatalError("the core gave a \(Value.self) that cannot be read") }
    return value
}
