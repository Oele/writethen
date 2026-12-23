import AppKit
import Core

/// The Mac's fonts as documents name them: they measure for the core and draw for the window,
/// so both put every character in the same place.
final class Fonts: TextMeasurer {
    static let shared = Fonts()

    struct Face {
        let font: NSFont
        /// What a character is wider than the font's own: QuickDraw's styles add a point each.
        let extra: Double
        /// The font has no bold of its own: its outlines are drawn thicker.
        let thickened: Bool
    }

    private var faces: [FontKey: Face] = [:]

    func face(_ key: FontKey) -> Face {
        if let face = faces[key] { return face }
        let face = makeFace(key)
        faces[key] = face
        return face
    }

    private func makeFace(_ key: FontKey) -> Face {
        let manager = NSFontManager.shared
        let size = CGFloat(key.size)
        var font = plainFont(key.name, size)
        var extra = 0.0
        for style: FontStyle in [.outline, .shadow, .extend] where key.style.contains(style) { extra += 1 }
        if key.style.contains(.condense) { extra -= 1 }
        var thickened = false
        if key.style.contains(.bold) {
            let bold = manager.convert(font, toHaveTrait: .boldFontMask)
            if manager.traits(of: bold).contains(.boldFontMask) {
                font = bold
            } else {
                thickened = true
                extra += 1
            }
        }
        if key.style.contains(.italic) {
            let italic = manager.convert(font, toHaveTrait: .italicFontMask)
            if manager.traits(of: italic).contains(.italicFontMask) {
                font = italic
            } else {
                var slant = CGAffineTransform(a: 1, b: 0, c: 0.25, d: 1, tx: 0, ty: 0)
                font = CTFontCreateCopyWithAttributes(font as CTFont, size, &slant, nil) as NSFont
            }
        }
        return Face(font: font, extra: extra, thickened: thickened)
    }

    /// The font with a name from a document, or what comes nearest where the Mac has it no more.
    private func plainFont(_ name: String, _ size: CGFloat) -> NSFont {
        let known =
            NSFontManager.shared.font(withFamily: name, traits: [], weight: 5, size: size)
            ?? NSFont(name: name, size: size)
        if let known { return known }
        switch name {
        case "New York":
            let serif = NSFont.systemFont(ofSize: size).fontDescriptor.withDesign(.serif)
            return serif.flatMap { NSFont(descriptor: $0, size: size) } ?? NSFont.systemFont(ofSize: size)
        case "Chicago":
            return NSFont.systemFont(ofSize: size, weight: .semibold)
        default:
            return NSFont(name: "Helvetica", size: size) ?? NSFont.systemFont(ofSize: size)
        }
    }

    /// A line of text without kerning or ligatures, as wide as its characters together.
    /// `stroke` is a pen's width in points: it draws the outlines alone.
    func line(_ text: String, _ key: FontKey, colour: CGColor, stroke: Double? = nil) -> CTLine {
        let face = face(key)
        var attributes: [CFString: Any] = [
            kCTFontAttributeName: face.font,
            kCTForegroundColorAttributeName: colour,
            kCTStrokeColorAttributeName: colour,
            kCTKernAttributeName: face.extra,
            kCTLigatureAttributeName: 0,
        ]
        if let stroke {
            attributes[kCTStrokeWidthAttributeName] = 100 * stroke / Double(key.size)
        } else if face.thickened {
            attributes[kCTStrokeWidthAttributeName] = -4.0
        }
        let string = CFAttributedStringCreate(nil, text as CFString, attributes as CFDictionary)!
        return CTLineCreateWithAttributedString(string)
    }

    func width(of character: Unicode.Scalar, in key: FontKey) -> Double {
        let face = face(key)
        let attributes: [CFString: Any] = [kCTFontAttributeName: face.font]
        let string = CFAttributedStringCreate(nil, String(character) as CFString, attributes as CFDictionary)!
        return CTLineGetTypographicBounds(CTLineCreateWithAttributedString(string), nil, nil, nil) + face.extra
    }

    func reach(of key: FontKey) -> (above: Double, below: Double) {
        let font = face(key).font as CTFont
        return (CTFontGetAscent(font).rounded(), CTFontGetDescent(font).rounded())
    }

    /// The Font menu: the fonts of WriteNow's time first, then the others of this Mac.
    static let classic = [
        "Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times",
    ]

    static var others: [String] {
        NSFontManager.shared.availableFontFamilies.filter { !classic.contains($0) && !$0.hasPrefix(".") }
    }
}

extension Colour {
    var cg: CGColor {
        CGColor(
            srgbRed: CGFloat(red) / 65535, green: CGFloat(green) / 65535, blue: CGFloat(blue) / 65535, alpha: 1)
    }
}

extension Rect {
    var cg: CGRect { CGRect(x: x, y: y, width: width, height: height) }
}
