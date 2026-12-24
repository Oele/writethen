import AppKit

/// What a window of Classic shows: lines behind its title bar, a black line below that, and then its
/// content. The title and the buttons are macOS's own, so the window can be closed, zoomed, tiled and
/// put in tabs as always; the lines leave them out. A window that is not in front has no lines.
final class ClassicWindow: NSView {
    private let content: NSView
    /// Where macOS's things in the title bar were when it was last drawn.
    private var drawn: [NSRect] = []

    init(_ content: NSView) {
        self.content = content
        super.init(frame: .zero)
        content.translatesAutoresizingMaskIntoConstraints = false
        addSubview(content)
        NSLayoutConstraint.activate([
            content.leadingAnchor.constraint(equalTo: leadingAnchor), content.trailingAnchor.constraint(equalTo: trailingAnchor),
            content.bottomAnchor.constraint(equalTo: bottomAnchor),
        ])
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var isFlipped: Bool { true }

    override func viewDidMoveToWindow() {
        NotificationCenter.default.removeObserver(self, name: NSWindow.didUpdateNotification, object: nil)
        guard let window, let below = window.contentLayoutGuide as? NSLayoutGuide else { return }
        content.topAnchor.constraint(equalTo: below.topAnchor).isActive = true
        NotificationCenter.default.addObserver(
            self, selector: #selector(updated), name: NSWindow.didUpdateNotification, object: window)
    }

    /// The title may be another one now, or lie elsewhere, or the window may have come to the front.
    @objc private func updated() { if places != drawn { needsDisplay = true } }

    /// How high the title bar is; nothing in full screen.
    private var title: Double { window.map { bounds.height - $0.contentLayoutRect.maxY } ?? 0 }

    /// The places of macOS's things in the title bar, none while there are no lines.
    private var places: [NSRect] {
        guard let window, Look.isInFront(window) else { return [] }
        func controls(in view: NSView) -> [NSView] {
            view === self || view.isHidden || view.alphaValue == 0
                ? [] : view is NSControl ? [view] : view.subviews.flatMap(controls)
        }
        return (superview.map(controls) ?? []).map { convert($0.bounds, from: $0) }
    }

    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            context.setFillColor(Classic.white)
            context.fill(bounds)
            guard title > 0 else { return }
            context.setFillColor(Classic.black)
            context.fill(CGRect(x: 0, y: title - 1, width: bounds.width, height: 1))
            drawn = places
            guard let middle = drawn.first?.midY.rounded() else { return }
            for n in 0..<6 {
                let y: Double = Double(middle) - 6 + Double(2 * n)
                context.fill(CGRect(x: 2, y: y, width: Double(bounds.width) - 4, height: 1))
            }
            context.setFillColor(Classic.white)
            let places = drawn.sorted { $0.minX < $1.minX }
            for (n, place) in places.enumerated() {
                // As far as the next one, where only the ends of lines would be left.
                let next: CGFloat = n + 1 < places.count ? places[n + 1].minX : .infinity
                let left: CGFloat = place.minX - 7
                let right: CGFloat = next - place.maxX < 28 ? next : place.maxX + 7
                let width: CGFloat = right - left
                context.fill(CGRect(x: left, y: 0, width: width, height: CGFloat(title) - 1))
            }
        }
    }
}

/// Lines round what is in it, so many dots wide: a black one, a white one, a black one.
final class ClassicFrame: NSView {
    private let lines: [Double]

    init(_ content: NSView, _ lines: [Double] = [1]) {
        self.lines = lines
        super.init(frame: .zero)
        content.translatesAutoresizingMaskIntoConstraints = false
        addSubview(content)
        let wide = lines.reduce(0, +)
        NSLayoutConstraint.activate([
            content.leadingAnchor.constraint(equalTo: leadingAnchor, constant: wide),
            content.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -wide),
            content.topAnchor.constraint(equalTo: topAnchor, constant: wide),
            content.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -wide),
        ])
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            var place = bounds
            for (n, line) in (lines + [0]).enumerated() {
                context.setFillColor(n % 2 == 0 && n < lines.count ? Classic.black : Classic.white)
                context.fill(place)
                place = place.insetBy(dx: line, dy: line)
            }
        }
    }
}

/// A black line, a dot high.
final class ClassicLine: NSView {
    private let dotted: Bool

    init(dotted: Bool) {
        self.dotted = dotted
        super.init(frame: .zero)
    }

    required init?(coder: NSCoder) { fatalError("made in code") }

    override var intrinsicContentSize: NSSize { NSSize(width: NSView.noIntrinsicMetric, height: 1) }

    override func draw(_ dirty: NSRect) {
        Classic.plainly { context in
            let place = CGRect(x: 0, y: bounds.midY.rounded(.down), width: bounds.width, height: 1)
            context.setFillColor(Classic.black)
            if dotted { Classic.dottedLine(place, in: context) } else { context.fill(place) }
        }
    }
}

/// The window of a dialog, which has no title bar.
final class ClassicDialog: NSPanel {
    override var canBecomeKey: Bool { true }
}
