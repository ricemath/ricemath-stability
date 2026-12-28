import Foundation
import XCTest

import RiceMathStability

/// Replay of tests/data/uncertain_reference.tsv (identity rows) with the tolerance of the Java test.
final class ReplayTests: XCTestCase {
    let tolerance = 1e-9

    func numbers(_ text: Substring) -> [Double] {
        text.split(separator: ",").map { Double($0)! }
    }

    func near(_ got: Double, _ want: Double, _ what: String) {
        let scale = max(abs(want), 1e-300)
        XCTAssertTrue(abs(got - want) <= tolerance * scale + 1e-300, "\(what): got \(got), want \(want)")
    }

    func testReferenceReplay() throws {
        let text = try readRepositoryFile("tests/data/uncertain_reference.tsv")
        let plain = ReplayTable.plain()
        let measured = ReplayTable.measured()
        let floats = ReplayTable.float()
        var rows = 0
        var replayed = Set<String>()
        for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
            if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false)
            if f[3] != "identity" { continue }
            let name = String(f[0])
            let values = numbers(f[1])
            let devs = numbers(f[2])
            let inputs = zip(values, devs).map { Measured($0, stdDev: $1) }
            let call = try XCTUnwrap(measured[name], "no Swift call for \(name)")
            let plainCall = try XCTUnwrap(plain[name], "no plain Swift call for \(name)")
            let result = try call(inputs)[0]
            XCTAssertEqual(result.value.bitPattern, try plainCall(values)[0].bitPattern, "\(name) value")
            let gradient = numbers(f[4])
            near(result.stdDev, Double(f[5])!, "\(name) stdDev")
            XCTAssertGreaterThanOrEqual(result.gradient.count, gradient.count, "\(name) gradient length")
            for (i, want) in gradient.enumerated() where i < result.gradient.count {
                near(result.gradient[i], want, "\(name) gradient \(i)")
            }
            if let floatCall = floats[name] {
                let got = try floatCall(values.map { Float($0) })[0]
                let want = try plainCall(values)[0]
                XCTAssertEqual(Double(got), want, accuracy: abs(want) * 1e-4 + 1e-30, "\(name) float")
            }
            replayed.insert(name)
            rows += 1
        }
        XCTAssertGreaterThan(rows, 0, "no rows replayed")
        for name in plain.keys.sorted() where !replayed.contains(name) {
            print("no replay data: \(name): the table tests/data/uncertain_reference.tsv has no row for it")
        }
        print("reference replay: \(rows) rows")
    }
}
