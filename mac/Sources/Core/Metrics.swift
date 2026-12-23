import CWriteThen
import Foundation

/// QuickDraw's styles.
public struct FontStyle: OptionSet, Hashable, Decodable {
    public let rawValue: UInt8
    public init(rawValue: UInt8) { self.rawValue = rawValue }

    public static let bold = FontStyle(rawValue: 1)
    public static let italic = FontStyle(rawValue: 2)
    public static let underline = FontStyle(rawValue: 4)
    public static let outline = FontStyle(rawValue: 8)
    public static let shadow = FontStyle(rawValue: 16)
    public static let condense = FontStyle(rawValue: 32)
    public static let extend = FontStyle(rawValue: 64)
}

public struct FontKey: Hashable {
    public let name: String
    public let size: Int
    public let style: FontStyle

    public init(name: String, size: Int, style: FontStyle) {
        (self.name, self.size, self.style) = (name, size, style)
    }
}

/// Measures text for the core, in points.
public protocol TextMeasurer {
    func width(of character: Unicode.Scalar, in font: FontKey) -> Double
    func reach(of font: FontKey) -> (above: Double, below: Double)
}

/// Remembers what the measurer said; the core asks for every character of every line it lays out.
final class MeasuredText {
    private final class Font {
        let key: FontKey
        let reach: (above: Double, below: Double)
        var narrow = [Double](repeating: -1, count: 256)
        var others: [UInt32: Double] = [:]

        init(_ key: FontKey, _ measurer: TextMeasurer) {
            self.key = key
            reach = measurer.reach(of: key)
        }
    }

    private let measurer: TextMeasurer
    private var fonts: [FontKey: Font] = [:]
    /// The font asked for last, with its name as the core gives it.
    private var last: (name: [CChar], size: UInt16, style: UInt8, font: Font)?

    init(_ measurer: TextMeasurer) { self.measurer = measurer }

    private func font(_ name: UnsafePointer<CChar>, _ size: UInt16, _ style: UInt8) -> Font {
        if let last, last.size == size, last.style == style, strcmp(last.name, name) == 0 {
            return last.font
        }
        let key = FontKey(name: String(cString: name), size: Int(size), style: FontStyle(rawValue: style))
        let font = fonts[key] ?? Font(key, measurer)
        fonts[key] = font
        last = (Array(UnsafeBufferPointer(start: name, count: strlen(name) + 1)), size, style, font)
        return font
    }

    private func width(_ c: UInt32, in font: Font) -> Double {
        if c < 256, font.narrow[Int(c)] >= 0 { return font.narrow[Int(c)] }
        if c >= 256, let known = font.others[c] { return known }
        let width = Unicode.Scalar(c).map { measurer.width(of: $0, in: font.key) } ?? 0
        if c < 256 { font.narrow[Int(c)] = width } else { font.others[c] = width }
        return width
    }

    /// The functions the core calls; this object must live as long as the session does.
    var functions: WtMetrics {
        WtMetrics(
            context: Unmanaged.passUnretained(self).toOpaque(),
            advance: { context, name, size, style, c in
                guard let context, let name else { return 0 }
                let measured = Unmanaged<MeasuredText>.fromOpaque(context).takeUnretainedValue()
                return measured.width(c, in: measured.font(name, size, style))
            },
            vertical: { context, name, size, style, ascent, descent in
                guard let context, let name else { return }
                let measured = Unmanaged<MeasuredText>.fromOpaque(context).takeUnretainedValue()
                let reach = measured.font(name, size, style).reach
                ascent?.pointee = reach.above
                descent?.pointee = reach.below
            },
            fractional_advance: nil)
    }
}
