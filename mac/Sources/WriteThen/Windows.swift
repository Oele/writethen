import AppKit
import Core

/// Clean Up Windows… and Send Window Behind. WriteNow has them in its View menu, over its list of the
/// windows; here they are in the Window menu, where the Mac has that list.
enum Windows {
    /// The documents' windows, the front one first, without those in the Dock or as large as the screen.
    static var all: [NSWindow] {
        NSApp.orderedWindows.filter {
            $0.windowController is DocumentWindowController && $0.isVisible && !$0.isMiniaturized
                && !$0.styleMask.contains(.fullScreen)
        }
    }

    static func sendBehind(_ controller: DocumentWindowController) {
        guard let front = controller.window else { return }
        let others = all.filter { $0 !== front }
        guard let next = others.first, let last = others.last else { return }
        front.order(.below, relativeTo: last.windowNumber)
        next.makeKeyAndOrderFront(nil)
    }

    static func arrange(_ arrangement: Arrangement, before front: NSWindow) {
        guard let screen = (front.screen ?? NSScreen.main)?.visibleFrame else { return }
        let windows = [front] + all.filter { $0 !== front }
        let widths = windows.map { window in
            // The paper, the scroll bar and some grey.
            48 + ((window.windowController as? DocumentWindowController)?.shown.pages.first?.width ?? 612)
        }
        let title = front.frame.height - front.contentLayoutRect.height
        let frames = arrangement.frames(
            widths, on: (Double(screen.width), Double(screen.height)),
            smallest: (Double(front.minSize.width), Double(front.minSize.height)), title: Double(title))
        for (window, frame) in zip(windows, frames) {
            window.setFrame(
                NSRect(
                    x: Double(screen.minX) + frame.x, y: Double(screen.maxY) - frame.bottom, width: frame.width,
                    height: frame.height),
                display: true)
        }
    }

    /// A row of pictures to click, and Cancel.
    static func ask(_ controller: DocumentWindowController) {
        guard let window = controller.window else { return }
        let names = ["Each title above the next", "On one place", "Above each other", "Beside each other", "Small, in rows"]
        let buttons = zip(Arrangement.allCases, names).map { arrangement, name in
            let button = NSButton(image: picture(of: arrangement), target: nil, action: nil)
            // In Classic the picture is all there is of it: black lines on white.
            (button.bezelStyle, button.isBordered) = (.regularSquare, !Look.isClassic)
            button.setAccessibilityLabel(name.said)
            (button.toolTip, button.tag) = (name.said, arrangement.rawValue + 1)
            return button
        }
        let row = NSStackView(views: buttons)
        row.spacing = 10
        let sheet = Sheet("Clean Up Windows", on: window, [row], buttons: ["Cancel"])
        let watchers = buttons.map { button in ActionWatcher { sheet.close(with: button.tag) } }
        for (button, watcher) in zip(buttons, watchers) { (button.target, button.action) = (watcher, #selector(ActionWatcher.fire)) }
        sheet.run { answer in
            _ = watchers
            guard let chosen = Arrangement(rawValue: answer - 1) else { return }
            // Once the sheet is gone: it belongs to one of the windows.
            RunLoop.main.perform { arrange(chosen, before: window) }
        }
    }

    /// The arrangement of some small windows.
    private static func picture(of arrangement: Arrangement) -> NSImage {
        let (width, height) = (45.0, 36.0)
        let count = [Arrangement.fanned: 4, .above: 2, .beside: 2, .small: 4][arrangement] ?? 1
        let frames = arrangement.frames(
            Array(repeating: width, count: count), on: (width, height), smallest: (width / 2.5, height / 2), title: 5)
        return NSImage(size: NSSize(width: width, height: height), flipped: true) { _ in
            // The front one last.
            for frame in frames.reversed() {
                let window = NSRect(x: frame.x + 0.5, y: frame.y + 0.5, width: frame.width - 2, height: frame.height - 2)
                NSColor.textBackgroundColor.setFill()
                window.fill()
                NSColor.labelColor.setStroke()
                let lines = NSBezierPath(rect: window)
                lines.move(to: NSPoint(x: window.minX, y: window.minY + 4))
                lines.line(to: NSPoint(x: window.maxX, y: window.minY + 4))
                lines.stroke()
            }
            return true
        }
    }
}
