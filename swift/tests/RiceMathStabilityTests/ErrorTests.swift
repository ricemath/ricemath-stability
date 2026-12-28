import XCTest

import RiceMathStability

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try eulerLoad(e: 200000.0, i: 1e6, lEff: 0.0)) { error in
            guard let error = error as? StabilityError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "l_eff")
            XCTAssertEqual(error.position, 2)
            XCTAssertFalse(error.reason.isEmpty)
        }
    }

    func testFloatFormThrows() {
        XCTAssertThrowsError(try eulerLoad(e: Float(200000.0), i: 1e6, lEff: Float(0.0))) { error in
            XCTAssertEqual((error as? StabilityError)?.kind, .invalidInput)
        }
    }

    func testNotANumberNamesTheInput() {
        XCTAssertThrowsError(try eulerLoad(e: Double.nan, i: 1e6, lEff: 3000.0)) { error in
            XCTAssertEqual((error as? StabilityError)?.field, "e")
            XCTAssertEqual((error as? StabilityError)?.position, 0)
        }
    }

    func testMeasuredRejectsNegativeStdDev() {
        let bad = Measured(1.0, stdDev: -1.0)
        XCTAssertThrowsError(try eulerLoad(e: bad, i: Measured(8.0), lEff: Measured(4.0))) { error in
            XCTAssertEqual((error as? StabilityError)?.field, "std_dev")
        }
    }

    func testUtilityFunctions() {
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(errorKind(1), 1)
        XCTAssertFalse(errorKindName(1).isEmpty)
        XCTAssertFalse(noteText(1).isEmpty)
    }

    func testValuesOfAPlainCall() throws {
        let load = try eulerLoad(e: 200000.0, i: 1e6, lEff: 3000.0)
        XCTAssertEqual(load, 219324.54224661, accuracy: 1e-5)
        let single = try eulerLoad(e: Float(200000.0), i: Float(1e6), lEff: Float(3000.0))
        XCTAssertEqual(Double(single), load, accuracy: load * 1e-5)
    }
}
