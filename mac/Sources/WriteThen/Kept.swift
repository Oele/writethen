import AppKit
import Core

/// What WriteThen Preferences… sets, for every document and the next time too.
enum Kept {
    private static let (quotes, centimetres, drops) = ("StraightQuotationMarks", "Centimetres", "DropChangesByHand")
    private static let (thick, look, plain) = ("ThickTextPointer", "ClassicAppearance", "PlainFontMenu")

    static var preferences: Preferences {
        get {
            let kept = UserDefaults.standard
            return Preferences(
                straightQuotes: kept.bool(forKey: quotes), centimetres: kept.bool(forKey: centimetres),
                dropsChanges: kept.bool(forKey: drops))
        }
        set {
            UserDefaults.standard.set(newValue.straightQuotes, forKey: quotes)
            UserDefaults.standard.set(newValue.centimetres, forKey: centimetres)
            UserDefaults.standard.set(newValue.dropsChanges, forKey: drops)
            for window in NSDocumentController.shared.documents.flatMap(\.windowControllers) {
                (window as? DocumentWindowController)?.act { $0.set(newValue) }
            }
        }
    }

    /// The look: Classic instead of Modern.
    static var classic: Bool {
        get { UserDefaults.standard.bool(forKey: look) }
        set {
            if newValue != classic { lookIsChosen = true }
            UserDefaults.standard.set(newValue, forKey: look)
            Look.isClassic = newValue
        }
    }

    /// Where the windows of the last hundred files were, the newest last: a file's path, and the place in AppKit's
    /// words, which also say on what screen, so that it finds one near it on another.
    private static var places: [[String]] {
        get { UserDefaults.standard.array(forKey: "WindowPlaces") as? [[String]] ?? [] }
        set { UserDefaults.standard.set(Array(newValue.suffix(100)), forKey: "WindowPlaces") }
    }

    static func place(of file: URL) -> String? {
        places.last { $0.first == file.standardizedFileURL.path }?.last
    }

    static func keep(_ place: String, of file: URL) {
        let path = file.standardizedFileURL.path
        if places.last == [path, place] { return }
        places = places.filter { $0.first != path } + [[path, place]]
    }

    /// The Font menu shows every name in its own font.
    static var actualFonts: Bool {
        get { !UserDefaults.standard.bool(forKey: plain) }
        set { UserDefaults.standard.set(!newValue, forKey: plain) }
    }

    /// The pointer over the text is a thick one. A window shows it after its next change.
    static var thickPointer: Bool {
        get { UserDefaults.standard.bool(forKey: thick) }
        set { UserDefaults.standard.set(newValue, forKey: thick) }
    }
}
