import CWriteThen
import Foundation

/// A text of another program with its formats, on its way into a document: RTF, a file or from the pasteboard
/// (spec/import.md), or a .docx (docs/docx.md).
public final class RichText {
    /// An image as RGBA from the top, 4000 pixels at most either way.
    public typealias Pixels = (data: Data, width: Int, height: Int)

    let made: OpaquePointer

    /// Nil if the data are neither. `decode` reads the files of its pictures, such as PNG and JPEG; those it cannot
    /// are left out.
    public init?(_ data: Data, decode: (Data) -> Pixels?) {
        let made = data.withUnsafeBytes { wt_rich_new($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        guard let made else { return nil }
        self.made = made
        var (index, length) = (0, 0)
        while let file = wt_rich_image(made, index, &length) {
            if let (pixels, width, height) = decode(Data(bytes: file, count: length)) {
                pixels.withUnsafeBytes {
                    wt_rich_set_image(
                        made, index, $0.bindMemory(to: UInt8.self).baseAddress, UInt32(width), UInt32(height))
                }
            }
            index += 1
        }
    }

    deinit { wt_rich_free(made) }

    /// Once a session has opened it or taken it in: what the user is to know of what is not there; nil for nothing.
    public var said: String? { taken(wt_rich_said(made)) }
}

extension Session {
    /// Opens it: a new document, which nobody has saved yet.
    public convenience init(_ richText: RichText, measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        self.init(wt_rich_open(richText.made, measured.functions), measured)
    }

    /// `broughtBack` of a document that was in this .docx.
    public func broughtBack(from docx: RichText) { wt_rich_brought_back(docx.made, session) }

    /// File ▸ Insert Document/Graphic… with it.
    public func insert(_ richText: RichText) { wt_rich_insert(richText.made, session) }

    /// Gives Paste another program's RTF; `text` is the same without formats.
    public func setClipboard(_ richText: RichText, text: String?) {
        wt_rich_set_clipboard(richText.made, session, text)
    }
}
