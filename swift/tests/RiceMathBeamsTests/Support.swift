import Foundation
import XCTest

@testable import RiceMathBeams

/// The root folder of the repository (this file is in swift/tests/RiceMathBeamsTests).
func repositoryRoot() -> URL {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repositoryRoot().appendingPathComponent(relative), encoding: .utf8)
}

/// The names of the C functions that the two headers declare. Zero names is a failure of the caller.
func headerFunctions() throws -> [String] {
    var names: [String] = []
    let pattern = try NSRegularExpression(
        pattern: "^(?:int32_t|const char \\*)\\s*(rm_beams_[a-z0-9_]+)\\(", options: [.anchorsMatchLines])
    for header in ["capi/include/ricemath_beams.h", "capi/include/ricemath_beams_uncertain.h"] {
        let text = try readText(header)
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            names.append(String(text[Range(match.range(at: 1), in: text)!]))
        }
    }
    return names
}

/// "influence_reaction_a_u" gives "influenceReactionAU".
func camel(_ snake: String) -> String {
    let parts = snake.split(separator: "_").map(String.init)
    return parts.enumerated().map { $0.offset == 0 ? $0.element : $0.element.prefix(1).uppercased() + $0.element.dropFirst() }
        .joined()
}

extension Reactions { var flat: [Double] { [forceA, forceB, momentA, momentB].map { Double($0) } } }
extension Response { var flat: [Double] { [shear, moment, slope, deflection].map { Double($0) } } }
extension Extremes {
    var flat: [Double] { [momentValue, momentX, deflectionValue, deflectionX].map { Double($0) } }
}
extension MovingMoment { var flat: [Double] { [value, section, front].map { Double($0) } } }
extension SpanEnds { var flat: [Double] { [momentLeft, momentRight, shearLeft, shearRight].map { Double($0) } } }
