import XCTest

@testable import RiceMathBeams

/// Results, results with a standard deviation and the names of the C library.
final class ResultTests: XCTestCase {
    func testReactionsOfASimpleBeam() throws {
        let r = try Beams.reactions(Beam<Double>(0, 4.0, 2.0, 10.0))
        XCTAssertEqual(r.forceA, 5.0)
        XCTAssertEqual(r.forceB, 5.0)
        let f = try Beams.reactions(Beam<Float>(0, 4, 2, 10))
        XCTAssertEqual(f.forceA, 5)
    }

    func testStandardDeviationAndNote() throws {
        let r = try Beams.influenceReactionAU(span: Measured(4.0, stdDev: 0.1), loadX: .exact(1.0))
        XCTAssertEqual(r.value, 0.75, accuracy: 1e-12)
        XCTAssertGreaterThan(r.stdDev, 0)
        XCTAssertEqual(r.note, 0)
        let u = try Beams.reactionsU(UncertainBeam(0, [Measured(4.0, stdDev: 0.1), .exact(2.0), .exact(10.0)]))
        XCTAssertEqual(u.forceA.value, 5.0, accuracy: 1e-12)
        let g = try Beams.reactionsPropagate(kind: 0, values: [4.0, 2.0, 10.0], stdDevs: [0.1, 0.0, 0.0])
        XCTAssertEqual(g.count, 4)
        XCTAssertEqual(g[0].gradient.count, 3)
        XCTAssertEqual(g[0].value, u.forceA.value, accuracy: 1e-12)
    }

    func testNamesAndVersion() {
        XCTAssertEqual(Beams.errorKind(1 + 256 * 3), 1)
        XCTAssertFalse(Beams.errorKindName(1).isEmpty)
        XCTAssertFalse(Beams.statusName(1).isEmpty)
        XCTAssertFalse(Beams.kindName(0).isEmpty)
        XCTAssertFalse(Beams.version().isEmpty)
        XCTAssertFalse(Beams.noteText(1 + 256).isEmpty)
    }

    func testStiffnessAndMoving() throws {
        let span = StiffnessSpan<Double>(length: 4.0, e: 200.0, i: 2.0, loads: [Load(0, 2.0, 10.0)])
        let solution = try Beams.stiffnessSolve([span], supports: [1, 1])
        XCTAssertEqual(solution.forceA + solution.forceB, 10.0, accuracy: 1e-9)
        let at = try Beams.stiffnessAt([span], supports: [1, 1], span: 0, x: 2.0)
        XCTAssertFalse(at.moment.isNaN)
        let m = try Beams.movingMaxMoment(span: 10.0, axles: [10.0, 10.0], spacings: [2.0])
        XCTAssertGreaterThan(m.value, 0)
    }
}
