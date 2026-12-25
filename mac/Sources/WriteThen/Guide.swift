import AppKit
import Core
import WebKit

/// The guide (docs/guide), which the application has among its own files, in one window of its own.
final class Guide: NSObject, WKNavigationDelegate, NSWindowDelegate {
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
        window.tabbingMode = .disallowed
        window.delegate = self
        window.center()
        return window
    }()

    /// Opens a link to somewhere else; the self-test only looks at what it is.
    var browse: (URL) -> Void = { NSWorkspace.shared.open($0) }

    /// The language it was opened in.
    private var language: String?

    /// Shows the window, at the page where it was left unless WriteThen speaks another language by now. The other
    /// languages than English have a folder of their own.
    @objc func open(_ sender: Any?) {
        if language != Language.code, let folder = Self.folder {
            language = Language.code
            let first = Language.code == "en" ? "index.html" : "\(Language.code)/index.html"
            page.loadFileURL(folder.appendingPathComponent(first), allowingReadAccessTo: folder)
        }
        window.makeKeyAndOrderFront(nil)
    }

    // The panels belong to the documents: over the guide they would only hide what it says.
    func windowDidBecomeKey(_ notification: Notification) {
        Panels.float(false)
        window.orderFront(nil)
    }

    func windowDidResignKey(_ notification: Notification) { Panels.float(true) }

    func webView(
        _ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        let url = action.request.url
        var isOwn = false
        if let url, url.isFileURL, let folder = Self.folder {
            isOwn = url.resolvingSymlinksInPath().path.hasPrefix(folder.resolvingSymlinksInPath().path + "/")
        }
        decisionHandler(isOwn ? .allow : .cancel)
        if let url, url.scheme == "https" { browse(url) }
    }
}
