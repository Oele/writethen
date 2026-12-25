import AppKit
import Core

/// What WriteThen Preferences… sets, for every document and the next time too.
enum Kept {
    private static let (quotes, unit, drops) = ("StraightQuotationMarks", "RulerUnit", "DropChangesByHand")
    /// Its key while the unit was kept for whoever had not chosen it too.
    private static let once = "Centimetres"
    private static let (thick, look, plain) = ("ThickTextPointer", "ClassicAppearance", "PlainFontMenu")

    /// Where the computer is, by the system's settings: a new document's paper and the ruler's unit go by it. SelfTest
    /// has one of its own.
    static var region = Locale.current.region?.identifier ?? ""

    static var preferences: Preferences {
        get {
            let kept = UserDefaults.standard
            return Preferences(
                straightQuotes: kept.bool(forKey: quotes),
                centimetres: kept.string(forKey: unit).map { $0 == "cm" }
                    ?? (kept.bool(forKey: once) || Session.hasCentimetres(region)),
                dropsChanges: kept.bool(forKey: drops))
        }
        set {
            UserDefaults.standard.set(newValue.straightQuotes, forKey: quotes)
            // Only another than is usual here.
            let own = newValue.centimetres == Session.hasCentimetres(region) ? nil : newValue.centimetres ? "cm" : "in"
            UserDefaults.standard.set(own, forKey: unit)
            UserDefaults.standard.removeObject(forKey: once)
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

    /// The language chosen for WriteThen, nil for the computer's. It is macOS's own setting for one application, which
    /// System Settings shows too, so that macOS's panels are in it from the next start on.
    static var language: String? {
        get {
            let own = Bundle.main.bundleIdentifier.flatMap(UserDefaults.standard.persistentDomain)
            let first = (own?[languages] as? [String])?.first
            return first.flatMap { code in Language.all.first { code.hasPrefix($0.code) }?.code }
        }
        set {
            if let newValue {
                UserDefaults.standard.set([newValue], forKey: languages)
            } else {
                UserDefaults.standard.removeObject(forKey: languages)
            }
            useLanguage()
        }
    }

    private static let languages = "AppleLanguages"

    /// Shows everything in the language chosen, or the first of the computer's that there is.
    static func useLanguage() {
        let wanted = UserDefaults.standard.stringArray(forKey: languages) ?? Locale.preferredLanguages
        speak(Bundle.preferredLocalizations(from: Language.all.map(\.code), forPreferences: wanted).first ?? "en")
    }

    static func speak(_ code: String) {
        let before = Language.code
        Language.use(code)
        // At the start there is nothing yet.
        guard Language.code != before, NSApp.mainMenu != nil else { return }
        MainMenu.renew()
        Look.renew()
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
        set {
            UserDefaults.standard.set(!newValue, forKey: plain)
            FontNames.shared.look()
        }
    }

    /// The pointer over the text is a thick one. A window shows it after its next change.
    static var thickPointer: Bool {
        get { UserDefaults.standard.bool(forKey: thick) }
        set { UserDefaults.standard.set(newValue, forKey: thick) }
    }
}
