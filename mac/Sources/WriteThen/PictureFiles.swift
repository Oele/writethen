import AppKit
import Core

/// Pictures as PNG files, for other programs: those of today do not know QuickDraw's.
extension DrawnPicture {
    /// The picture as sharp as it is, with its size in points. `graphic`, as a piece of a line has it, says
    /// how large it shows and how much of it; without it all of it, as large as it was made.
    func image(_ graphic: Piece.Graphic? = nil) -> NSBitmapImageRep? {
        let (wide, high) = (Double(size.width), Double(size.height))
        let made = [0, 0, high, wide]
        let (frame, whole) = (graphic?.frame ?? made, graphic?.picture ?? made)
        let (across, down) = (whole[3] - whole[1], whole[2] - whole[0])
        let shown = CGSize(width: frame[3] - frame[1], height: frame[2] - frame[0])
        guard across > 0, down > 0, shown.width > 0, shown.height > 0 else { return nil }
        // What the core allows for a picture as it was made, stretched it may not be.
        let own: Double = density * max(wide / across, high / down)
        let most: Double = (Double(1 << 24) / Double(shown.width * shown.height)).squareRoot()
        let dots: Double = min(own, most, 8192 / Double(max(shown.width, shown.height)))
        let (width, height) = (max(1, Int((shown.width * dots).rounded())), max(1, Int((shown.height * dots).rounded())))
        guard
            let context = CGContext(
                data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 4 * width,
                space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return nil }
        context.translateBy(x: 0, y: Double(height))
        context.scaleBy(x: Double(width) / shown.width, y: -Double(height) / shown.height)
        Drawing(context: context, picture: { _ in nil })
            .draw(self, into: CGRect(x: whole[1] - frame[1], y: whole[0] - frame[0], width: across, height: down))
        guard let drawn = context.makeImage() else { return nil }
        let image = NSBitmapImageRep(cgImage: drawn)
        image.size = shown
        return image
    }
}

extension Session {
    /// Gives the core PNG files of the pictures that the RTF of its clipboard or a copy of its document is to have.
    /// Returns the one that is alone on the clipboard, if one is.
    @discardableResult
    func givePNGs(_ of: Pictures.Place) -> Piece.Graphic? {
        let pictures = pictures(of)
        for id in pictures.ids where !hasPNG(ofPicture: id) {
            let image = DrawnPicture(id, of: self)?.image()
            if let png = image?.representation(using: .png, properties: [:]) { setPNG(png, ofPicture: id) }
        }
        return pictures.alone
    }

    /// A picture as a piece has it, as a PNG file.
    private func png(_ graphic: Piece.Graphic) -> Data? {
        DrawnPicture(graphic.id, of: self)?.image(graphic)?.representation(using: .png, properties: [:])
    }

    /// What is on the core's clipboard as a text with its pictures, if it has any: TextEdit and its like see none
    /// in RTF. `givePNGs` comes first.
    var clipboardPackage: Data? {
        guard let text = clipboardRTFD else { return nil }
        var files = ["TXT.rtf": Data(text.rtf.utf8)]
        for (n, graphic) in text.files.enumerated() { files["Picture \(n + 1).png"] = png(graphic) }
        return FileWrapper(directoryWithFileWrappers: files.mapValues { FileWrapper(regularFileWithContents: $0) })
            .serializedRepresentation
    }

    /// Puts what the core's own clipboard holds on `board`.
    func share(on board: NSPasteboard) {
        board.clearContents()
        guard let everything = clipboard else { return }
        board.setData(everything, forType: .writeThen)
        let alone = givePNGs(.clipboard).flatMap(png)
        // Formatted text is what a program takes before a picture, where it knows both.
        if let package = clipboardPackage { board.setData(package, forType: .rtfd) }
        if let alone { board.setData(alone, forType: .png) }
        if let rtf = clipboardRTF { board.setData(Data(rtf.utf8), forType: .rtf) }
        // A program that finds text, even none, may look no further.
        if alone == nil, let text = clipboardText { board.setString(text, forType: .string) }
    }
}
