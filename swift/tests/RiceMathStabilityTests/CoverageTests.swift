import Foundation
import XCTest

@testable import RiceMathStability

final class CoverageTests: XCTestCase {
    func headerNames() throws -> [String] {
        var names = Set<String>()
        let pattern = try NSRegularExpression(pattern: #"rm_stability_(\w+)\("#)
        for header in ["ricemath_stability.h", "ricemath_stability_uncertain.h"] {
            let text = try readRepositoryFile("capi/include/" + header)
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                names.insert(String(text[Range(match.range(at: 1), in: text)!]))
            }
        }
        return names.sorted()
    }

    func reasons() throws -> [String: String] {
        var found: [String: String] = [:]
        let text = try readRepositoryFile("swift/not-in-this-package.tsv")
        for line in text.split(separator: "\n").dropFirst() {
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(cells.count, 2, "a line of not-in-this-package.tsv has no reason: \(line)")
            if cells.count == 2 { found[cells[0].replacingOccurrences(of: "rm_stability_", with: "")] = cells[1] }
        }
        return found
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        let reasons = try reasons()
        let sources = try FileManager.default.contentsOfDirectory(
            atPath: repositoryRoot.appendingPathComponent("swift/Sources/RiceMathStability").path)
        var code = ""
        for file in sources where file.hasSuffix(".swift") && file != "Coverage.swift" {
            code += try readRepositoryFile("swift/Sources/RiceMathStability/" + file)
        }
        var missing: [String] = []
        for name in names {
            let called = coveredCalls[name] != nil && code.contains("rm_stability_\(name)(")
            if !called && reasons[name] == nil { missing.append(name) }
            if called && reasons[name] != nil {
                XCTFail("\(name) has a Swift call and a line in not-in-this-package.tsv")
            }
        }
        XCTAssertEqual(missing, [], "no Swift call and no line in not-in-this-package.tsv for: \(missing)")
        for name in reasons.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names \(name), which is not in the C headers")
        }
    }
}
