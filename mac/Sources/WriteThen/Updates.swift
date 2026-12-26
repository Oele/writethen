import AppKit
import Core
import Sparkle

/// New versions. Sparkle looks once a day in the list of what has been released, fetches a version, checks its signature
/// and puts it in the place of this one; the address of the list and the key are in Info.plist, and docs/releasing.md
/// says how something gets there. What the user sees of it is WriteThen's own: in its language and its look, and at a
/// moment when nobody is typing.
final class Updates: NSObject, NSMenuItemValidation {
    static let shared = Updates()

    /// In a window of its own, made anew each time that it is shown.
    private struct Message {
        var title: String
        var rows: () -> [NSView] = { [] }
        var buttons = ["OK"]
        /// Gets the number of the button.
        var then: (Int) -> Void = { _ in }
    }

    private lazy var updater = SPUUpdater(hostBundle: .main, applicationBundle: .main, userDriver: self, delegate: self)
    private(set) var isStarted = false
    /// What there is to say, shown or not yet.
    private var message: Message?
    private(set) var sheet: Sheet?
    private var wait: Timer?
    /// When somebody last typed in another window than this one, since coming back to WriteThen.
    private var typed = Date.distantPast
    /// Everything released, of the last time that it was looked up.
    private var released: [SUAppcastItem] = []
    /// So many bytes of the new version there will be, and are.
    private var (whole, there) = (UInt64(0), UInt64(0))
    private var progress = "" { didSet { progressLabel?.stringValue = progress } }
    private weak var progressLabel: NSTextField?
    /// Puts the new version in place, when it has been fetched.
    private var install: ((SPUUserUpdateChoice) -> Void)?
    private var isFetched = false
    private var isRestarting = false
    /// What was open when that began.
    private var open: [URL] = []

    private static let number = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "1"

    /// WriteThen looks by itself.
    var isOn: Bool {
        get { updater.automaticallyChecksForUpdates }
        set { if newValue != isOn { updater.automaticallyChecksForUpdates = newValue } }
    }

    /// At the start of the program, but not for one that somebody has built himself: that has no number (mac/build.sh),
    /// and is not to be replaced by itself.
    func start() {
        if Self.number != "1" { begin() }
    }

    private func begin() {
        guard !isStarted else { return }
        // The server is told that this is WriteThen, and nothing else: no version, no language, no cookies.
        updater.userAgentString = "WriteThen"
        updater.httpHeaders = ["Accept-Language": "*"]
        HTTPCookieStorage.shared.cookieAcceptPolicy = .never
        do { try updater.start() } catch { return NSLog("%@", "\(error)") }
        isStarted = true
        NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [unowned self] event in
            typing()
            return event
        }
        let back = NSApplication.didBecomeActiveNotification
        _ = NotificationCenter.default.addObserver(forName: back, object: nil, queue: .main) { [unowned self] _ in
            typed = .distantPast
        }
    }

    /// WriteThen ▸ Check for Updates…
    @objc func look(_ sender: Any?) {
        if message != nil { return show(asked: true) }
        if install != nil { return ready(asked: true) }
        begin()
        updater.checkForUpdates()
    }

    /// Not while it is looking by itself, which takes a moment.
    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        !isStarted || message != nil || install != nil || updater.canCheckForUpdates
    }

    // MARK: At the right moment

    private func say(_ message: Message?, asked: Bool = true) {
        self.message = message
        sheet?.leave()
        sheet = nil
        wait?.invalidate()
        guard message != nil else { return }
        if asked { show(asked: true) } else { showLater() }
    }

    func show(asked: Bool) {
        guard let message else { return }
        wait?.invalidate()
        sheet?.leave()
        sheet = Sheet(message.title, on: nil, message.rows(), buttons: message.buttons)
        sheet?.stand(asked: asked) { [unowned self] button in
            (self.message, sheet) = (nil, nil)
            message.then(button)
        }
    }

    /// When WriteThen has just been opened or come back to, or after minutes without a key, and nothing else is asked.
    private func showLater() {
        wait = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [unowned self] _ in
            guard NSApp.isActive, NSApp.modalWindow == nil, Recovery.hasLooked, Kept.lookIsChosen,
                typed.timeIntervalSinceNow < -300, NSApp.windows.allSatisfy({ $0.attachedSheet == nil })
            else { return }
            show(asked: false)
        }
    }

    /// The window goes as soon as somebody types in a document. What has to be answered comes back.
    func typing() {
        if let sheet, sheet.isKey { return }
        typed = Date()
        guard sheet != nil, let message else { return }
        sheet?.leave()
        sheet = nil
        if message.buttons.count > 1 { showLater() } else if message.buttons == ["OK"] { self.message = nil; message.then(0) }
    }

    // MARK: What it says

    private static func words(_ lines: [String]) -> () -> [NSView] {
        { lines.map { Look.words($0, width: 400) } }
    }

    /// `news` is what has changed since this version, the newest first.
    func offer(_ news: [String], asked: Bool, then: @escaping (Bool) -> Void) {
        let rows = { () -> [NSView] in
            let list = Look.words("", width: 380)
            list.stringValue = news.map { "• " + $0 }.joined(separator: "\n")
            let (size, most) = (list.fittingSize, 240.0)
            guard size.height > most else { return [Look.label("What is new:"), list] }
            let scroll = NSScrollView()
            (scroll.hasVerticalScroller, scroll.drawsBackground) = (true, false)
            list.setFrameSize(size)
            scroll.documentView = list
            scroll.automaticallyAdjustsContentInsets = false
            scroll.contentInsets = NSEdgeInsets(top: 5, left: 6, bottom: 5, right: 0)
            scroll.widthAnchor.constraint(equalToConstant: 410).isActive = true
            scroll.heightAnchor.constraint(equalToConstant: most).isActive = true
            list.scroll(NSPoint(x: -6, y: list.isFlipped ? -5 : size.height))
            return [Look.label("What is new:"), Look.framed(scroll)]
        }
        let message = Message(
            title: "There is a new version of WriteThen.", rows: news.isEmpty ? { [] } : rows,
            buttons: ["Later", "Install and Restart"]
        ) { then($0 == 1) }
        say(message, asked: asked)
    }

    func ready(asked: Bool) {
        let message = Message(
            title: "The new version of WriteThen is ready.",
            rows: Self.words(["You get it when you quit WriteThen, or right now."]), buttons: ["Later", "Restart Now"]
        ) { [unowned self] in if $0 == 1 { restart() } }
        say(message, asked: asked)
    }

    /// macOS runs a program that was opened where it was downloaded from a place where nothing can be changed.
    func sayMove(_ title: String, asked: Bool, then: @escaping () -> Void = {}) {
        let how = "WriteThen can only renew itself in the Applications folder. Quit it, drag it to Applications in the Finder, and open it there."
        say(Message(title: title, rows: Self.words([how])) { _ in then() }, asked: asked)
    }

    // MARK: Restarting

    /// AppKit asks about what has not been saved, and only when all of that is answered Sparkle hears of it: whoever
    /// cancels goes on writing, and has the new version when he quits.
    private func restart() {
        isRestarting = true
        open = files
        NSApp.terminate(nil)
        // Not reached unless it was cancelled.
        isRestarting = false
    }

    /// Of the documents that are open, the front one first.
    private var files: [URL] {
        let ordered = NSApp.orderedDocuments
        return (ordered + NSDocumentController.shared.documents.filter { !ordered.contains($0) }).compactMap(\.fileURL)
    }

    /// Everything has been asked.
    func shouldTerminate() -> NSApplication.TerminateReply {
        guard isRestarting, let install else { return .terminateNow }
        self.install = nil
        // One whose changes were given up is closed by now, and one may have become a file.
        Recovery.openNextTime(open + files.filter { !open.contains($0) })
        install(.install)
        // It says `showInstallingUpdate` in a moment. If it does not, there is no reason to stay.
        let limit = Timer(timeInterval: 15, repeats: false) { _ in NSApp.reply(toApplicationShouldTerminate: true) }
        RunLoop.main.add(limit, forMode: .common)
        return .terminateLater
    }
}

extension Updates: SPUUpdaterDelegate {
    private static let (later, toldToMove) = ("UpdateLater", "UpdateToldToMove")

    func updater(_ updater: SPUUpdater, didFinishLoading appcast: SUAppcast) { released = appcast.items }

    /// Whoever chose Later hears of that version again after a week. The next version is another matter.
    func updater(_ updater: SPUUpdater, shouldProceedWithUpdate item: SUAppcastItem, updateCheck: SPUUpdateCheck) throws {
        let later = UserDefaults.standard.dictionary(forKey: Self.later)?[item.versionString] as? Date
        if updateCheck == .updatesInBackground, let later, later.timeIntervalSinceNow > -7 * 86400 { throw CocoaError(.userCancelled) }
    }

    /// From a place where it cannot renew itself Sparkle does not look at all, and says nothing. Its user would never
    /// know, so this looks, and says so once for each version.
    func updater(_ updater: SPUUpdater, didFinishUpdateCycleFor check: SPUUpdateCheck, error: Error?) {
        guard check == .updatesInBackground, let error, Self.hasToMove(error), let feed = updater.feedURL else { return }
        var request = URLRequest(url: feed, cachePolicy: .reloadIgnoringLocalCacheData)
        request.setValue(updater.userAgentString, forHTTPHeaderField: "User-Agent")
        for (name, value) in updater.httpHeaders ?? [:] { request.setValue(value, forHTTPHeaderField: name) }
        URLSession(configuration: .ephemeral).dataTask(with: request) { data, _, _ in
            let list = data.flatMap { try? XMLDocument(data: $0, options: .nodeLoadExternalEntitiesNever) }
            let versions = (try? list?.nodes(forXPath: "/rss/channel/item/*[local-name()='version']"))?.compactMap(\.stringValue)
            DispatchQueue.main.async { [self] in
                guard let newest = versions?.max(by: Self.isBefore), Self.isBefore(Self.number, newest), message == nil,
                    UserDefaults.standard.string(forKey: Self.toldToMove) != newest
                else { return }
                sayMove("There is a new version of WriteThen.", asked: false) {
                    UserDefaults.standard.set(newest, forKey: Self.toldToMove)
                }
            }
        }.resume()
    }

    private static func hasToMove(_ error: Error) -> Bool {
        [SUError.runningTranslocated, .runningFromDiskImageError].contains { (error as NSError).code == Int($0.rawValue) }
    }

    private static func isBefore(_ one: String, _ other: String) -> Bool {
        SUStandardVersionComparator.default.compareVersion(one, toVersion: other) == .orderedAscending
    }
}

extension Updates: SPUUserDriver {
    /// Info.plist has answered this.
    func show(_ request: SPUUpdatePermissionRequest, reply: @escaping (SUUpdatePermissionResponse) -> Void) {
        reply(SUUpdatePermissionResponse(automaticUpdateChecks: true, sendSystemProfile: false))
    }

    func showUserInitiatedUpdateCheck(cancellation: @escaping () -> Void) {
        say(Message(title: "Looking for a new version…", buttons: ["Cancel"], then: { _ in cancellation() }))
    }

    func showUpdateFound(with item: SUAppcastItem, state: SPUUserUpdateState, reply: @escaping (SPUUserUpdateChoice) -> Void) {
        // It was ready the last time, and has not been put in place yet.
        if state.stage == .installing {
            install = reply
            return ready(asked: state.userInitiated)
        }
        let newer = released.filter {
            Self.isBefore(Self.number, $0.versionString) && !Self.isBefore(item.versionString, $0.versionString)
        }
        let news = newer.sorted { Self.isBefore($1.versionString, $0.versionString) }.flatMap { one -> [String] in
            let all = one.propertiesDictionary
            let text = (all["writethen:" + Language.code] ?? all["writethen:en"]) as? String ?? ""
            return text.split(separator: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
        }
        offer(news, asked: state.userInitiated) { isWanted in
            if !isWanted { UserDefaults.standard.set([item.versionString: Date()], forKey: Self.later) }
            reply(isWanted ? .install : .dismiss)
        }
    }

    func showUpdateReleaseNotes(with download: SPUDownloadData) {}
    func showUpdateReleaseNotesFailedToDownloadWithError(_ error: Error) {}

    func showUpdateNotFoundWithError(_ error: Error, acknowledgement: @escaping () -> Void) {
        let reason = (error as NSError).userInfo[SPUNoUpdateFoundReasonKey] as? NSNumber
        let isOld = reason?.int32Value == SPUNoUpdateFoundReason.systemIsTooOld.rawValue
        let title = isOld ? "The newest version of WriteThen needs a newer macOS." : "This is the newest version of WriteThen."
        say(Message(title: title, then: { _ in acknowledgement() }))
    }

    /// Only when the user has asked for something; WriteThen by itself says nothing of what goes wrong.
    func showUpdaterError(_ error: Error, acknowledgement: @escaping () -> Void) {
        let code = (error as NSError).code
        if [SUError.installationCanceledError, .installationAuthorizeLaterError].contains(where: { Int($0.rawValue) == code }) {
            return acknowledgement()
        }
        if Self.hasToMove(error) {
            return sayMove("WriteThen is not in the Applications folder yet.", asked: true, then: acknowledgement)
        }
        let (title, line) = isFetched
            ? ("The new version could not be installed.", "WriteThen stays as it is. Try again later.")
            : ("WriteThen cannot look for a new version now.", "Perhaps there is no network. Try again later.")
        say(Message(title: title, rows: Self.words([line])) { _ in acknowledgement() })
    }

    func showDownloadInitiated(cancellation: @escaping () -> Void) {
        (whole, there, isFetched) = (0, 0, true)
        progress = "0%"
        let rows = { [self] () -> [NSView] in
            let label = Look.label(progress)
            progressLabel = label
            return [label]
        }
        say(Message(title: "Getting the new version…", rows: rows, buttons: ["Cancel"]) { _ in cancellation() })
    }

    func showDownloadDidReceiveExpectedContentLength(_ length: UInt64) { whole = length }

    func showDownloadDidReceiveData(ofLength length: UInt64) {
        there += length
        progress = "\(min(99, 100 * there / max(whole, there, 1)))%"
    }

    func showDownloadDidStartExtractingUpdate() {
        // Nothing can be cancelled any more. If nobody looks at it, there is nothing to see until it is ready.
        let isWatched = sheet?.isKey == true
        say(isWatched ? Message(title: "Getting the new version…", rows: Self.words(["Almost ready…"]), buttons: []) : nil)
    }

    func showExtractionReceivedProgress(_ progress: Double) {}

    /// Whoever is still looking at the window has said already that WriteThen may restart.
    func showReady(toInstallAndRelaunch reply: @escaping (SPUUserUpdateChoice) -> Void) {
        install = reply
        let isWatched = sheet?.isKey == true
        say(nil)
        // Not from here, which is the main queue: that would stand still while the program ends.
        if isWatched { RunLoop.main.perform { self.restart() } } else { ready(asked: false) }
    }

    func showInstallingUpdate(withApplicationTerminated isTerminated: Bool, retryTerminatingApplication: @escaping () -> Void) {
        // `shouldTerminate` waits for this.
        if !isTerminated, isRestarting { NSApp.reply(toApplicationShouldTerminate: true) }
    }

    func showUpdateInstalledAndRelaunched(_ isRelaunched: Bool, acknowledgement: @escaping () -> Void) { acknowledgement() }

    func showUpdateInFocus() { show(asked: true) }

    func dismissUpdateInstallation() {
        (install, isFetched) = (nil, false)
        say(nil)
    }
}
