// The clipboard as a program like TextEdit uses it, by the same calls of the system (AppKit), without that program.
//   clip put FILE.rtf|FILE.rtfd   what such a program puts there when all of that document is copied
//   clip get                      the kinds that are there, and what such a program would paste, piece by piece
import AppKit

let board = NSPasteboard.general
let words = CommandLine.arguments
if words.count > 2, words[1] == "put" {
    let text = try! NSAttributedString(url: URL(fileURLWithPath: words[2]), options: [:], documentAttributes: nil)
    // As NSTextView does: with pictures also RTFD.
    let view = NSTextView(frame: NSRect(x: 0, y: 0, width: 500, height: 500))
    view.isRichText = true
    view.importsGraphics = true
    view.textStorage!.setAttributedString(text)
    view.selectAll(nil)
    view.copy(nil)
    print(board.types!.map(\.rawValue).joined(separator: " "))
} else {
    print("kinds:", board.types!.map(\.rawValue).joined(separator: " "))
    let view = NSTextView(frame: NSRect(x: 0, y: 0, width: 500, height: 500))
    view.isRichText = true
    view.importsGraphics = true
    view.paste(nil)
    let all = view.textStorage!
    all.enumerateAttributes(in: NSRange(location: 0, length: all.length)) { with, range, _ in
        let font = with[.font] as? NSFont
        let picture = (with[.attachment] as? NSTextAttachment).map { " PICTURE \($0.fileWrapper?.preferredFilename ?? "") \($0.fileWrapper?.regularFileContents?.count ?? 0)" } ?? ""
        print("  \(String(reflecting: all.attributedSubstring(from: range).string)) \(font?.fontName ?? "no font") \(font?.pointSize ?? 0)\(picture)")
    }
}
