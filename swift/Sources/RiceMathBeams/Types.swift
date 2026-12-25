import CRiceMathBeams

/// The kind of an error. The numbers are the kinds of the C library.
public enum ErrorKind: Int, Sendable {
    case invalidInput = 1
    case lengthMismatch = 2
    case noValue = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case unavailable = 7
    case nonFinite = 8
}

/// The error that a call throws when the library rejects an input.
public struct BeamsError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    /// The return code of the C library: kind + 256 * (argument position + 1).
    public let detailCode: Int32
    /// Tells which numeric fields are valid: expected 1, found 2, index 4, expectedValue 8, foundValue 16.
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double
    /// The name of the rejected input.
    public let field: String
    public let reason: String

    public init(kind: ErrorKind, field: String, reason: String) {
        self.kind = kind
        self.detailCode = Int32(kind.rawValue)
        self.set = 0
        self.expected = 0
        self.found = 0
        self.index = 0
        self.expectedValue = 0
        self.foundValue = 0
        self.field = field
        self.reason = reason
    }

    init(code: Int32, detail: rm_beams_error_detail) {
        self.kind = ErrorKind(rawValue: Int(code & 255)) ?? .unknownError
        self.detailCode = detail.code != 0 ? detail.code : code
        self.set = detail.set
        self.expected = detail.expected
        self.found = detail.found
        self.index = detail.index
        self.expectedValue = detail.expected_value
        self.foundValue = detail.found_value
        self.field = BeamsError.text(detail.field)
        self.reason = BeamsError.text(detail.reason)
    }

    private static func text<T>(_ buffer: T) -> String {
        withUnsafeBytes(of: buffer) { bytes in
            String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
        }
    }

    public var description: String { "\(kind): \(field): \(reason)" }
}

/// A beam type of the library with its constructor arguments. `kind` is 0 to 16; unused arguments stay zero.
public struct Beam<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public var kind: UInt32
    public var a0, a1, a2, a3: Real
    public init(_ kind: UInt32, _ a0: Real = 0, _ a1: Real = 0, _ a2: Real = 0, _ a3: Real = 0) {
        self.kind = kind
        self.a0 = a0
        self.a1 = a1
        self.a2 = a2
        self.a3 = a3
    }
}

/// A load: kind 0 point (a, p), 1 couple (a, m), 2 distributed (a1, a2, w1, w2).
public struct Load<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public var kind: UInt32
    public var a0, a1, a2, a3: Real
    public init(_ kind: UInt32, _ a0: Real = 0, _ a1: Real = 0, _ a2: Real = 0, _ a3: Real = 0) {
        self.kind = kind
        self.a0 = a0
        self.a1 = a1
        self.a2 = a2
        self.a3 = a3
    }
}

/// A beam with loads. Support codes: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple.
public struct LoadedBeam<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public var length: Real
    public var supports: UInt32
    public var loads: [Load<Real>]
    public init(length: Real, supports: UInt32 = 0, loads: [Load<Real>]) {
        self.length = length
        self.supports = supports
        self.loads = loads
    }
}

/// One span of a continuous beam: an even load `w` and one point force `p` at the place `a`.
public struct SpanLoad<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public var length, w, p, a: Real
    public init(length: Real, w: Real, p: Real, a: Real) {
        self.length = length
        self.w = w
        self.p = p
        self.a = a
    }
}

/// One span of the general stiffness method.
public struct StiffnessSpan<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public var length, e, i: Real
    public var loads: [Load<Real>]
    public init(length: Real, e: Real, i: Real, loads: [Load<Real>]) {
        self.length = length
        self.e = e
        self.i = i
        self.loads = loads
    }
}

public struct Reactions<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public let forceA, forceB, momentA, momentB: Real
}

public struct Response<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public let shear, moment, slope, deflection: Real
}

public struct Extremes<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public let momentValue, momentX, deflectionValue, deflectionX: Real
}

public struct MovingMoment<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public let value, section, front: Real
}

public struct SpanEnds<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public let momentLeft, momentRight, shearLeft, shearRight: Real
}

public struct SpanSolution<Real: BinaryFloatingPoint & Sendable>: Sendable {
    public let forceA, forceB, momentA, momentB, deflectionA, slopeA, deflectionB, slopeB: Real
}

/// The functions of the library are static methods of this type.
public enum Beams {}

// Shared helpers for the call of a C function.

func rmCall<T>(
    _ zero: T,
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_beams_error_detail>) -> Int32
) throws -> T {
    var out = zero
    var detail = rm_beams_error_detail()
    let code = withUnsafeMutablePointer(to: &out) { o in
        withUnsafeMutablePointer(to: &detail) { d in body(o, d) }
    }
    if code != 0 { throw BeamsError(code: code, detail: detail) }
    return out
}

func rmCallArray<T>(
    _ zero: T,
    count: Int,
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_beams_error_detail>) -> Int32
) throws -> [T] {
    var out = [T](repeating: zero, count: max(count, 1))
    var detail = rm_beams_error_detail()
    let code = out.withUnsafeMutableBufferPointer { o in
        withUnsafeMutablePointer(to: &detail) { d in body(o.baseAddress!, d) }
    }
    if code != 0 { throw BeamsError(code: code, detail: detail) }
    return Array(out.prefix(count))
}

func rmCallOut<T>(
    _ zero: T,
    _ body: (UnsafeMutablePointer<rm_beams_error_detail>) -> Int32
) throws {
    var detail = rm_beams_error_detail()
    let code = withUnsafeMutablePointer(to: &detail) { d in body(d) }
    if code != 0 { throw BeamsError(code: code, detail: detail) }
}
