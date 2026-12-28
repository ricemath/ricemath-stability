// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.
import CRiceMathStability

public func errorKind(_ code: Int32) -> Int32 {
    rm_stability_error_kind(code)
}

public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_stability_error_kind_name(code))
}

public func version() -> String {
    String(cString: rm_stability_version())
}

public func noteText(_ note: Int32) -> String {
    String(cString: rm_stability_note_text(note))
}
