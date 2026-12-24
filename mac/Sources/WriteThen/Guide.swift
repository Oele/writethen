import AppKit
import WebKit

/// The guide (docs/guide), which the application has among its own files, in one window of its own.
final class Guide: NSObject, WKNavigationDelegate {
    static let shared = Guide()

    static var folder: URL? { Bundle.main.resourceURL?.appendingPathComponent("guide", isDirectory: true) }

    private(set) lazy var page: WKWebView = {
        let configuration = WKWebViewConfiguration()
        // Its pages are only read: nothing runs in them, and nothing is kept of them.
        configuration.defaultWebpagePreferences.allowsContentJavaScript = false
        configuration.websiteDataStore = .nonPersistent()
        let page = WKWebView(frame: NSRect(x: 0, y: 0, width: 960, height: 760), configuration: configuration)
        page.navigationDelegate = self
        // It comes when it comes, sometimes after the page is there.
        naming = page.observe(\.title) { [weak self] page, _ in
            if let title = page.title, !title.isEmpty { self?.window.title = title }
        }
        page.allowsBackForwardNavigationGestures = true
        return page
    }()

    /// Gives the window the name of the page.
    private var naming: NSKeyValueObservation?

    private(set) lazy var window: NSWindow = {
        let window = NSWindow(
            contentRect: page.frame, styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered,
            defer: true)
        window.title = "WriteThen Guide".said
        window.contentView = page
        window.isReleasedWhenClosed = false
        window.isRestorable = false
        window.center()
        return window
    }()

    /// Opens a link to somewhere else; the self-test only looks at what it is.
    var browse: (URL) -> Void = { NSWorkspace.shared.open($0) }

    /// Shows the window, at the page where it was left.
    @objc func open(_ sender: Any?) {
        if page.url == nil, let folder = Self.folder {
            page.loadFileURL(folder.appendingPathComponent("index.html"), allowingReadAccessTo: folder)
        }
        window.makeKeyAndOrderFront(nil)
    }

    func webView(
        _ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        let url = action.request.url
        let isOwn = url?.isFileURL == true
            && url?.deletingLastPathComponent().resolvingSymlinksInPath().path == Self.folder?.resolvingSymlinksInPath().path
        decisionHandler(isOwn ? .allow : .cancel)
        if let url, url.scheme == "https" { browse(url) }
    }
}
