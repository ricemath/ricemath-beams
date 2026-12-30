import CRiceMathBeams

/// A number with the standard deviation of its uncertainty. The standard deviation has the unit of the number.
public struct Measured: Sendable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    /// An exact input has a standard deviation of zero.
    public static func exact(_ value: Double) -> Measured { Measured(value, stdDev: 0) }
}

/// A result with a standard deviation and a note. Read the note: a note other than 0 is a warning, or the
/// value is not available (value and standard deviation are NaN).
public struct MeasuredOut: Sendable {
    public let value: Double
    public let stdDev: Double
    public let note: Int32
    /// The partial derivatives with respect to each input (only the `Propagate` functions fill this list).
    public let gradient: [Double]
    /// The kind of the note: 0 none, 1 near_limit, 2 unavailable.
    public var noteKind: Int32 { note & 255 }
    /// The text of the note.
    public var noteDescription: String { Beams.noteText(note) }
}

/// A beam whose arguments have standard deviations.
public struct UncertainBeam: Sendable {
    public var kind: UInt32
    public var args: [Measured]
    public init(_ kind: UInt32, _ args: [Measured]) {
        self.kind = kind
        self.args = args
    }
}

public struct ReactionsU: Sendable {
    public let forceA, forceB, momentA, momentB: MeasuredOut
}

public struct ResponseU: Sendable {
    public let shear, moment, slope, deflection: MeasuredOut
}

public struct ExtremesU: Sendable {
    public let momentValue, momentX, deflectionValue, deflectionX: MeasuredOut
}

private func cm(_ m: Measured) -> rm_measured { rm_measured(value: m.value, std_dev: m.stdDev) }

private func out(_ m: rm_measured_out) -> MeasuredOut {
    MeasuredOut(value: m.value, stdDev: m.std_dev, note: m.note, gradient: [])
}

private func cBeamU(_ b: UncertainBeam) -> rm_beams_beam_u {
    var c = rm_beams_beam_u()
    c.kind = b.kind
    var a = [Measured](repeating: .exact(0), count: 4)
    for (k, m) in b.args.prefix(4).enumerated() { a[k] = m }
    c.args = (cm(a[0]), cm(a[1]), cm(a[2]), cm(a[3]))
    return c
}

private func propagate(
    _ call: (UnsafePointer<Double>, UnsafePointer<Double>, UnsafePointer<Double>?, UnsafeMutablePointer<Double>,
        UnsafeMutablePointer<Double>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<Double>,
        UnsafeMutablePointer<rm_beams_error_detail>) -> Int32,
    inputs n: Int, outputs m: Int, values: [Double], stdDevs: [Double], corr: [Double]?
) throws -> [MeasuredOut] {
    guard values.count == n, stdDevs.count == n, corr == nil || corr!.count == n * n else {
        throw BeamsError(
            kind: .lengthMismatch, field: "values",
            reason: "expected \(n) values, \(n) std_devs and n*n corr")
    }
    var ov = [Double](repeating: 0, count: m)
    var os = [Double](repeating: 0, count: m)
    var on = [Int32](repeating: 0, count: m)
    var og = [Double](repeating: 0, count: m * n)
    var detail = rm_beams_error_detail()
    let code = values.withUnsafeBufferPointer { v in
        stdDevs.withUnsafeBufferPointer { s in
            (corr ?? []).withUnsafeBufferPointer { c in
                call(v.baseAddress!, s.baseAddress!, corr == nil ? nil : c.baseAddress, &ov, &os, &on, &og, &detail)
            }
        }
    }
    if code != 0 { throw BeamsError(code: code, detail: detail) }
    return (0..<m).map { k in
        MeasuredOut(value: ov[k], stdDev: os[k], note: on[k], gradient: Array(og[(k * n)..<((k + 1) * n)]))
    }
}

private let kindArgs = [3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3]

private func beamInputs(_ kind: UInt32, extra: Int) throws -> Int {
    guard Int(kind) < kindArgs.count else {
        throw BeamsError(kind: .invalidInput, field: "kind", reason: "unknown beam kind")
    }
    return kindArgs[Int(kind)] + extra
}

extension Beams {
    // MARK: Beams with a standard deviation

    public static func reactionsU(_ beam: UncertainBeam) throws -> ReactionsU {
        var c = cBeamU(beam)
        let r = try rmCall(rm_beams_reactions_u_t()) { o, d in rm_beams_reactions_u(&c, o, d) }
        return ReactionsU(forceA: out(r.force_a), forceB: out(r.force_b), momentA: out(r.moment_a), momentB: out(r.moment_b))
    }

    public static func atU(_ beam: UncertainBeam, x: Measured, e: Measured, i: Measured) throws -> ResponseU {
        var c = cBeamU(beam)
        let r = try rmCall(rm_beams_response_u_t()) { o, d in rm_beams_at_u(&c, cm(x), cm(e), cm(i), o, d) }
        return ResponseU(shear: out(r.shear), moment: out(r.moment), slope: out(r.slope), deflection: out(r.deflection))
    }

    public static func extremesU(_ beam: UncertainBeam, e: Measured, i: Measured) throws -> ExtremesU {
        var c = cBeamU(beam)
        let r = try rmCall(rm_beams_extremes_u_t()) { o, d in rm_beams_extremes_u(&c, cm(e), cm(i), o, d) }
        return ExtremesU(
            momentValue: out(r.moment_value), momentX: out(r.moment_x),
            deflectionValue: out(r.deflection_value), deflectionX: out(r.deflection_x))
    }

    /// The inputs are the beam arguments in order (see the page). The result has 4 items.
    public static func reactionsPropagate(
        kind: UInt32, values: [Double], stdDevs: [Double], corr: [Double]? = nil
    ) throws -> [MeasuredOut] {
        try propagate(
            { rm_beams_reactions_propagate(kind, $0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: try beamInputs(kind, extra: 0), outputs: 4, values: values, stdDevs: stdDevs, corr: corr)
    }

    /// The inputs are the beam arguments, then x, e and i.
    public static func atPropagate(
        kind: UInt32, values: [Double], stdDevs: [Double], corr: [Double]? = nil
    ) throws -> [MeasuredOut] {
        try propagate(
            { rm_beams_at_propagate(kind, $0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: try beamInputs(kind, extra: 3), outputs: 4, values: values, stdDevs: stdDevs, corr: corr)
    }

    /// The inputs are the beam arguments, then e and i.
    public static func extremesPropagate(
        kind: UInt32, values: [Double], stdDevs: [Double], corr: [Double]? = nil
    ) throws -> [MeasuredOut] {
        try propagate(
            { rm_beams_extremes_propagate(kind, $0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: try beamInputs(kind, extra: 2), outputs: 4, values: values, stdDevs: stdDevs, corr: corr)
    }

    // MARK: Influence lines with a standard deviation

    public static func influenceReactionAU(span: Measured, loadX: Measured) throws -> MeasuredOut {
        out(try rmCall(rm_measured_out()) { o, d in rm_beams_influence_reaction_a_u(cm(span), cm(loadX), o, d) })
    }

    public static func influenceReactionBU(span: Measured, loadX: Measured) throws -> MeasuredOut {
        out(try rmCall(rm_measured_out()) { o, d in rm_beams_influence_reaction_b_u(cm(span), cm(loadX), o, d) })
    }

    public static func influenceShearU(span: Measured, section: Measured, loadX: Measured) throws -> MeasuredOut {
        out(try rmCall(rm_measured_out()) { o, d in rm_beams_influence_shear_u(cm(span), cm(section), cm(loadX), o, d) })
    }

    public static func influenceMomentU(span: Measured, section: Measured, loadX: Measured) throws -> MeasuredOut {
        out(try rmCall(rm_measured_out()) { o, d in rm_beams_influence_moment_u(cm(span), cm(section), cm(loadX), o, d) })
    }

    public static func influenceDeflectionU(
        span: Measured, section: Measured, loadX: Measured, e: Measured, i: Measured
    ) throws -> MeasuredOut {
        out(
            try rmCall(rm_measured_out()) { o, d in
                rm_beams_influence_deflection_u(cm(span), cm(section), cm(loadX), cm(e), cm(i), o, d)
            })
    }

    public static func influenceSlopeU(
        span: Measured, section: Measured, loadX: Measured, e: Measured, i: Measured
    ) throws -> MeasuredOut {
        out(
            try rmCall(rm_measured_out()) { o, d in
                rm_beams_influence_slope_u(cm(span), cm(section), cm(loadX), cm(e), cm(i), o, d)
            })
    }

    public static func influenceReactionAPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> MeasuredOut {
        try propagate(
            { rm_beams_influence_reaction_a_propagate($0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: 2, outputs: 1, values: values, stdDevs: stdDevs, corr: corr)[0]
    }

    public static func influenceReactionBPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> MeasuredOut {
        try propagate(
            { rm_beams_influence_reaction_b_propagate($0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: 2, outputs: 1, values: values, stdDevs: stdDevs, corr: corr)[0]
    }

    public static func influenceShearPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> MeasuredOut {
        try propagate(
            { rm_beams_influence_shear_propagate($0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: 3, outputs: 1, values: values, stdDevs: stdDevs, corr: corr)[0]
    }

    public static func influenceMomentPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> MeasuredOut {
        try propagate(
            { rm_beams_influence_moment_propagate($0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: 3, outputs: 1, values: values, stdDevs: stdDevs, corr: corr)[0]
    }

    public static func influenceDeflectionPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> MeasuredOut {
        try propagate(
            { rm_beams_influence_deflection_propagate($0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: 5, outputs: 1, values: values, stdDevs: stdDevs, corr: corr)[0]
    }

    public static func influenceSlopePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> MeasuredOut {
        try propagate(
            { rm_beams_influence_slope_propagate($0, $1, $2, $3, $4, $5, $6, $7) },
            inputs: 5, outputs: 1, values: values, stdDevs: stdDevs, corr: corr)[0]
    }
}
