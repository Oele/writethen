import CWriteThen

/// A list of words for the spelling checker, UTF-8 with a word on each line. The documents share it.
public final class Words {
    let words: OpaquePointer

    public init(_ list: String) { words = wt_words_new(list) }

    /// How many words a text of the user's has as such a list; 0 if it is something else.
    public static func count(_ list: String) -> Int { wt_words_count(list) }

    deinit { wt_words_free(words) }
}

/// File ▸ WriteNow Preferences…: the settings that hold for every document.
public struct Preferences: Equatable {
    /// Quotation marks are typed as they are instead of curly.
    public var straightQuotes: Bool
    /// The ruler and Page Setup are in centimetres instead of inches.
    public var centimetres: Bool
    /// When a style is edited its text loses what was changed in it by hand.
    public var dropsChanges: Bool

    public init(straightQuotes: Bool = false, centimetres: Bool = false, dropsChanges: Bool = false) {
        (self.straightQuotes, self.centimetres, self.dropsChanges) = (straightQuotes, centimetres, dropsChanges)
    }
}

/// File ▸ Page Setup…: lengths in points.
public struct PageSetup: Equatable {
    /// As the paper lies: wider than high for landscape.
    public var paperWidth, paperHeight: Double
    /// They change only while `fixedBands` is on.
    public var header, footer: Double
    public var bindingLeft, bindingRight: Double
    /// The Page Wrap Factor, 6 to 64.
    public var wrap: Double
    /// Reduce or Enlarge, in percent.
    public var scale: Int
    public var columns, firstPage, firstNote: Int
    /// Auto-Number Footnotes, Set Header/Footer Height, the binding margins' Alternate and
    /// Fractional Widths.
    public var autoNotes, fixedBands, alternate, fractional: Bool
    /// Ruler Reduction, in percent, 25 to 400.
    public var ruler: Int

    init(_ c: WtPageSetup) {
        (paperWidth, paperHeight) = (c.paper_width, c.paper_height)
        (header, footer) = (c.header, c.footer)
        (bindingLeft, bindingRight) = (c.binding_left, c.binding_right)
        (wrap, scale) = (c.wrap, Int(c.scale))
        (columns, firstPage, firstNote) = (Int(c.columns), Int(c.first_page), Int(c.first_note))
        (autoNotes, fixedBands) = (c.auto_notes != 0, c.fixed_bands != 0)
        (alternate, fractional, ruler) = (c.alternate != 0, c.fractional != 0, Int(c.ruler))
    }

    var c: WtPageSetup {
        WtPageSetup(
            paper_width: paperWidth, paper_height: paperHeight, header: header, footer: footer,
            binding_left: bindingLeft, binding_right: bindingRight, wrap: wrap, scale: UInt32(clamping: scale),
            columns: UInt32(clamping: columns), first_page: UInt32(clamping: firstPage),
            first_note: UInt32(clamping: firstNote), auto_notes: autoNotes ? 1 : 0, fixed_bands: fixedBands ? 1 : 0,
            alternate: alternate ? 1 : 0, fractional: fractional ? 1 : 0, ruler: UInt32(clamping: ruler))
    }
}
