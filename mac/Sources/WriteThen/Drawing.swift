import AppKit
import Core

/// Draws what the core says a view or a printed page shows, in a context whose y goes down and
/// whose unit is the point.
struct Drawing {
    let context: CGContext
    /// How many of the screen's dots a point has: straight lines and boxes go on whole ones, which are sharp at every
    /// zoom. A printed page has them as they are.
    var dots: Double?
    /// How large the page shows, for what a hand has to take hold of.
    var zoom = 1.0
    /// A picture by its number; nil draws a grey box in its place.
    let picture: (Int) -> DrawnPicture?

    private static let black = CGColor(gray: 0, alpha: 1)
    private static let white = CGColor(gray: 1, alpha: 1)
    /// The signs of Show Invisibles.
    static let signs = CGColor.grey(0.541)

    /// The part of a view in `shown`. `highlight` is the selection's colour; without one it is inverted.
    func draw(_ view: View, in shown: CGRect, highlight: CGColor?, caret: Rect?) {
        let visible = { (r: CGRect) in r.minY < shown.maxY && r.maxY > shown.minY }
        let fill = { (r: Rect) in if visible(r.cg) { context.fill(sharp(r.cg)) } }

        if let edge = Look.now.edge {
            context.setFillColor(edge)
            // As wide on the screen at every zoom.
            for page in view.pages { context.fill(sharp(page.cg).insetBy(dx: -1 / zoom, dy: -1 / zoom).intersection(shown)) }
        }
        context.setFillColor(Self.white)
        view.pages.forEach(fill)
        for part in view.fills {
            context.setFillColor(part.color.cg)
            fill(part.rect)
        }
        view.bars.forEach(draw)
        if let highlight {
            context.setFillColor(highlight)
            view.highlight.forEach(fill)
        }
        context.setFillColor(Self.signs)
        for guide in view.guides where visible(guide.rect.cg) {
            if guide.kind == .edge { drawDotted(guide.rect) } else { guide.dots.forEach { context.fill(sharp($0.cg)) } }
        }
        // Letters can reach beyond their line, as those of a font that stands in for another do.
        for line in view.lines + view.decorations
        where visible(CGRect(x: 0, y: line.top, width: 1, height: line.height).insetBy(dx: 0, dy: -8 - line.height / 2)) {
            draw(line)
        }
        if let highlight { shadeSelectedPictures(view, highlight) }
        context.setFillColor(Self.black)
        view.rules.forEach(fill)
        for r in view.dotted where visible(r.cg) { drawDotted(r) }
        if highlight == nil {
            // In one go: where two of them overlap it is not turned back.
            let path = CGMutablePath()
            path.addRects(view.highlight.map(\.cg).filter(visible).map(sharp))
            Classic.invert(path, in: context)
        }
        if let chosen = view.chosen { draw(chosen) }
        if let caret { fill(caret) }
    }

    /// A box with its edges on whole dots of the screen, and at least one wide and high.
    private func sharp(_ r: CGRect) -> CGRect {
        guard let dots else { return r }
        let whole = { (n: Double) in (n * dots).rounded() / dots }
        let (x, y) = (whole(r.minX), whole(r.minY))
        return CGRect(
            x: x, y: y, width: r.width > 0 ? max(whole(r.maxX) - x, 1 / dots) : 0,
            height: r.height > 0 ? max(whole(r.maxY) - y, 1 / dots) : 0)
    }

    /// The width of a dot in a dotted line, which is a point on paper.
    private var dot: Double { dots.map { max($0.rounded(), 1) / $0 } ?? 1 }

    /// A line made of pieces `on` dots long, each `step` from the one before.
    private func dash(_ line: CGRect, on: Double, step: Double) {
        let r = sharp(line)
        if r.width > r.height {
            for x in stride(from: 0, to: r.width, by: step * dot) {
                context.fill(CGRect(x: r.minX + x, y: r.minY, width: min(on * dot, r.width - x), height: r.height))
            }
        } else {
            for y in stride(from: 0, to: r.height, by: step * dot) {
                context.fill(CGRect(x: r.minX, y: r.minY + y, width: r.width, height: min(on * dot, r.height - y)))
            }
        }
    }

    /// A printed page, from the paper's corner.
    func draw(_ page: Printed.Page) {
        draw(page.boxes)
        page.lines.forEach(draw)
        context.setFillColor(Self.black)
        page.rules.forEach { context.fill($0.cg) }
    }

    /// The cells of a printed page's tables.
    func draw(_ boxes: [Printed.Box]) {
        // A cell covers the edge of the one above it, whose line is there.
        for box in boxes {
            context.setFillColor(box.fill.cg)
            context.fill(box.rect.cg)
        }
        context.setFillColor(Self.black)
        for box in boxes {
            box.rules.forEach { context.fill($0.cg) }
            box.dotted.forEach(drawDotted)
        }
    }

    // MARK: Lines

    private func draw(_ line: Line) {
        for piece in line.pieces {
            let baseline = line.top + line.baseline - piece.vertical
            if let graphic = piece.graphic {
                draw(graphic, x: piece.x, y: baseline)
            } else {
                draw(piece, at: baseline)
            }
        }
        let grey = Self.signs
        for sign in line.invisibles ?? [] {
            context.setFillColor(grey)
            context.setStrokeColor(grey)
            context.setLineWidth(1)
            draw(sign, y: line.top + sign.y)
        }
        for icon in line.icons ?? [] { draw(icon, y: line.top + icon.y) }
    }

    private func draw(_ piece: Piece, at baseline: Double) {
        let colour = piece.color.cg
        let words = piece.spread.map { word in
            (line: Fonts.shared.line(word.text, piece.fontKey, spread: word.by, wide: word.wide), x: word.x)
        }
        let put = { (ink: CGColor, by: Double, stroke: Double?) in
            for word in words {
                let place = CGPoint(x: word.x + by, y: baseline + by)
                word.line.draw(in: context, at: place, ink, stroke: stroke)
            }
        }
        if !piece.style.isDisjoint(with: [.outline, .shadow]) {
            if piece.style.contains(.shadow) { put(colour, 1.5, nil) }
            put(colour, 0, 1.5)
            put(Self.white, 0, nil)
        } else {
            put(colour, 0, nil)
        }
        let width = piece.width ?? words.last.map { $0.x + $0.line.width - piece.x } ?? 0
        context.setFillColor(colour)
        if piece.strike {
            let y = (baseline - Double(piece.size) * 0.3).rounded()
            context.fill(sharp(CGRect(x: piece.x, y: y, width: width, height: 1)))
        }
        if piece.underline > 0 { underline(piece, baseline: baseline, width: width) }
    }

    /// The Underline submenu's kinds.
    private func underline(_ piece: Piece, baseline: Double, width: Double) {
        let y = baseline.rounded() + 1
        let bar = { (y: Double, height: Double) in
            context.fill(sharp(CGRect(x: piece.x, y: y, width: width, height: height)))
        }
        let line = CGRect(x: piece.x, y: y, width: width, height: 1)
        switch piece.underline {
        case 2:
            bar(y, 1)
            bar(y + 2, 1)
        case 3: bar(y, 2)
        case 4, 5:
            context.saveGState()
            context.setAlpha(piece.underline == 4 ? 0.5 : 0.75)
            bar(y, 1)
            context.restoreGState()
        case 6: dash(line, on: 4, step: 6)
        case 7: dash(line, on: 1, step: 2)
        default: bar(y, 1)
        }
    }

    private func draw(_ sign: Line.Invisible, y top: Double) {
        switch sign.kind {
        case .space:
            context.fill(sharp(CGRect(x: sign.x, y: top, width: 1, height: 1)))
        case .tab:
            for x in [sign.x, sign.x + sign.width - 1] {
                context.fill(sharp(CGRect(x: x, y: top, width: 1, height: sign.height)))
            }
            context.fill(sharp(CGRect(x: sign.x, y: top + sign.height - 1, width: sign.width, height: 1)))
        case .paragraph:
            let (left, y) = (sign.x + 0.5, top + sign.height - 2.5)
            context.fill(sharp(CGRect(x: sign.x + sign.width - 1, y: top, width: 1, height: y - top)))
            context.fill(sharp(CGRect(x: left, y: y - 0.5, width: sign.width - 0.5, height: 1)))
            context.addLines(between: [
                CGPoint(x: left + 2.5, y: y - 2.5), CGPoint(x: left, y: y), CGPoint(x: left + 2.5, y: y + 2.5),
            ])
            context.strokePath()
        }
    }

    /// A marker, 9 points square, with a letter for what it stands for.
    private func draw(_ icon: Line.Icon, y: Double) {
        let letters: [Line.Icon.Marker: String] = [
            .header: "H", .footer: "F", .footnote: "n", .page: "#", .date: "D", .time: "T", .hyphen: "-",
        ]
        context.setFillColor(Look.now.marker)
        context.fill(sharp(CGRect(x: icon.x, y: y, width: 9, height: 9)))
        label(
            letters[icon.marker] ?? "?", NSFont.boldSystemFont(ofSize: 8), Self.white,
            at: CGPoint(x: icon.x + 4.5, y: y + 7.5), centred: true)
    }

    private func draw(_ bar: View.Bar) {
        let look = Look.now
        context.saveGState()
        defer { context.restoreGState() }
        Look.begin()
        context.setFillColor(look.bar)
        context.fill(sharp(bar.rect.cg))
        let font = look.barFont
        let y = bar.rect.y + bar.rect.height / 2 + 4
        label((bar.footer ? "Footer" : "Header").said, font, Self.black, at: CGPoint(x: bar.rect.x + 8, y: y))
        // The check boxes stand where the core takes their clicks (V6).
        for (x, name, checked) in [(113.0, "Even", bar.even), (171.0, "Odd", bar.odd)] {
            let box = CGRect(x: x, y: bar.rect.y + 3, width: 12, height: 12)
            context.setFillColor(Self.black)
            context.fill(sharp(box))
            context.setFillColor(Self.white)
            context.fill(sharp(box.insetBy(dx: 1, dy: 1)))
            context.setStrokeColor(Self.black)
            context.setLineWidth(1)
            if checked {
                context.strokeLineSegments(between: [
                    CGPoint(x: box.minX, y: box.minY), CGPoint(x: box.maxX, y: box.maxY),
                    CGPoint(x: box.maxX, y: box.minY), CGPoint(x: box.minX, y: box.maxY),
                ])
            }
            label(name.said, font, Self.black, at: CGPoint(x: x + 17, y: y))
        }
    }

    /// A word of the window's own, not of the document.
    private func label(_ text: String, _ font: NSFont, _ colour: CGColor, at place: CGPoint, centred: Bool = false) {
        let attributes: [CFString: Any] = [kCTFontAttributeName: font, kCTForegroundColorAttributeName: colour]
        let string = CFAttributedStringCreate(nil, text as CFString, attributes as CFDictionary)!
        let line = CTLineCreateWithAttributedString(string)
        let width = centred ? CTLineGetTypographicBounds(line, nil, nil, nil) : 0
        context.textMatrix = CGAffineTransform(scaleX: 1, y: -1)
        context.textPosition = CGPoint(x: place.x - width / 2, y: place.y)
        CTLineDraw(line, context)
    }

    // MARK: Pictures

    /// A frame or picture of four sides, from where the picture stands.
    private func placed(_ sides: [Double], x: Double, y: Double) -> CGRect {
        CGRect(x: x + sides[1], y: y + sides[0], width: sides[3] - sides[1], height: sides[2] - sides[0])
    }

    private func draw(_ graphic: Piece.Graphic, x: Double, y: Double) {
        let frame = sharp(placed(graphic.frame, x: x, y: y))
        guard let picture = picture(graphic.id) else {
            context.setFillColor(CGColor(gray: 0.77, alpha: 1))
            context.fill(frame)
            return
        }
        context.saveGState()
        defer { context.restoreGState() }
        context.clip(to: frame)
        draw(picture, into: sharp(placed(graphic.picture, x: x, y: y)))
    }

    /// Draws a picture so that all of it fills `whole`.
    func draw(_ picture: DrawnPicture, into whole: CGRect) {
        guard picture.size.width > 0, picture.size.height > 0 else { return }
        let (across, down) = (whole.width / picture.size.width, whole.height / picture.size.height)
        context.saveGState()
        defer { context.restoreGState() }
        context.translateBy(x: whole.minX, y: whole.minY)
        context.scaleBy(x: across, y: down)
        // Its own points are not the page's.
        let inside = Drawing(context: context, picture: self.picture)
        // As large as it is, but for what brought its edges on whole dots; and not smaller on the screen than that.
        let slack: Double = dots.map { 1 / $0 } ?? 1e-6
        let other: Double = max(abs(whole.width - picture.size.width), abs(whole.height - picture.size.height))
        let isWhole = other <= slack && slack <= 1
        for layer in picture.layers {
            context.saveGState()
            switch layer {
            case .image(let image, let place, let inverts):
                // Pixels of a point each stay as they are; a photograph's are more than that.
                let own = place.width == Double(image.width) && place.height == Double(image.height)
                context.interpolationQuality = isWhole && own ? .none : .high
                if inverts { context.setBlendMode(.difference) }
                // An image is drawn with its y going up.
                context.translateBy(x: place.minX, y: place.maxY)
                context.scaleBy(x: 1, y: -1)
                context.draw(image, in: CGRect(origin: .zero, size: place.size))
            case .text(let text):
                if let clip = text.clip { context.clip(to: placed(clip, x: 0, y: 0)) }
                context.translateBy(x: text.x, y: text.y)
                context.scaleBy(x: text.across, y: text.down)
                if text.inverts {
                    // In one go: where a letter's outline lies over its inside it is not turned back.
                    context.setBlendMode(.difference)
                    context.beginTransparencyLayer(auxiliaryInfo: nil)
                }
                for piece in text.pieces { inside.draw(piece, at: 0) }
                if text.inverts { context.endTransparencyLayer() }
            }
            context.restoreGState()
        }
    }

    /// Selected pictures hide the highlight behind them: they get it over them, half through.
    private func shadeSelectedPictures(_ view: View, _ highlight: CGColor) {
        guard let half = highlight.copy(alpha: 0.5) else { return }
        context.setFillColor(half)
        for line in view.lines {
            for piece in line.pieces {
                guard let graphic = piece.graphic else { continue }
                let r = placed(graphic.frame, x: piece.x, y: line.top + line.baseline - piece.vertical)
                let selected = view.highlight.contains {
                    $0.x <= r.minX && $0.right >= r.maxX && $0.y < r.maxY && $0.bottom > r.minY
                }
                if selected { context.fill(sharp(r)) }
            }
        }
    }

    /// A chosen picture's dotted frame and its handles.
    private func draw(_ chosen: View.Chosen) {
        let f = chosen.frame
        context.setFillColor(Self.black)
        for y in [f.y, f.bottom - 1] { drawDotted(Rect(x: f.x, y: y, width: f.width, height: 1)) }
        for x in [f.x, f.right - 1] { drawDotted(Rect(x: x, y: f.y, width: 1, height: f.height)) }
        let grown = max(1 / zoom, 1)
        for handle in chosen.handles(at: zoom) {
            let r = sharp(handle.rect.cg)
            context.setFillColor(Self.black)
            context.fill(r)
            guard handle.kind != .corner else { continue }
            context.setFillColor(Self.white)
            context.fill(sharp(r.insetBy(dx: max(dot, grown), dy: max(dot, grown))))
            // An arrow the way the handle goes.
            context.setFillColor(Self.black)
            let arrow: [(Double, Double)] =
                handle.kind == .right ? [(-2, -2.5), (2.5, 0), (-2, 2.5)] : [(-2.5, -2), (0, 2.5), (2.5, -2)]
            context.addLines(between: arrow.map { CGPoint(x: r.midX + $0.0 * grown, y: r.midY + $0.1 * grown) })
            context.fillPath()
        }
    }

    /// Black for a point, nothing for a point, and so on.
    private func drawDotted(_ r: Rect) { dash(r.cg, on: 1, step: 2) }
}

/// A picture of the core's, ready to draw.
final class DrawnPicture {
    enum Layer {
        case image(CGImage, CGRect, inverts: Bool)
        /// QuickDraw has a `Picture` too, which AppKit still brings in.
        case text(Core.Picture.Layer.Text)
    }

    let size: CGSize
    /// How many pixels a point needs for all that is in it to show.
    let density: Double
    let layers: [Layer]

    /// The one with this number in the session's pieces; nil if the core cannot draw it.
    init?(_ id: Int, of session: Session) {
        guard let picture = session.picture(id) else { return nil }
        size = CGSize(width: picture.width, height: picture.height)
        density = picture.density
        layers = picture.layers.enumerated().compactMap { n, layer in
            if let text = layer.text { return .text(text) }
            guard let place = layer.paint ?? layer.invert, let (pixels, width, height) = session.pixels(ofPicture: id, layer: n),
                let image = CGImage.of(pixels, width: width, height: height)
            else { return nil }
            let rect = CGRect(x: place[0], y: place[1], width: place[2], height: place[3])
            return .image(image, rect, inverts: layer.invert != nil)
        }
    }
}
