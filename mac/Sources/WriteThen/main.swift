import AppKit

final class AppDelegate: NSObject, NSApplicationDelegate, NSMenuItemValidation {
    func applicationWillFinishLaunching(_ notification: Notification) {
        CrashTest.shared?.prepare()
        // The self-test tells what it sees by its English names.
        if CrashTest.shared == nil, !CommandLine.arguments.contains("--selftest") { Kept.useLanguage() }
        NSApp.mainMenu = MainMenu.shared.bar
        NSDocumentController.shared.autosavingDelay = Recovery.delay
        if !CommandLine.arguments.contains("--selftest") {
            Recovery.start()
            LookChoice.start()
        }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        CrashTest.shared?.run()
        // When the first window is there.
        if !CommandLine.arguments.contains("--selftest") { FontNames.shared.look(after: 1) }
        // No test goes near the network.
        if CrashTest.shared == nil, !CommandLine.arguments.contains("--selftest") { Updates.shared.start() }
        // `WriteThen --selftest FOLDER` tries the application out and leaves pictures there.
        let arguments = CommandLine.arguments
        if let n = arguments.firstIndex(of: "--selftest"), n + 1 < arguments.count {
            // A line at a time, so that a crash leaves what came before it.
            setlinebuf(stdout)
            // Not on the main queue: what the application puts there has to run while the test waits.
            RunLoop.main.perform { SelfTest(URL(fileURLWithPath: arguments[n + 1])).run() }
        }
    }

    /// AppKit asks when it has started without opening anything, which may be after `Recovery` has, and at a
    /// click on the icon in the Dock while there is no window.
    func applicationShouldOpenUntitledFile(_ sender: NSApplication) -> Bool {
        !CommandLine.arguments.contains("--selftest") && !Recovery.isWaiting && NSDocumentController.shared.documents.isEmpty
    }

    /// A document's window has the commands. The preferences are for all documents, and can be chosen without one.
    @objc func runCommand(_ sender: NSMenuItem) { Dialogs.preferences(nil) }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let item = item as? CommandItem else { return true }
        return ["Settings…", "WriteThen Preferences…"].contains(item.name) && NSApp.modalWindow == nil
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply { Updates.shared.shouldTerminate() }

    func applicationWillTerminate(_ notification: Notification) {
        // One that was saved for the first time and not moved since.
        for window in Windows.all { (window.windowController as? DocumentWindowController)?.keepPlace() }
        Recovery.end()
    }

    func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool { true }
}

let delegate = AppDelegate()
NSApplication.shared.delegate = delegate
NSApplication.shared.setActivationPolicy(.regular)
NSApplication.shared.run()
