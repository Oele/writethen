import AppKit
import Core

/// Where somebody stops who has never seen WriteThen before: a second window, a letter from Word and back to it, a word
/// that was found.
extension SelfTest {
    func firstDay() throws {
        icon()
    }

    /// The Finder and the title bars have the icon from here, and not from the file itself.
    private func icon() {
        let icon = NSWorkspace.shared.icon(forFile: Bundle.main.bundlePath)
        let colours = { (size: Int, draw: (NSRect) -> Void) -> [CGFloat] in
            guard
                let image = NSBitmapImageRep(
                    bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4,
                    hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
            else { return [] }
            NSGraphicsContext.saveGraphicsState()
            defer { NSGraphicsContext.restoreGraphicsState() }
            NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: image)
            let place = NSRect(x: 0, y: 0, width: size, height: size)
            NSColor.white.setFill()
            place.fill()
            draw(place)
            return (0..<size * size).flatMap { n -> [CGFloat] in
                let colour = image.colorAt(x: n % size, y: n / size)
                return [colour?.redComponent ?? 0, colour?.greenComponent ?? 0, colour?.blueComponent ?? 0]
            }
        }
        for size in [16, 32] {
            let small = colours(size) { icon.draw(in: $0) }
            let large = colours(size) { icon.representations.max { $0.pixelsWide < $1.pixelsWide }?.draw(in: $0) }
            let apart = zip(small, large).reduce(0) { $0 + abs($1.0 - $1.1) } / CGFloat(max(small.count, 1))
            expect(apart < 0.2, "the icon in \(size) points is the large one: \(apart) apart")
        }
    }
}
