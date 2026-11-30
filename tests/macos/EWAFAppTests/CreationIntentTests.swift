import Foundation
import XCTest
import EWAFCore
@testable import EWAF

@MainActor
final class CreationIntentTests: XCTestCase {
    func testDelayedPickerDoesNotApplyNewDatePlanWithoutARequest() async throws {
        let value = FolderWorkspace(defaultWeekday: Weekday.thursday.rawValue)
        value.start = try CivilDate(folderName: "09-03-2026")
        value.end = try CivilDate(folderName: "09-17-2026")
        await value.refresh()
        value.requestCreation()
        XCTAssertTrue(value.showImporter)

        value.end = try CivilDate(folderName: "09-24-2026")
        await value.refresh()
        XCTAssertEqual(value.plan?.count, 4)
        let temp = try createTemp()
        defer { try? FileManager.default.removeItem(at: temp) }
        value.selectedDestination(.success([temp]))
        let clock = ContinuousClock()
        let deadline = clock.now + .seconds(3)
        while value.isCreating, clock.now < deadline {
            try await clock.sleep(for: .milliseconds(5))
        }
        XCTAssertFalse(value.isCreating)
        XCTAssertEqual(value.destination, temp)
        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: temp.path), [])
    }

    func testConfirmationIsExactlyForTheDisplayedPlan() async throws {
        let value = FolderWorkspace(defaultWeekday: Weekday.thursday.rawValue)
        value.start = try CivilDate(folderName: "01-01-2020")
        value.end = try CivilDate(folderName: "12-31-2030")
        await value.refresh()
        value.requestCreation()
        let approvedCount = try XCTUnwrap(value.plan?.count)
        XCTAssertTrue(value.showConfirmation)
        XCTAssertEqual(value.confirmationCount, approvedCount)

        value.end = try CivilDate(folderName: "12-31-2031")
        await value.refresh()
        XCTAssertNotEqual(value.plan?.count, approvedCount)
        XCTAssertEqual(value.confirmationCount, approvedCount)
        value.showConfirmation = false
        value.confirmCreation()
        XCTAssertFalse(value.showImporter)
        XCTAssertFalse(value.isCreating)

        value.requestCreation()
        value.showConfirmation = false
        value.confirmCreation()
        XCTAssertTrue(value.showImporter)
        XCTAssertFalse(value.isCreating)
    }

    private func createTemp() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: false)
        return url
    }
}
