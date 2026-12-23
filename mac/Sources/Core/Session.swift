import CWriteThen
import Foundation

/// One document being edited: the Rust core's session.
public final class Session {
    private let session: OpaquePointer
    /// The core's measuring functions point at it.
    private let measured: MeasuredText

    private init(_ session: OpaquePointer, _ measured: MeasuredText) {
        (self.session, self.measured) = (session, measured)
    }

    /// A new, empty document.
    public convenience init(measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        self.init(wt_session_new(measured.functions), measured)
    }

    /// Opens a WriteNow 4 document; nil if it cannot be read.
    public convenience init?(document: Data, measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        let session = document.withUnsafeBytes {
            wt_session_open($0.bindMemory(to: UInt8.self).baseAddress, $0.count, measured.functions)
        }
        guard let session else { return nil }
        self.init(session, measured)
    }

    /// Opens a text file; with `lineBreaks` its lines were broken by hand.
    public convenience init(text: String, lineBreaks: Bool, measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        self.init(wt_session_open_text(text, lineBreaks ? 1 : 0, measured.functions), measured)
    }

    deinit { wt_session_free(session) }

    // MARK: Editing

    public func type(_ text: String) { wt_type(session, text) }

    /// A key by the name the core knows it by: "Left", "shift+Right", "alt+z" (alt is Command,
    /// super Option). Whether it knows the key.
    @discardableResult
    public func key(_ name: String) -> Bool { wt_key(session, name) == 0 }

    public func click(x: Double, y: Double, count: Int) { wt_click(session, x, y, UInt8(min(count, 3))) }
    public func extend(x: Double, y: Double) { wt_extend(session, x, y) }
    public func release() { wt_release(session) }
    public func clear() { wt_clear(session) }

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

    public func align(_ alignment: Int) { wt_ruler_align(session, UInt32(alignment)) }

    public enum Marker: UInt32 { case left, firstLine, right }
    public enum MarkerKey: UInt32 { case none, shift, command }

    public func dropMarker(_ marker: Marker, at place: Double, with key: MarkerKey) {
        wt_ruler_marker(session, marker.rawValue, place, key.rawValue)
    }

    /// Drags a tab stop: from nowhere, a new one; to nowhere, off the ruler.
    public func dragTab(from: Double?, to: Double?, kind: Int) {
        wt_ruler_tab(session, from ?? -1, to ?? -1, UInt32(kind))
    }

    public func setSpacing(_ points: Double, fixed: Bool) { wt_ruler_spacing(session, points, fixed) }

    public enum Insertion: Int32 { case pageNumber, softHyphen, pageBreak, columnBreak }
    public func insert(_ what: Insertion) { wt_insert(session, what.rawValue) }

    /// Format ▸ Insert Date/Time…, with its dialog's choices.
    public func insertDate(time: Bool, updating: Bool) {
        wt_insert(session, 4)
        for action: Int32 in [time ? 2 : 1, updating ? 4 : 3, 5] { wt_date_time(session, action) }
    }

    /// Format ▸ Insert Document/Graphic… with a PICT file or a WriteNow 4 document.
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
    public func changeCase(_ choice: Int) { wt_change_case(session, Int32(choice)) }

    // MARK: Styles

    public func setParagraphStyle(_ number: Int) { wt_paragraph_style(session, UInt8(clamping: number)) }
    public func setCharacterStyle(_ number: Int) { wt_character_style(session, Int32(number)) }
    public func addToStyle() { wt_add_to_style(session) }
    public func removeChanges(fromCharacters: Bool) { wt_style_remove(session, fromCharacters) }

    // MARK: Tables

    public enum TableItem: Int32 { case none, insert, textToTable, tableToText }
    public var tableItem: TableItem { TableItem(rawValue: wt_table_item(session)) ?? .none }
    public func insertTable(format: Int, columns: Int, rows: Int) {
        wt_insert_table(session, UInt8(format), UInt32(columns), UInt32(rows))
    }
    public func textToTable(format: Int) { wt_text_to_table(session, UInt8(format)) }
    public func tableToText() { wt_table_to_text(session) }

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

    /// The part of the view the window shows.
    public func setWindow(top: Double, height: Double) {
        wt_set_scroll(session, top)
        wt_set_window_height(session, height)
    }

    public func setClock(_ date: Date, calendar: Calendar = .current) {
        let c = calendar.dateComponents([.year, .month, .day, .hour, .minute], from: date)
        wt_set_clock(
            session, UInt16(clamping: c.year ?? 0), UInt8(clamping: c.month ?? 1), UInt8(clamping: c.day ?? 1),
            UInt8(clamping: c.hour ?? 0), UInt8(clamping: c.minute ?? 0))
    }

    // MARK: What there is to show

    public var view: View { decoded(wt_view_json(session)) }
    public var format: Format { decoded(wt_format_json(session)) }
    public var printed: Printed { decoded(wt_print_json(session)) }
    public var styles: Styles { decoded(wt_styles_json(session)) }
    public var count: Count { decoded(wt_count_json(session)) }
    /// "Undo Typing", "Redo Paste", or "Can't Undo".
    public var undoItem: String { taken(wt_undo_item(session)) ?? "Can't Undo" }

    /// A picture's pixels, RGBA from the top, by the number a piece has for it; nil for one the
    /// core cannot draw.
    public func picture(_ id: Int) -> (pixels: Data, width: Int, height: Int)? {
        var (width, height): (UInt32, UInt32) = (0, 0)
        guard let bytes = wt_graphic(session, id, &width, &height) else { return nil }
        let count = 4 * Int(width) * Int(height)
        defer { wt_bytes_free(bytes, count) }
        return (Data(bytes: bytes, count: count), Int(width), Int(height))
    }

    // MARK: Files and the clipboard

    /// The document as a WriteNow 4 file.
    public var file: Data { bytes(wt_save) ?? Data() }
    public var changed: Bool { wt_changed(session) }
    public func markSaved() { wt_saved(session) }

    /// What was copied or cut last, for other programs and for other documents of WriteThen.
    public var clipboardText: String? { taken(wt_clipboard_text(session, 0)) }
    public var clipboardRTF: String? { taken(wt_clipboard_text(session, 1)) }
    public var clipboard: Data? { bytes(wt_clipboard) }

    /// Gives Paste what another document's `clipboard` was. Whether it was that.
    public func setClipboard(_ data: Data) -> Bool {
        data.withUnsafeBytes {
            wt_set_clipboard(session, $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
    }

    public func setClipboard(text: String) { wt_set_clipboard_text(session, text) }

    // MARK: From C

    private func bytes(
        _ give: (OpaquePointer?, UnsafeMutablePointer<Int>?) -> UnsafeMutablePointer<UInt8>?
    ) -> Data? {
        var count = 0
        guard let bytes = give(session, &count) else { return nil }
        defer { wt_bytes_free(bytes, count) }
        return Data(bytes: bytes, count: count)
    }

    private func taken(_ text: UnsafeMutablePointer<CChar>?) -> String? {
        guard let text else { return nil }
        defer { wt_string_free(text) }
        return String(cString: text)
    }

    /// The core's JSON; the header and `Shown.swift` say the same, or this stops the program.
    private func decoded<Value: Decodable>(_ text: UnsafeMutablePointer<CChar>?) -> Value {
        guard let text else { fatalError("the core gave no \(Value.self)") }
        defer { wt_string_free(text) }
        do {
            let json = Data(bytesNoCopy: text, count: strlen(text), deallocator: .none)
            return try JSONDecoder().decode(Value.self, from: json)
        } catch {
            fatalError("the core gave a \(Value.self) that cannot be read: \(error)")
        }
    }
}
