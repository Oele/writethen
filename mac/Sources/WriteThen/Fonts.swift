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
        /// It has no italic of its own: it is drawn slanted, so much across for one up.
        let slant: Double
    }

    private var faces: [FontKey: Face] = [:]
    /// How many have been made (SelfTest.swift).
    var count: Int { faces.count }

    func face(_ key: FontKey) -> Face {
        if let face = faces[key] { return face }
        let face = makeFace(key)
        faces[key] = face
        return face
    }

    /// Whether a font's letters are letters, by how high and how wide they are. A font of signs has those in their
    /// places, as Webdings has, and nobody could read its name in them. The page does the same (web/page/core.js).
    static func hasLetters(_ font: CTFont) -> Bool {
        let font = CTFontCreateCopyWithAttributes(font, 100, nil, nil)
        let bounds = "xpHlim".utf16.map { letter -> CGRect? in
            var (letter, glyph) = (letter, CGGlyph())
            guard CTFontGetGlyphsForCharacters(font, &letter, &glyph, 1) else { return nil }
            return CTFontGetBoundingRectsForGlyphs(font, .default, &glyph, nil, 1)
        }
        let all = bounds.compactMap { $0 }
        // Another font has those that are not there.
        return all.count < bounds.count || areLetters(all)
    }

    /// The bounds of x, p, H, l, i and m at 100 points.
    private static func areLetters(_ all: [CGRect]) -> Bool {
        let (x, p, h, l, i, m) = (all[0], all[1], all[2], all[3], all[4], all[5])
        return x.maxY > 0 && h.maxY > x.maxY - 1 && l.maxY > x.maxY - 1 && p.minY < x.minY + 1 && i.width < m.width
            // One of capitals only has no tail to its p.
            && (p.minY < x.minY - 5 || i.width < 0.6 * m.width)
    }

    private func makeFace(_ key: FontKey) -> Face {
        let manager = NSFontManager.shared
        let size = CGFloat(key.size) * Self.larger(key.name, CGFloat(key.size))
        var font = Self.plainFont(key.name, size)
        var extra = 0.0
        for style: FontStyle in [.outline, .shadow, .extend] where key.style.contains(style) { extra += 1 }
        if key.style.contains(.condense) { extra -= 1 }
        var thickened = false
        if key.style.contains(.bold) {
            let bold = Self.boldFont(key.name, size) ?? manager.convert(font, toHaveTrait: .boldFontMask)
            if manager.traits(of: bold).contains(.boldFontMask) {
                font = bold
            } else {
                thickened = true
                extra += 1
            }
        }
        var slant = 0.0
        if key.style.contains(.italic) {
            let italic = manager.convert(font, toHaveTrait: .italicFontMask)
            if manager.traits(of: italic).contains(.italicFontMask) { font = italic } else { slant = 0.25 }
        }
        return Face(font: font, extra: extra, thickened: thickened, slant: slant)
    }

    /// The font with a name from a document, or what comes nearest where the Mac has it no more.
    private static func plainFont(_ name: String, _ size: CGFloat) -> NSFont {
        if let known = known(name, size) { return known }
        switch name {
        case "New York":
            return serif(size, .regular)
        case "Chicago":
            return NSFont.systemFont(ofSize: size, weight: .semibold)
        default:
            return NSFont(name: "Helvetica", size: size) ?? NSFont.systemFont(ofSize: size)
        }
    }

    /// The bold of a font that stands in for another, where the Font Manager would take a lighter one.
    private static func boldFont(_ name: String, _ size: CGFloat) -> NSFont? {
        if known(name, size) != nil { return nil }
        switch name {
        case "New York": return serif(size, .bold)
        case "Chicago": return NSFont.systemFont(ofSize: size, weight: .black)
        default: return nil
        }
    }

    private static func known(_ name: String, _ size: CGFloat) -> NSFont? {
        NSFontManager.shared.font(withFamily: name, traits: [], weight: 5, size: size) ?? NSFont(name: name, size: size)
    }

    private static func serif(_ size: CGFloat, _ weight: NSFont.Weight) -> NSFont {
        let font = NSFont.systemFont(ofSize: size, weight: weight)
        return font.fontDescriptor.withDesign(.serif).flatMap { NSFont(descriptor: $0, size: size) } ?? font
    }

    /// What stands in for a font may have small or narrow letters for its size, as the system's serif has for New
    /// York: then it is set larger, by a fifth at most, so that ordinary text is as wide as in the old font
    /// (spec/layout.md).
    private static func larger(_ name: String, _ size: CGFloat) -> CGFloat {
        guard let wide = widths[name] else { return 1 }
        let string = CFAttributedStringCreate(
            nil, ordinary as CFString, [kCTFontAttributeName: plainFont(name, size), kCTKernAttributeName: 0] as CFDictionary)!
        let own = CTLineGetTypographicBounds(CTLineCreateWithAttributedString(string), nil, nil, nil)
        return min(max(wide * size * CGFloat(ordinary.count) / CGFloat(own), 1), 1.2)
    }

    /// How wide a character of ordinary text is in these, in parts of the size.
    private static let widths: [String: CGFloat] = [
        "Chicago": 0.55, "Geneva": 0.48, "Monaco": 0.6, "New York": 0.51, "Palatino": 0.43,
    ]
    private static let ordinary =
        "The meeting is on Saturday the 17th, from 9:30 until noon. There are chairs for forty people."

    /// A line of text without kerning or ligatures, as wide as its characters together.
    /// `wide` draws them that much wider, and `spread` then moves each further from the one before.
    /// The last few pages' are kept: after a letter all of the window is drawn again, and nearly all of it is as it was.
    func line(_ text: String, _ key: FontKey, spread: Double = 0, wide: Double = 1) -> TextLine {
        let place = LineKey(text: text, font: key, spread: spread, wide: wide)
        if let line = lines[place] { return line }
        let line = linesBefore[place] ?? make(text, face(key), spread, wide)
        if lines.count >= Self.mostLines { (linesBefore, lines) = (lines, [:]) }
        lines[place] = line
        return line
    }

    private func make(_ text: String, _ face: Face, _ spread: Double, _ wide: Double) -> TextLine {
        made += 1
        return TextLine(text, face, spread, wide)
    }

    /// How many have been made (SelfTest.swift).
    private(set) var made = 0

    private struct LineKey: Hashable {
        let text: String
        let font: FontKey
        let spread, wide: Double
    }

    /// Those of late, and those of a while before, which go when there are as many new ones.
    private var (lines, linesBefore): ([LineKey: TextLine], [LineKey: TextLine]) = ([:], [:])
    private static let mostLines = 2000

    func width(of character: Character, in key: FontKey) -> Double {
        // An emoji of five, or a letter with an accent of its own: as it is drawn.
        if character.unicodeScalars.count > 1 { return line(String(character), key).width }
        let face = face(key)
        let attributes: [CFString: Any] = [kCTFontAttributeName: face.font]
        let string = CFAttributedStringCreate(nil, String(character) as CFString, attributes as CFDictionary)!
        return CTLineGetTypographicBounds(CTLineCreateWithAttributedString(string), nil, nil, nil) + face.extra
    }

    /// By the size it has in the document: larger letters than that do not make a line higher.
    func reach(of key: FontKey) -> (above: Double, below: Double) {
        let font = face(key).font.withSize(CGFloat(key.size)) as CTFont
        return (CTFontGetAscent(font).rounded(), CTFontGetDescent(font).rounded())
    }

    /// The fonts of WriteNow's time, which are first in the Font menu.
    static let classic = [
        "Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times",
    ]
}

/// Text ready to be drawn. Its glyphs are placed here: Core Text moves pairs like "AW" together
/// as soon as the characters are to be further apart than the font has them.
struct TextLine {
    private let face: Fonts.Face
    private let wide: Double
    private let runs: [(font: CTFont, glyphs: [CGGlyph], places: [CGPoint])]
    let width: Double

    init(_ text: String, _ face: Fonts.Face, _ spread: Double, _ wide: Double) {
        self.face = face
        self.wide = wide
        // All of the line is widened when it is drawn, the room between its characters too.
        let extra = face.extra + spread / wide
        // A kern of 0 switches kerning off.
        let attributes: [CFString: Any] = [
            kCTFontAttributeName: face.font, kCTKernAttributeName: 0, kCTLigatureAttributeName: 0,
        ]
        let string = CFAttributedStringCreate(nil, text as CFString, attributes as CFDictionary)!
        let line = CTLineCreateWithAttributedString(string)
        // How many characters come before each place in the string. A letter with an accent of its own,
        // or a flag, is one.
        var before: [Int] = []
        for (n, character) in text.enumerated() {
            before += Array(repeating: n, count: character.utf16.count)
        }
        var runs: [(font: CTFont, glyphs: [CGGlyph], places: [CGPoint])] = []
        for run in CTLineGetGlyphRuns(line) as! [CTRun] {
            let count = CTRunGetGlyphCount(run)
            var glyphs = [CGGlyph](repeating: 0, count: count)
            var places = [CGPoint](repeating: .zero, count: count)
            var indices = [CFIndex](repeating: 0, count: count)
            let all = CFRange(location: 0, length: 0)
            CTRunGetGlyphs(run, all, &glyphs)
            CTRunGetPositions(run, all, &places)
            CTRunGetStringIndices(run, all, &indices)
            for n in 0..<count { places[n].x += extra * Double(before[indices[n]]) }
            let used = (CTRunGetAttributes(run) as NSDictionary)[kCTFontAttributeName]
            runs.append((used.map { $0 as! CTFont } ?? face.font as CTFont, glyphs, places))
        }
        self.runs = runs
        width = (CTLineGetTypographicBounds(line, nil, nil, nil) + extra * Double(text.count)) * wide
    }

    /// Draws it with its baseline at `place`, in a view that has y going down. With `stroke`, a
    /// pen's width in points, it draws the outlines alone.
    func draw(in context: CGContext, at place: CGPoint, _ colour: CGColor, stroke: Double? = nil) {
        context.saveGState()
        // Right side up, widened, and slanted.
        context.concatenate(CGAffineTransform(a: wide, b: 0, c: face.slant, d: -1, tx: place.x, ty: place.y))
        context.textMatrix = .identity
        context.setFillColor(colour)
        context.setStrokeColor(colour)
        context.setLineJoin(.round)
        context.setLineWidth(stroke ?? face.font.pointSize * 0.04)
        context.setTextDrawingMode(stroke != nil ? .stroke : face.thickened ? .fillStroke : .fill)
        for run in runs { CTFontDrawGlyphs(run.font, run.glyphs, run.places, run.glyphs.count, context) }
        context.restoreGState()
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
