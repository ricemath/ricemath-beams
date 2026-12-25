import Foundation
import XCTest

@testable import RiceMathBeams

struct ReplayFailure: Error { let message: String }

let beamNames = [
    "simple_point", "simple_uniform", "simple_partial_uniform", "simple_triangular", "simple_couple",
    "simple_end_moments", "cantilever_point", "cantilever_uniform", "cantilever_end_couple",
    "cantilever_partial_uniform", "cantilever_triangular", "fixed_point", "fixed_uniform", "propped_point",
    "propped_uniform", "overhang_point", "overhang_uniform",
]

func hex(_ value: Double) -> String {
    let digits = String(value.bitPattern, radix: 16)
    return String(repeating: "0", count: 16 - digits.count) + digits
}

/// Given the replay data of the native tests, the Swift calls give the same bits and the same error kinds.
/// The tolerance is the one of the Java tests: the bits are equal.
final class ReplayTests: XCTestCase {
    func testReplayOfTheNativeResults() throws {
        let path =
            ProcessInfo.processInfo.environment["RICEMATH_BEAMS_REPLAY"]
            ?? repositoryRoot().appendingPathComponent("target/java/fixture_results.tsv").path
        XCTAssertTrue(FileManager.default.fileExists(atPath: path), "replay data \(path) is missing")
        let text = try String(contentsOfFile: path, encoding: .utf8)
        var count = 0
        var end = -1
        for line in text.split(separator: "\n") {
            if line.hasPrefix("END ") { end = Int(line.dropFirst(4)) ?? -1; continue }
            let row = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard row.count == 9, row[0] == "R" else { XCTFail("bad row: \(line)"); continue }
            let a: [Double] =
                row[5] == "-" ? [] : row[5].split(separator: ",").map { Double(bitPattern: UInt64($0, radix: 16)!) }
            do {
                let value =
                    row[1] == "f32"
                    ? try ReplayFloat.run(function: row[2], what: row[3], a: a)
                    : try ReplayDouble.run(function: row[2], what: row[3], a: a)
                XCTAssertEqual(row[6], "0", "expected an error: \(line)")
                let bits = value.isEmpty ? "-" : value.map(hex).joined(separator: ",")
                XCTAssertEqual(bits, row[7], "\(line)")
            } catch let e as BeamsError {
                XCTAssertEqual(String(Int(e.detailCode & 255)), row[6], "\(line) \(e)")
                XCTAssertTrue(row[8] == "-" || row[8] == e.field, "\(line) field \(e.field)")
            } catch {
                XCTFail("\(line): \(error)")
            }
            count += 1
        }
        XCTAssertEqual(end, count, "incomplete replay")
        XCTAssertGreaterThanOrEqual(count, 1000, "too few rows")
        print("Swift replay: \(count) rows compared, identical bits and error kinds")
    }
}

enum ReplayDouble {
    typealias R = Double

    static func run(function: String, what: String, a: [Double]) throws -> [Double] {
        let r = a.map { R($0) }
        if let kind = beamNames.firstIndex(of: function) {
            let extra = what == "at" ? 3 : (what == "extremes" ? 2 : 0)
            let offset = r.count - extra
            var p = Array(r[0..<offset])
            while p.count < 4 { p.append(0) }
            let beam = Beam<R>(UInt32(kind), p[0], p[1], p[2], p[3])
            switch what {
            case "new": _ = try Beams.reactions(beam); return []
            case "reactions": return try Beams.reactions(beam).flat
            case "at": return try Beams.at(beam, x: r[offset], e: r[offset + 1], i: r[offset + 2]).flat
            case "extremes": return try Beams.extremes(beam, e: r[offset], i: r[offset + 1]).flat
            default: throw ReplayFailure(message: "unmapped result \(what) of \(function)")
            }
        }
        if function.hasPrefix("loaded_beam") {
            let start = function == "loaded_beam_supports" ? 1 : 0
            let n = Int(a[start + 1])
            var loads: [Load<R>] = []
            for k in 0..<n {
                let p = start + 2 + 5 * k
                loads.append(Load<R>(UInt32(a[p]), r[p + 1], r[p + 2], r[p + 3], r[p + 4]))
            }
            let beam = LoadedBeam<R>(length: r[start], supports: start == 1 ? UInt32(a[0]) : 0, loads: loads)
            let offset = start + 2 + 5 * n
            switch what {
            case "new": _ = try Beams.loadedReactions(beam); return []
            case "reactions": return try Beams.loadedReactions(beam).flat
            case "at": return try Beams.loadedAt(beam, x: r[offset], e: r[offset + 1], i: r[offset + 2]).flat
            case "extremes": return try Beams.loadedExtremes(beam, e: r[offset], i: r[offset + 1]).flat
            default: throw ReplayFailure(message: "unmapped result \(what) of \(function)")
            }
        }
        switch function {
        case "influence_reaction_a": return [Double(try Beams.influenceReactionA(span: r[0], loadX: r[1]))]
        case "influence_reaction_b": return [Double(try Beams.influenceReactionB(span: r[0], loadX: r[1]))]
        case "influence_shear": return [Double(try Beams.influenceShear(span: r[0], section: r[1], loadX: r[2]))]
        case "influence_moment": return [Double(try Beams.influenceMoment(span: r[0], section: r[1], loadX: r[2]))]
        case "moving_max_moment_at", "moving_max_moment":
            let lead = function.hasSuffix("_at") ? 2 : 1
            let n = Int(a[lead])
            let ns = Int(a[lead + 1])
            let axles = Array(r[(lead + 2)..<(lead + 2 + n)])
            let spacings = Array(r[(lead + 2 + n)..<(lead + 2 + n + ns)])
            if lead == 2 {
                return try Beams.movingMaxMomentAt(span: r[0], section: r[1], axles: axles, spacings: spacings).flat
            }
            return try Beams.movingMaxMoment(span: r[0], axles: axles, spacings: spacings).flat
        case "continuous_span_ends", "continuous_at":
            let n = Int(a[0])
            var spans: [SpanLoad<R>] = []
            for k in 0..<n {
                spans.append(SpanLoad<R>(length: r[1 + 4 * k], w: r[2 + 4 * k], p: r[3 + 4 * k], a: r[4 + 4 * k]))
            }
            if function == "continuous_span_ends" {
                return try Beams.continuousSpanEnds(spans).flatMap { $0.flat }
            }
            let o = 1 + 4 * n
            return try Beams.continuousAt(spans, span: Int(a[o]), x: r[o + 1], e: r[o + 2], i: r[o + 3]).flat
        default:
            throw ReplayFailure(message: "unmapped replay function \(function)")
        }
    }
}

enum ReplayFloat {
    typealias R = Float

    static func run(function: String, what: String, a: [Double]) throws -> [Double] {
        let r = a.map { R($0) }
        if let kind = beamNames.firstIndex(of: function) {
            let extra = what == "at" ? 3 : (what == "extremes" ? 2 : 0)
            let offset = r.count - extra
            var p = Array(r[0..<offset])
            while p.count < 4 { p.append(0) }
            let beam = Beam<R>(UInt32(kind), p[0], p[1], p[2], p[3])
            switch what {
            case "new": _ = try Beams.reactions(beam); return []
            case "reactions": return try Beams.reactions(beam).flat
            case "at": return try Beams.at(beam, x: r[offset], e: r[offset + 1], i: r[offset + 2]).flat
            case "extremes": return try Beams.extremes(beam, e: r[offset], i: r[offset + 1]).flat
            default: throw ReplayFailure(message: "unmapped result \(what) of \(function)")
            }
        }
        if function.hasPrefix("loaded_beam") {
            let start = function == "loaded_beam_supports" ? 1 : 0
            let n = Int(a[start + 1])
            var loads: [Load<R>] = []
            for k in 0..<n {
                let p = start + 2 + 5 * k
                loads.append(Load<R>(UInt32(a[p]), r[p + 1], r[p + 2], r[p + 3], r[p + 4]))
            }
            let beam = LoadedBeam<R>(length: r[start], supports: start == 1 ? UInt32(a[0]) : 0, loads: loads)
            let offset = start + 2 + 5 * n
            switch what {
            case "new": _ = try Beams.loadedReactions(beam); return []
            case "reactions": return try Beams.loadedReactions(beam).flat
            case "at": return try Beams.loadedAt(beam, x: r[offset], e: r[offset + 1], i: r[offset + 2]).flat
            case "extremes": return try Beams.loadedExtremes(beam, e: r[offset], i: r[offset + 1]).flat
            default: throw ReplayFailure(message: "unmapped result \(what) of \(function)")
            }
        }
        switch function {
        case "influence_reaction_a": return [Double(try Beams.influenceReactionA(span: r[0], loadX: r[1]))]
        case "influence_reaction_b": return [Double(try Beams.influenceReactionB(span: r[0], loadX: r[1]))]
        case "influence_shear": return [Double(try Beams.influenceShear(span: r[0], section: r[1], loadX: r[2]))]
        case "influence_moment": return [Double(try Beams.influenceMoment(span: r[0], section: r[1], loadX: r[2]))]
        case "moving_max_moment_at", "moving_max_moment":
            let lead = function.hasSuffix("_at") ? 2 : 1
            let n = Int(a[lead])
            let ns = Int(a[lead + 1])
            let axles = Array(r[(lead + 2)..<(lead + 2 + n)])
            let spacings = Array(r[(lead + 2 + n)..<(lead + 2 + n + ns)])
            if lead == 2 {
                return try Beams.movingMaxMomentAt(span: r[0], section: r[1], axles: axles, spacings: spacings).flat
            }
            return try Beams.movingMaxMoment(span: r[0], axles: axles, spacings: spacings).flat
        case "continuous_span_ends", "continuous_at":
            let n = Int(a[0])
            var spans: [SpanLoad<R>] = []
            for k in 0..<n {
                spans.append(SpanLoad<R>(length: r[1 + 4 * k], w: r[2 + 4 * k], p: r[3 + 4 * k], a: r[4 + 4 * k]))
            }
            if function == "continuous_span_ends" {
                return try Beams.continuousSpanEnds(spans).flatMap { $0.flat }
            }
            let o = 1 + 4 * n
            return try Beams.continuousAt(spans, span: Int(a[o]), x: r[o + 1], e: r[o + 2], i: r[o + 3]).flat
        default:
            throw ReplayFailure(message: "unmapped replay function \(function)")
        }
    }
}
