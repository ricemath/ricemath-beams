import Foundation
import XCTest

@testable import RiceMathBeams

/// Given each function of the C headers, the package has a Swift function or a row in docs/language-coverage.md.
final class CoverageTests: XCTestCase {
    private func source(_ name: String) throws -> String {
        try readText("swift/Sources/RiceMathBeams/" + name)
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let functions = try headerFunctions()
        XCTAssertGreaterThan(functions.count, 0, "the header parser found no function")
        var reasons: [String: String] = [:]
        for line in try readText("docs/language-coverage.md").split(separator: "\n") {
            let cells = line.split(separator: "|", omittingEmptySubsequences: false).map {
                $0.trimmingCharacters(in: .whitespaces)
            }
            if cells.count >= 5, cells[1] == "Swift", cells[2].hasPrefix("rm_beams_"), !cells[3].isEmpty {
                reasons[cells[2]] = cells[3]
            }
        }
        let doubleSource = try source("BeamsDouble.swift")
        let floatSource = try source("BeamsFloat.swift")
        let other = try source("Names.swift") + (try source("Uncertain.swift"))
        let page = try readText("swift/README.md")
        var calls = 0
        var documented = 0
        for function in functions {
            var base = String(function.dropFirst("rm_beams_".count))
            let single = base.contains("_f32")
            base = base.replacingOccurrences(of: "_f32", with: "")
            let name = camel(base)
            let uncertain = base.hasSuffix("_u") || base.hasSuffix("_propagate")
            let haystack = single ? floatSource : (uncertain || !doubleSource.contains("static func \(name)(") ? other : doubleSource)
            if !(single && uncertain), haystack.contains("static func \(name)(") {
                XCTAssertTrue(page.contains("`\(name)()`"), "\(name)() is missing from swift/README.md")
                calls += 1
            } else if reasons[function] != nil {
                documented += 1
            } else {
                XCTFail("\(function) has no Swift function \(name) and no row for Swift in docs/language-coverage.md")
            }
        }
        for function in reasons.keys {
            XCTAssertTrue(functions.contains(function), "docs/language-coverage.md names \(function), which is not in the headers")
        }
        XCTAssertEqual(calls + documented, functions.count)
        print("Swift header coverage: \(functions.count) functions, \(calls) with a call, \(documented) with a named reason")
    }

    func testNoSkipAndNoUnsafeFlagsInTheSwiftFolder() throws {
        let skip = "XCT" + "Skip"
        let flags = "unsafe" + "Flags"
        let folder = repositoryRoot().appendingPathComponent("swift")
        var seen = 0
        let walker = FileManager.default.enumerator(at: folder, includingPropertiesForKeys: nil)!
        for case let url as URL in walker {
            if url.pathComponents.contains(".build") { walker.skipDescendants(); continue }
            guard ["swift", "md", "modulemap"].contains(url.pathExtension) else { continue }
            let text = try String(contentsOf: url, encoding: .utf8)
            XCTAssertFalse(text.contains(skip), "\(url.lastPathComponent) uses \(skip)")
            XCTAssertFalse(text.contains(flags), "\(url.lastPathComponent) uses \(flags)")
            seen += 1
        }
        XCTAssertGreaterThan(seen, 5)
    }

    func testPageIsNotUnderConstruction() throws {
        let construction = try readText("docs/pages/under-construction.md")
        XCTAssertFalse(construction.contains("<a id=\"swift\">"), "Swift is still under construction")
        XCTAssertFalse(construction.contains("Swift (under construction)"), "Swift is still under construction")
        XCTAssertFalse(try readText("README.md").contains("Swift (under construction)"))
        XCTAssertTrue(try readText("swift/README.md").contains("## Release notes"))
    }
}
