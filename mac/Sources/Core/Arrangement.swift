import CWriteThen

/// Clean Up Windows…: the five ways to lay out the documents' windows (spec/screen.md, CW1).
public enum Arrangement: Int, CaseIterable {
    /// On one place, each title above the next one's; on one place; above each other; beside each
    /// other; as small as they go, in rows.
    case fanned, together, above, beside, small

    /// The frames of windows this wide, or as wide as there is room, the front one first, on a screen of
    /// `width` by `height`; y goes down. No window gets smaller than the smallest; `title` is how high its
    /// title is.
    public func frames(
        _ windows: [Double], on screen: (width: Double, height: Double), smallest: (width: Double, height: Double), title: Double
    ) -> [Rect] {
        var room = WtScreen(
            width: screen.width, height: screen.height, smallest_width: smallest.width, smallest_height: smallest.height,
            title: title)
        return decoded(wt_arrangement_json(UInt32(rawValue), windows, windows.count, &room))
    }
}
