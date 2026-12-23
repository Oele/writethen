import AppKit
import Core

/// What WriteThen Preferences… sets, for every document and the next time too.
enum Kept {
    private static let (quotes, centimetres, look) = ("StraightQuotationMarks", "Centimetres", "ClassicAppearance")

    static var preferences: Preferences {
        get {
            let kept = UserDefaults.standard
            return Preferences(straightQuotes: kept.bool(forKey: quotes), centimetres: kept.bool(forKey: centimetres))
        }
        set {
            UserDefaults.standard.set(newValue.straightQuotes, forKey: quotes)
            UserDefaults.standard.set(newValue.centimetres, forKey: centimetres)
            for window in NSDocumentController.shared.documents.flatMap(\.windowControllers) {
                (window as? DocumentWindowController)?.act { $0.set(newValue) }
            }
        }
    }

    /// The appearance: Classic instead of Modern.
    static var classic: Bool {
        get { UserDefaults.standard.bool(forKey: look) }
        set {
            UserDefaults.standard.set(newValue, forKey: look)
            Look.isClassic = newValue
        }
    }
}
