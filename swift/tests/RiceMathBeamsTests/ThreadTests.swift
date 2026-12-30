import Dispatch
import Foundation
import XCTest

@testable import RiceMathBeams

private final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}

/// Given four threads, each thread gets its own results and none of the calls fails.
final class ThreadTests: XCTestCase {
    func testFourThreadsCallTheLibrary() {
        let failures = Failures()
        DispatchQueue.concurrentPerform(iterations: 4) { worker in
            for k in 0..<500 {
                let span = Double(4 + worker)
                let x = Double(k % 4) * 0.5 + 0.5
                do {
                    let r = try Beams.influenceReactionA(span: span, loadX: x)
                    if r != (span - x) / span { failures.add() }
                    let beam = Beam<Double>(0, span, span / 2, 10.0)
                    let reaction = try Beams.reactions(beam)
                    if reaction.forceA != 5.0 { failures.add() }
                    _ = try? Beams.influenceReactionA(span: span, loadX: -1.0)
                } catch {
                    failures.add()
                }
            }
        }
        XCTAssertEqual(failures.value, 0)
    }
}
