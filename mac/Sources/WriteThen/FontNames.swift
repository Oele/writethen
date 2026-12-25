import AppKit
import Core

/// The names in the Font menu, each in its own letters unless nobody could read it in them.
///
/// The Mac takes a tenth of a second to say which fonts there are and a millisecond or more to look at each, and some
/// people have hundreds. So that is done on another thread, once the program has started, and the menu shows what is
/// known when it opens: a name whose font has not been looked at by then has the menu's letters until the next time.
final class FontNames {
    static let shared = FontNames()

    /// The fonts of this Mac.
    private var all: [String]?
    private var titles: [String: NSAttributedString] = [:]
    private let aside = DispatchQueue(label: "org.writethen.fonts", qos: .utility)
    /// What has been looked at. For `aside` alone.
    private var seen: Set<String> = []

    init() {
        // Someone has installed a font, or taken one away.
        NotificationCenter.default.addObserver(forName: NSFont.fontSetChangedNotification, object: nil, queue: .main) {
            [weak self] _ in self?.look()
        }
    }

    /// The fonts of this Mac other than those of WriteNow's time.
    var others: [String] {
        let names = all ?? Self.ask()
        all = names
        return names.filter { !Fonts.classic.contains($0) }
    }

    /// A name in its own letters, if they are known by now and can be read.
    func title(_ name: String) -> NSAttributedString? { Kept.actualFonts ? titles[name] : nil }

    /// Looks at the fonts that it has not seen yet, and says when all are known.
    func look(after seconds: Double = 0, done: @escaping () -> Void = {}) {
        let (looks, size) = (Kept.actualFonts, NSFont.menuFont(ofSize: 0).pointSize)
        aside.asyncAfter(deadline: .now() + seconds) { [self] in
            let names = Self.ask()
            DispatchQueue.main.async { [self] in
                all = names
                // What stands in for a font that this Mac does not have.
                for name in Fonts.classic where looks && titles[name] == nil && !names.contains(name) {
                    let face = Fonts.shared.face(FontKey(name: name, size: Int(size), style: []))
                    titles[name] = Self.title(name, in: face.font.withSize(size))
                }
            }
            for name in names where looks && seen.insert(name).inserted {
                let title = autoreleasepool { ownLetters(name, size) }
                DispatchQueue.main.async { self.titles[name] = title }
            }
            DispatchQueue.main.async(execute: done)
        }
    }

    /// Core Text answers on any thread, which the Font Manager does not promise.
    private static func ask() -> [String] {
        (CTFontManagerCopyAvailableFontFamilyNames() as? [String] ?? []).filter { !$0.hasPrefix(".") }
            .sorted { $0.localizedStandardCompare($1) == .orderedAscending }
    }

    /// Nobody waits for this: it would stop the program on another thread than its own.
    private func ownLetters(_ name: String, _ size: CGFloat) -> NSAttributedString? {
        dispatchPrecondition(condition: .onQueue(aside))
        let family = CTFontDescriptorCreateWithAttributes([kCTFontFamilyNameAttribute: name] as CFDictionary)
        let font = CTFontCreateWithFontDescriptor(family, size, nil)
        guard Fonts.hasLetters(font) else { return nil }
        let title = Self.title(name, in: font as NSFont)
        // The menu asks this of every name before it opens. The answer stays with the font.
        _ = CTLineGetTypographicBounds(CTLineCreateWithAttributedString(title), nil, nil, nil)
        return title
    }

    private static func title(_ name: String, in font: NSFont) -> NSAttributedString {
        NSAttributedString(string: name, attributes: [.font: font])
    }
}
