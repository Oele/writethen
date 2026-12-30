// Files that can be dragged from a known place, as from the Finder, which may not be asked where its icons are.
//   dragged X Y FILE...   shows a red square of 80 for each file, from X, Y (from the screen's top) downwards
import AppKit

final class Square: NSView, NSDraggingSource {
    let file: URL
    init(_ file: URL) { self.file = file; super.init(frame: NSRect(x: 0, y: 0, width: 80, height: 80)) }
    required init?(coder: NSCoder) { fatalError() }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func draw(_ dirty: NSRect) { NSColor.red.setFill(); bounds.fill(); (file.lastPathComponent as NSString).draw(at: NSPoint(x: 4, y: 30)) }
    override func mouseDown(with event: NSEvent) {
        let item = NSDraggingItem(pasteboardWriter: file as NSURL)
        item.setDraggingFrame(bounds, contents: NSImage(size: NSSize(width: 80, height: 80), flipped: false) { NSColor.orange.setFill(); $0.fill(); return true })
        beginDraggingSession(with: [item], event: event, source: self)
    }
    func draggingSession(_: NSDraggingSession, sourceOperationMaskFor _: NSDraggingContext) -> NSDragOperation { [.copy, .link, .generic] }
    func draggingSession(_: NSDraggingSession, endedAt: NSPoint, operation: NSDragOperation) { print("ended", file.lastPathComponent, operation.rawValue); fflush(stdout) }
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let words = CommandLine.arguments
let (x, y) = (Double(words[1])!, Double(words[2])!)
let high = NSScreen.screens[0].frame.height
var windows: [NSWindow] = []
for (n, file) in words.dropFirst(3).enumerated() {
    let window = NSWindow(contentRect: NSRect(x: x, y: high - y - 80 - Double(n) * 90, width: 80, height: 80), styleMask: .borderless, backing: .buffered, defer: false)
    window.level = .floating
    window.contentView = Square(URL(fileURLWithPath: file))
    window.orderFrontRegardless()
    windows.append(window)
}
app.run()
