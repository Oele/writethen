import AppKit

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationWillFinishLaunching(_ notification: Notification) {
        NSApp.mainMenu = MainMenu.shared.bar
        NSDocumentController.shared.autosavingDelay = Recovery.delay
        if !CommandLine.arguments.contains("--selftest") { Recovery.start() }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        // `WriteThen --selftest FOLDER` tries the application out and leaves pictures there.
        let arguments = CommandLine.arguments
        if let n = arguments.firstIndex(of: "--selftest"), n + 1 < arguments.count {
            // A line at a time, so that a crash leaves what came before it.
            setlinebuf(stdout)
            // Not on the main queue: what the application puts there has to run while the test waits.
            RunLoop.main.perform { SelfTest(URL(fileURLWithPath: arguments[n + 1])).run() }
        }
    }

    func applicationShouldOpenUntitledFile(_ sender: NSApplication) -> Bool {
        !CommandLine.arguments.contains("--selftest") && !Recovery.isWaiting
    }

    /// Whoever quits was asked about every document, or about all of them at once.
    func applicationWillTerminate(_ notification: Notification) {
        for case let document as Document in NSDocumentController.shared.documents { document.forgetCopy() }
        // One that is still being written goes when it is done.
        Recovery.disk.sync {}
    }

    func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool { true }
}

let delegate = AppDelegate()
NSApplication.shared.delegate = delegate
NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.run()
