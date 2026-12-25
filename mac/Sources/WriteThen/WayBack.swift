import AppKit

/// In Modern the first command of View once more, above the headers and footers or the notes, at the left edge of the
/// paper: they stand alone in the window, and where the text has gone to is not to be guessed. The page has it too
/// (web/page/writethen.js).
final class WayBack: NSView {
    private static let height = 32.0
    private static let edge = 10.0
    let button = Look.button("Back to the Text")
    private lazy var start = button.leadingAnchor.constraint(equalTo: leadingAnchor, constant: Self.edge)
    private lazy var room = heightAnchor.constraint(equalToConstant: 0)

    override init(frame: NSRect) {
        super.init(frame: frame)
        isHidden = true
        button.translatesAutoresizingMaskIntoConstraints = false
        addSubview(button)
        NSLayoutConstraint.activate([start, room, button.centerYAnchor.constraint(equalTo: centerYAnchor)])
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    /// Comes, or goes and takes no room. Says whether anything has changed.
    func show(_ isThere: Bool) -> Bool {
        guard isHidden == isThere else { return false }
        isHidden = !isThere
        room.constant = isThere ? Self.height : 0
        return true
    }

    /// The paper begins there now.
    func lead(_ paperLeft: Double) {
        let from = max(paperLeft, Self.edge)
        if start.constant != from { start.constant = from }
    }
}
