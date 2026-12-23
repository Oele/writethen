/// Clean Up Windows…: the five ways to lay out the documents' windows (spec/screen.md, CW1).
public enum Arrangement: Int, CaseIterable {
    /// On one place, each title above the next one's; on one place; above each other; beside each
    /// other; as small as they go, in rows.
    case fanned, together, above, beside, small

    /// The frames of windows this wide, or as wide as there is room, the front one first, on a screen of
    /// `width` by `height`; y goes down. No window gets smaller than the smallest: those there is no
    /// room for go behind the first ones, and like the fanned ones they show their titles above the
    /// window in front of them, `title` high.
    public func frames(
        _ windows: [Double], on screen: (width: Double, height: Double), smallest: (width: Double, height: Double), title: Double
    ) -> [Rect] {
        let fit = { (room: Double, each: Double) in max(1, Int(room / each)) }
        var (columns, rows) = (1, 1)
        switch self {
        case .fanned, .together: break
        case .above: rows = min(windows.count, fit(screen.height, smallest.height))
        case .beside: columns = min(windows.count, fit(screen.width, smallest.width))
        case .small: (columns, rows) = (fit(screen.width, smallest.width), fit(screen.height, smallest.height))
        }
        let places = columns * rows
        let (across, down) = self == .small
            ? smallest : ((screen.width / Double(columns)).rounded(.down), (screen.height / Double(rows)).rounded(.down))
        return windows.enumerated().map { n, wide in
            let (place, behind) = (n % places, n / places)
            let last = (windows.count - 1 - place) / places
            let lower = self == .together ? 0 : min(Double(last - behind) * title, max(0, screen.height - smallest.height))
            return Rect(
                x: Double(place % columns) * across, y: Double(place / columns) * down + lower,
                width: self == .small ? across : min(wide, across),
                height: max(min(smallest.height, down), down - lower))
        }
    }
}
