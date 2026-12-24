import AppKit

/// Classic's drawing (Look.swift): black on white in whole dots, with letters of its own (font/). A
/// dot is a point, so that it is two pixels wide on a Retina screen. Everything here is drawn in
/// views whose y goes down.
enum Classic {
    static let black = CGColor(gray: 0, alpha: 1)
    static let white = CGColor(gray: 1, alpha: 1)

    /// The letters, sharp at 16 points alone; the font is not registered, so no menu has it.
    static let font = letters([])
    /// The same with small digits, for the ruler and the pages' numbers.
    static let numbers = letters([[kCTFontOpenTypeFeatureTag: "ss01", kCTFontOpenTypeFeatureValue: 1]])

    private static func letters(_ features: [[CFString: Any]]) -> NSFont {
        guard let file = Bundle.main.url(forResource: "classic", withExtension: "ttf"),
            let found = CTFontManagerCreateFontDescriptorsFromURL(file as CFURL) as? [CTFontDescriptor], let one = found.first
        else { return .boldSystemFont(ofSize: 12) }
        let attributes = [kCTFontFeatureSettingsAttribute: features] as CFDictionary
        return CTFontCreateWithFontDescriptor(CTFontDescriptorCreateCopyWithAttributes(one, attributes), 16, nil) as NSFont
    }

    // MARK: Patterns

    /// Every other dot, one dot of four, and every other dot white, over what is not to be had now.
    static let grey = pattern { ($0 + $1) % 2 == 0 ? black : white }
    static let light = pattern { $0 % 2 == 0 && $1 % 2 == 0 ? black : white }
    private static let veil = pattern { ($0 + $1) % 2 == 0 ? white : .clear }

    private static func pattern(_ colour: (Int, Int) -> CGColor) -> CGImage {
        let side = 64
        let dots = canvas(side, side)
        for x in 0..<side {
            for y in 0..<side {
                dots.setFillColor(colour(x, y))
                dots.fill(CGRect(x: x, y: y, width: 1, height: 1))
            }
        }
        return dots.makeImage()!
    }

    private static func canvas(_ width: Int, _ height: Int) -> CGContext {
        CGContext(
            data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    }

    static func tile(_ dots: CGImage, over place: CGRect, in context: CGContext) {
        context.saveGState()
        context.clip(to: place)
        context.interpolationQuality = .none
        context.draw(dots, in: CGRect(x: 0, y: 0, width: dots.width, height: dots.height), byTiling: true)
        context.restoreGState()
    }

    static func dim(_ place: CGRect, in context: CGContext) { tile(veil, over: place, in: context) }

    // MARK: Shapes

    /// Draws in the current view without smoothing any edges.
    static func plainly(_ draw: (CGContext) -> Void) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        context.saveGState()
        context.setShouldAntialias(false)
        context.setShouldSmoothFonts(false)
        context.interpolationQuality = .none
        draw(context)
        context.restoreGState()
    }

    /// White with a black line round it, `line` dots wide.
    static func box(_ place: CGRect, line: Double = 1, in context: CGContext) {
        context.setFillColor(black)
        context.fill(place)
        context.setFillColor(white)
        context.fill(place.insetBy(dx: line, dy: line))
    }

    /// Black becomes white and white black.
    static func invert(_ place: CGPath, in context: CGContext) {
        context.saveGState()
        context.setBlendMode(.difference)
        context.setFillColor(white)
        context.addPath(place)
        context.fillPath()
        context.restoreGState()
    }

    static func invert(_ place: CGRect, in context: CGContext) { invert(CGPath(rect: place, transform: nil), in: context) }

    /// A rectangle with round corners, made of whole dots.
    static func rounded(_ place: CGRect, _ radius: Double) -> CGPath {
        let path = CGMutablePath()
        for row in 0..<Int(radius) {
            let up = radius - Double(row) - 0.5
            let gap = (radius - (radius * radius - up * up).squareRoot()).rounded()
            for y in [place.minY + Double(row), place.maxY - Double(row) - 1] {
                path.addRect(CGRect(x: place.minX + gap, y: y, width: place.width - 2 * gap, height: 1))
            }
        }
        path.addRect(place.insetBy(dx: 0, dy: radius.rounded(.down)))
        return path
    }

    static func fill(_ path: CGPath, _ colour: CGColor, in context: CGContext) {
        context.setFillColor(colour)
        context.addPath(path)
        context.fillPath()
    }

    /// Draws a shape in whole dots, however fine the screen is.
    static func stamp(_ place: CGRect, in context: CGContext, _ draw: (CGContext) -> Void) {
        let place = place.integral
        let dots = canvas(max(1, Int(place.width)), max(1, Int(place.height)))
        dots.setShouldAntialias(false)
        dots.translateBy(x: -place.minX, y: -place.minY)
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(cgContext: dots, flipped: true)
        draw(dots)
        NSGraphicsContext.restoreGraphicsState()
        context.saveGState()
        context.interpolationQuality = .none
        dots.makeImage().map { context.draw($0, in: place) }
        context.restoreGState()
    }

    static func dottedLine(_ place: CGRect, _ colour: CGColor = black, in context: CGContext) {
        context.setFillColor(colour)
        for x in stride(from: place.minX, to: place.maxX, by: 2) {
            context.fill(CGRect(x: x, y: place.minY, width: 1, height: 1))
        }
    }

    /// A dotted line round a place, where the keyboard is.
    static func dottedBox(_ r: CGRect, _ colour: CGColor = black, in context: CGContext) {
        dottedLine(CGRect(x: r.minX, y: r.minY, width: r.width, height: 1), colour, in: context)
        dottedLine(CGRect(x: r.minX, y: r.maxY - 1, width: r.width, height: 1), colour, in: context)
        for y in stride(from: r.minY, to: r.maxY, by: 2) {
            for x in [r.minX, r.maxX - 1] { context.fill(CGRect(x: x, y: y, width: 1, height: 1)) }
        }
    }

    /// The same round a place of a view, while that has the keyboard.
    static func ring(_ place: CGRect, of view: NSView) {
        guard Look.isClassic, Look.hasKeys(view) else { return }
        plainly { dottedBox(place, in: $0) }
    }

    // MARK: Words

    private static func line(_ text: String, _ font: NSFont) -> CTLine {
        // The font's colour is the context's.
        let attributes: [CFString: Any] = [kCTFontAttributeName: font, kCTForegroundColorFromContextAttributeName: true]
        return CTLineCreateWithAttributedString(CFAttributedStringCreate(nil, text as CFString, attributes as CFDictionary)!)
    }

    static func width(of text: String) -> Double {
        CTLineGetTypographicBounds(line(text, font), nil, nil, nil).rounded(.up)
    }

    /// Words on a baseline; those that do not fit in `room` end in "…".
    static func draw(_ text: String, x: Double, baseline: Double, room: Double = .infinity, in context: CGContext) {
        var words = line(text, font)
        if width(of: text) > room, let cut = CTLineCreateTruncatedLine(words, room, .end, line("…", font)) { words = cut }
        context.setFillColor(black)
        context.textMatrix = CGAffineTransform(scaleX: 1, y: -1)
        context.textPosition = CGPoint(x: x.rounded(), y: baseline)
        CTLineDraw(words, context)
    }

    // MARK: Pictures

    /// What stands for macOS's symbols: lines between places on a square of 24 dots.
    private static let icons = [
        "text.alignleft": "4,6 19,6;4,9 14,9;4,12 19,12;4,15 14,15;4,18 17,18",
        "text.justify": "4,6 19,6;4,9 19,9;4,12 19,12;4,15 19,15;4,18 19,18",
        "text.aligncenter": "4,6 19,6;7,9 16,9;4,12 19,12;7,15 16,15;5,18 18,18",
        "text.alignright": "4,6 19,6;9,9 19,9;4,12 19,12;9,15 19,15;6,18 19,18",
        "less space": "4,5 19,5;4,7 19,7;4,9 19,9;4,11 19,11;4,13 19,13;4,15 19,15;4,17 19,17;4,19 19,19",
        "more space": "4,5 19,5;4,10 19,10;4,15 19,15;4,20 19,20",
        "rectangle.portrait": "7,4 17,4 17,20 7,20 7,4",
        "rectangle.split.2x1": "3,6 11,6 11,18 3,18 3,6;13,6 21,6 21,18 13,18 13,6",
        "book": "3,6 21,6 21,18 3,18 3,6;12,6 12,18",
        "rectangle.split.2x2": "6,3 18,3 18,11 6,11 6,3;12,3 12,11;6,13 18,13 18,21 6,21 6,13;12,13 12,21",
        "square.grid.3x3": "4,3 8,3 8,8 4,8 4,3;10,3 14,3 14,8 10,8 10,3;16,3 20,3 20,8 16,8 16,3"
            + ";4,10 8,10 8,15 4,15 4,10;10,10 14,10 14,15 10,15 10,10;16,10 20,10 20,15 16,15 16,10"
            + ";4,17 8,17 8,21 4,21 4,17;10,17 14,17 14,21 10,21 10,17;16,17 20,17 20,21 16,21 16,17",
        "plus.magnifyingglass": "8,4 12,4 15,7 15,11 12,14 8,14 5,11 5,7 8,4;14,14 19,19;15,14 20,19;8,9 12,9;10,7 10,11",
        "minus.magnifyingglass": "8,4 12,4 15,7 15,11 12,14 8,14 5,11 5,7 8,4;14,14 19,19;15,14 20,19;8,9 12,9",
        "hand.raised": "8,13 8,6 9,5 10,6 10,11;11,11 11,4 12,3 13,4 13,11;14,11 14,5 15,4 16,5 16,12"
            + ";17,12 17,8 18,7 19,8 19,15 17,19 17,21;10,21 10,19 8,17 5,13 5,12 6,11 8,13",
        "arrowshape.turn.up.left": "9,8 9,3 20,3 20,21 9,21 9,16;3,12 14,12;11,9 14,12 11,15",
    ]

    static func icon(_ name: String) -> NSImage? {
        guard let lines = icons[name] else { return nil }
        let square = CGRect(x: 0, y: 0, width: 24, height: 24)
        return NSImage(size: square.size, flipped: true) { _ in
            plainly { stamp(square, in: $0) { draw(lines, in: $0) } }
            return true
        }
    }

    private static func draw(_ lines: String, in dots: CGContext) {
        dots.setLineCap(.square)
        for line in lines.split(separator: ";") {
            let points = line.split(separator: " ").map { $0.split(separator: ",").compactMap { Double($0) } }
            dots.addLines(between: points.map { CGPoint(x: $0[0] + 0.5, y: $0[1] + 0.5) })
            dots.strokePath()
        }
    }

    /// A square button of a bar with its picture, and the same pressed.
    static func boxed(_ icon: NSImage?, pressed: Bool = false) -> NSImage {
        NSImage(size: NSSize(width: cell + 1, height: cell + 1), flipped: true) { place in
            plainly {
                box(place, in: $0)
                icon?.draw(in: NSRect(x: 1, y: 1, width: 24, height: 24), from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
                if pressed { invert(place.insetBy(dx: 1, dy: 1), in: $0) }
            }
            return true
        }
    }

    /// From one button of a bar to the next, which share the line between them.
    static let cell = 25.0

    /// A triangle of `rows` rows, wide at its foot, that points down or up from the foot at `y`, or
    /// right or left from the one at `x`.
    static func triangle(_ way: Way, x: Double, y: Double, rows: Int = 5, in context: CGContext) {
        context.setFillColor(black)
        for row in 0..<rows {
            let (n, long) = (Double(row), Double(2 * (rows - row)))
            switch way {
            case .down: context.fill(CGRect(x: x + n, y: y + n, width: long, height: 1))
            case .up: context.fill(CGRect(x: x + n, y: y - n - 1, width: long, height: 1))
            case .right: context.fill(CGRect(x: x + n, y: y + n, width: 1, height: long))
            case .left: context.fill(CGRect(x: x - n - 1, y: y + n, width: 1, height: long))
            }
        }
    }

    enum Way { case up, down, left, right }
}
