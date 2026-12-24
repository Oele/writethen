import CWriteThen
import Foundation

/// RTF, a file or from the pasteboard, on its way into a document (spec/import.md).
public final class RichText {
    /// An image as RGBA from the top, 4000 pixels at most either way.
    public typealias Pixels = (data: Data, width: Int, height: Int)

    let rtf: OpaquePointer

    /// Nil if the data are no RTF. `decode` reads the PNG and JPEG files in it; those it cannot are left out.
    public init?(_ data: Data, decode: (Data) -> Pixels?) {
        let made = data.withUnsafeBytes { wt_rtf_new($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        guard let made else { return nil }
        rtf = made
        var (index, length) = (0, 0)
        while let file = wt_rtf_image(made, index, &length) {
            if let (pixels, width, height) = decode(Data(bytes: file, count: length)) {
                pixels.withUnsafeBytes {
                    wt_rtf_set_image(
                        made, index, $0.bindMemory(to: UInt8.self).baseAddress, UInt32(width), UInt32(height))
                }
            }
            index += 1
        }
    }

    deinit { wt_rtf_free(rtf) }
}

extension Session {
    /// Opens an RTF file: a new document, which nobody has saved yet.
    public convenience init(_ richText: RichText, measurer: TextMeasurer) {
        let measured = MeasuredText(measurer)
        self.init(wt_rtf_open(richText.rtf, measured.functions), measured)
    }

    /// File ▸ Insert Document/Graphic… with an RTF file.
    public func insert(_ richText: RichText) { wt_rtf_insert(richText.rtf, session) }

    /// Gives Paste another program's text with its formats; `text` is the same without them.
    public func setClipboard(_ richText: RichText, text: String?) {
        wt_rtf_set_clipboard(richText.rtf, session, text)
    }
}
