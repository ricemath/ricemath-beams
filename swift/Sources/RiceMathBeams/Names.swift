import CRiceMathBeams

extension Beams {
    /// The kind of a return code of the C library.
    public static func errorKind(_ code: Int32) -> Int32 { rm_beams_error_kind(code) }

    /// The name of the kind of a return code.
    public static func errorKindName(_ code: Int32) -> String { String(cString: rm_beams_error_kind_name(code)) }

    /// The name of a status (an error kind).
    public static func statusName(_ status: Int32) -> String { String(cString: rm_beams_status_name(status)) }

    /// The name of a beam kind number.
    public static func kindName(_ kind: UInt32) -> String { String(cString: rm_beams_kind_name(kind)) }

    /// The version of the C library as text.
    public static func version() -> String { String(cString: rm_beams_version()) }

    /// The static text of a note number of a result with a standard deviation.
    public static func noteText(_ note: Int32) -> String { String(cString: rm_beams_note_text(note)) }
}
