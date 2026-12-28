import Foundation
import XCTest

import RiceMathStability

private final class Collector: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Double] = []
    func add(_ value: Double) { lock.lock(); values.append(value); lock.unlock() }
    var all: [Double] { lock.lock(); defer { lock.unlock() }; return values }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let want = try eulerLoad(e: 200000.0, i: 1e6, lEff: 3000.0)
        let collector = Collector()
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            let thread = Thread {
                for _ in 0..<2000 {
                    if let value = try? eulerLoad(e: 200000.0, i: 1e6, lEff: 3000.0) {
                        collector.add(value)
                    }
                }
                group.leave()
            }
            thread.start()
        }
        group.wait()
        XCTAssertEqual(collector.all.count, 8000)
        XCTAssertTrue(collector.all.allSatisfy { $0.bitPattern == want.bitPattern })
    }
}
