import CWriteThen
import Foundation

/// A document a letter names in a DATA or INCLUDE command.
public enum MergeSource {
    /// The file of a WriteNow 4 document.
    case document(Data)
    /// A text file; with `lineBreaks` its lines were broken by hand.
    case text(String, lineBreaks: Bool)

    /// What the Merge Helper has in Insert Fieldname; nil if it is no document.
    public var fieldNames: [String]? {
        let names =
            switch self {
            case .document(let data):
                data.withUnsafeBytes { wt_field_names($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
            case .text(let text, let lineBreaks): wt_field_names_text(text, lineBreaks ? 1 : 0)
            }
        return names.map { decoded($0) }
    }
}

/// File ▸ Merge… under way: a letter and a data document make a document with a letter for each
/// record (spec/merge.md).
public final class Merge {
    /// What it needs before it goes on.
    public enum Step: Equatable {
        case done
        /// The document with this name, `data` telling whether it is the data document: `provide`.
        case document(name: String, data: Bool)
        /// An answer, with the one before it: `answer`.
        case ask(message: String, before: String)
        /// Something is wrong in the letter; the merge can go on.
        case problem(String)
    }

    private struct Told: Decodable {
        var kind: String
        var name, message, before: String?
        var data: Bool?
    }

    private var merge: OpaquePointer?
    private let measured: MeasuredText

    /// Nil when the last record comes before the first.
    init?(_ letter: Session, from: Int?, to: Int?) {
        measured = letter.measured
        let number = { (n: Int?) in n.map { Int32(clamping: $0) } ?? -1 }
        guard let merge = wt_merge_new(letter.session, number(from), number(to), measured.functions) else { return nil }
        self.merge = merge
    }

    deinit { wt_merge_free(merge) }

    public func step() -> Step {
        let told: Told = decoded(wt_merge_step(merge))
        return switch told.kind {
        case "document": .document(name: told.name ?? "", data: told.data ?? false)
        case "ask": .ask(message: told.message ?? "", before: told.before ?? "")
        case "problem": .problem(told.message ?? "")
        default: .done
        }
    }

    /// The document asked for; nil if there is none.
    public func provide(_ source: MergeSource?) {
        switch source {
        case .document(let data):
            _ = data.withUnsafeBytes {
                wt_merge_document(merge, $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
            }
        case .text(let text, let lineBreaks): wt_merge_text(merge, text, lineBreaks ? 1 : 0)
        case nil: _ = wt_merge_document(merge, nil, 0)
        }
    }

    public func answer(_ text: String) { wt_merge_answer(merge, text) }

    /// The letters made so far, as a new document. It is the last thing a merge does.
    public func finish() -> Session {
        defer { merge = nil }
        return Session(wt_merge_finish(merge), measured)
    }
}
