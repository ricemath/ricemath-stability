import XCTest

final class PageTests: XCTestCase {
    func testPageHasNoPreparationLine() throws {
        let page = try readRepositoryFile("swift/README.md")
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"))
        XCTAssertTrue(page.contains("## Release notes"))
    }
}
