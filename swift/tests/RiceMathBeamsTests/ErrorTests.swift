import XCTest

@testable import RiceMathBeams

/// Given an input that the library rejects, the call throws a BeamsError with kind and fields, and the process goes on.
final class ErrorTests: XCTestCase {
    func testInfluenceRejectsPlaceOutsideTheBeam() {
        XCTAssertThrowsError(try Beams.influenceReactionA(span: 4.0, loadX: -1.0)) { error in
            guard let e = error as? BeamsError else { return XCTFail("not a BeamsError") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "load_x")
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertEqual(e.detailCode & 255, 1)
            XCTAssertTrue(e.description.contains("invalidInput") && e.description.contains("load_x"))
        }
    }

    func testNegativeModulusNamesTheInput() {
        XCTAssertThrowsError(try Beams.at(Beam<Double>(0, 4.0, 2.0, 10.0), x: 1.0, e: -5.0, i: 1.0)) { error in
            let e = error as? BeamsError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "e")
        }
    }

    func testUnknownBeamKindAndNaN() {
        XCTAssertThrowsError(try Beams.reactions(Beam<Double>(99, 4.0))) { error in
            XCTAssertEqual((error as? BeamsError)?.field, "kind")
        }
        XCTAssertThrowsError(try Beams.at(Beam<Double>(0, 4.0, 2.0, 10.0), x: .nan, e: 1.0, i: 1.0)) { error in
            XCTAssertEqual((error as? BeamsError)?.kind, .invalidInput)
        }
    }

    func testFloatOverloadThrowsToo() {
        XCTAssertThrowsError(try Beams.influenceReactionA(span: Float(4), loadX: Float(-1))) { error in
            XCTAssertEqual((error as? BeamsError)?.field, "load_x")
        }
    }

    func testShortListGivesLengthMismatch() {
        XCTAssertThrowsError(try Beams.reactionsPropagate(kind: 0, values: [4.0], stdDevs: [0.1])) { error in
            XCTAssertEqual((error as? BeamsError)?.kind, .lengthMismatch)
        }
    }

    func testNegativeStdDevNamesStdDev() {
        XCTAssertThrowsError(
            try Beams.influenceReactionAPropagate(values: [4.0, 2.0], stdDevs: [-0.1, 0.0])
        ) { error in
            let e = error as? BeamsError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "std_dev")
        }
    }

    func testZeroSpansGiveAnErrorNotAPanic() {
        XCTAssertThrowsError(try Beams.continuousSpanEnds([SpanLoad<Double>]())) { error in
            XCTAssertNotEqual((error as? BeamsError)?.kind, .panic)
        }
    }

    func testAGoodCallAfterTheErrorsStillWorks() throws {
        _ = try? Beams.influenceReactionA(span: 4.0, loadX: -1.0)
        XCTAssertEqual(try Beams.influenceReactionA(span: 4.0, loadX: 1.0), 0.75)
    }
}
