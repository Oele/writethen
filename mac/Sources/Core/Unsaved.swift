import Foundation

/// The copy that is kept of a changed document, to bring it back after a crash, a power cut or a kill. It
/// is two files in a folder for the user alone: `ID.wn`, the document as Save would have written it, and
/// `ID.json`, what is known of it. The program that has the document holds a lock on the second, which
/// goes with the program, however that ends. `ID.tried` is there while a program begins to show the copy:
/// found by the next one, it may be this document that ended the program.
public final class UnsavedCopy: @unchecked Sendable {
    /// What is known of a copy. Fields may be added; what else changes takes another `format`: that of a document
    /// whose own file is a .docx is another, as those that know the first one only would save WriteNow's file there.
    public struct About: Codable, Equatable {
        public var format = 1
        public var name: String
        public var isOfWord: Bool { format == 2 }
        /// The file the document was saved in, and how it was then.
        public var file: Original?
    }

    public struct Original: Codable, Equatable {
        public var path: String
        public var size: Int
        public var changed: Date

        /// nil if there is no such file.
        public init?(_ file: URL) {
            guard let about = try? FileManager.default.attributesOfItem(atPath: file.resolvingSymlinksInPath().path),
                let size = about[.size] as? Int, let changed = about[.modificationDate] as? Date
            else { return nil }
            (self.path, self.size, self.changed) = (file.path, size, changed)
        }

        /// The file, if nobody has changed it since.
        public var same: URL? {
            let file = URL(fileURLWithPath: path)
            guard let now = Original(file), now.size == size else { return nil }
            return abs(now.changed.timeIntervalSince(changed)) < 0.001 ? file : nil
        }
    }

    private static let formats = 1...2

    /// The document's file.
    public let url: URL
    public let about: About
    private let lock: Int32
    private let guarding = NSLock()
    private var gone = false

    private init(url: URL, about: About, lock: Int32) { (self.url, self.about, self.lock) = (url, about, lock) }

    deinit { close(lock) }

    private static func aboutFile(_ url: URL) -> URL { url.deletingPathExtension().appendingPathExtension("json") }
    /// What is being written. A program that is killed meanwhile leaves it.
    private static func newFile(_ url: URL) -> URL { url.appendingPathExtension("new") }

    /// A place for the copy of another document; `file` is the one it was saved in, `ofWord` if that is a .docx. `read`
    /// is the file's date when the document was read from it or saved there: another program may have changed it since.
    public init(in folder: URL, name: String, file: URL?, read: Date? = nil, ofWord: Bool = false) throws {
        let alone: [FileAttributeKey: Any] = [.posixPermissions: 0o700]
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true, attributes: alone)
        // Where the folder was there already.
        try FileManager.default.setAttributes(alone, ofItemAtPath: folder.path)
        #if canImport(Darwin)
        // Not to another disk either.
        var (here, values) = (folder, URLResourceValues())
        values.isExcludedFromBackup = true
        try? here.setResourceValues(values)
        #endif
        url = folder.appendingPathComponent(UUID().uuidString).appendingPathExtension("wn")
        var original = file.flatMap(Original.init)
        if let read { original?.changed = read }
        about = About(format: ofWord ? 2 : 1, name: name, file: original)
        let path = Self.aboutFile(url).path
        lock = open(path, O_RDWR | O_CREAT | O_EXCL | O_CLOEXEC, 0o600)
        guard lock >= 0 else { throw CocoaError(.fileWriteUnknown) }
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .millisecondsSince1970
        let known = try encoder.encode(about)
        let written = known.withUnsafeBytes { write(lock, $0.baseAddress, $0.count) }
        guard flock(lock, LOCK_EX | LOCK_NB) == 0, written == known.count, fsync(lock) == 0 else {
            unlink(path)
            throw CocoaError(.fileWriteUnknown)
        }
    }

    /// The copy with this file, for this program from now on; nil if another one has it, or if this version
    /// cannot read what is known of it.
    public static func take(_ url: URL) -> UnsavedCopy? {
        guard let lock = locked(url) else { return nil }
        guard let about = about(url), formats.contains(about.format) else {
            close(lock)
            return nil
        }
        return UnsavedCopy(url: url, about: about, lock: lock)
    }

    private static func locked(_ url: URL) -> Int32? {
        let lock = open(aboutFile(url).path, O_RDWR | O_CLOEXEC)
        guard lock >= 0 else { return nil }
        if flock(lock, LOCK_EX | LOCK_NB) == 0 { return lock }
        close(lock)
        return nil
    }

    private static func about(_ url: URL) -> About? {
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .millisecondsSince1970
        return (try? Data(contentsOf: aboutFile(url))).flatMap { try? decoder.decode(About.self, from: $0) }
    }

    /// When a copy was made.
    public static func made(_ url: URL) -> Date? {
        (try? FileManager.default.attributesOfItem(atPath: url.path))?[.modificationDate] as? Date
    }

    /// Writes it anew, whole or not at all. It takes as long as the disk needs: not for the main queue.
    public func keep(_ document: Data) throws {
        let beside = Self.newFile(url)
        defer {
            unlink(beside.path)
            // It may have been given up meanwhile.
            if guarding.withLock({ gone }) { unlink(url.path) }
        }
        let file = open(beside.path, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0o600)
        guard file >= 0 else { throw CocoaError(.fileWriteUnknown) }
        defer { close(file) }
        let handle = FileHandle(fileDescriptor: file, closeOnDealloc: false)
        try handle.write(contentsOf: document)
        try handle.synchronize()
        guard rename(beside.path, url.path) == 0 else { throw CocoaError(.fileWriteUnknown) }
    }

    /// The document was saved or given up.
    public func remove() {
        guarding.withLock { gone = true }
        Self.remove(url)
    }

    private static func triedFile(_ url: URL) -> URL { url.deletingPathExtension().appendingPathExtension("tried") }

    public static func isTried(_ url: URL) -> Bool { FileManager.default.fileExists(atPath: triedFile(url).path) }

    public static func trying(_ url: URL, _ now: Bool) {
        guard now else { return _ = unlink(triedFile(url).path) }
        let file = open(triedFile(url).path, O_WRONLY | O_CREAT | O_CLOEXEC, 0o600)
        if file >= 0 { close(file) }
    }

    public static func remove(_ url: URL) {
        trying(url, false)
        unlink(newFile(url).path)
        unlink(url.path)
        unlink(aboutFile(url).path)
    }

    /// The copies of programs that are gone, the oldest first, and those this version cannot read, with
    /// their names.
    public static func left(in folder: URL) -> (readable: [(url: URL, about: About)], strange: [(name: String, url: URL)]) {
        let all = (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? []
        var (readable, strange): ([(url: URL, about: About)], [(name: String, url: URL)]) = ([], [])
        for known in all where known.pathExtension == "json" {
            let url = known.deletingPathExtension().appendingPathExtension("wn")
            guard let lock = locked(url) else { continue }
            defer { close(lock) }
            let about = about(url)
            if !FileManager.default.fileExists(atPath: url.path) {
                // The program was killed before it was written.
                remove(url)
            } else if let about, formats.contains(about.format) {
                // The program was killed after it saved, before it could remove the copy.
                let saved = about.file.flatMap { try? Data(contentsOf: URL(fileURLWithPath: $0.path)) }
                if saved != nil, saved == (try? Data(contentsOf: url)) { remove(url) } else { readable.append((url, about)) }
            } else {
                struct Named: Decodable { let name: String }
                let named = (try? Data(contentsOf: known)).flatMap { try? JSONDecoder().decode(Named.self, from: $0) }
                strange.append((named?.name ?? "Untitled".said, url))
            }
        }
        readable.sort { (made($0.url) ?? .distantPast) < (made($1.url) ?? .distantPast) }
        return (readable, strange)
    }

    /// What the user is told of a document that was brought back; `moved`: its file is not what it was.
    public static func message(_ name: String, made: Date, moved: Bool, now: Date = Date()) -> String {
        let (day, time) = (DateFormatter(), DateFormatter())
        day.locale = Locale(identifier: Language.code == "en" ? "en_GB" : Language.code)
        if Language.code != "en" { time.locale = Language.locale }
        (day.dateStyle, time.timeStyle) = (.long, .short)
        let (date, hour) = (day.string(from: made), time.string(from: made))
        let back = Calendar.current.isDate(made, inSameDayAs: now)
            ? "“\(name)” was brought back as it was at \(hour), before it could be saved."
            : "“\(name)” was brought back as it was on \(date) at \(hour), before it could be saved."
        return back.said + (moved ? " Its file is not what it was: Save asks for a name.".said : "")
    }

    public static func triedMessage(_ name: String) -> String {
        "WriteThen stopped when it brought back “\(name)”. Try once more?".said
    }

    public static func strangeMessage(_ name: String) -> String {
        "A copy of “\(name)” was kept by another version of WriteThen, and this one cannot read it.".said
    }
}
