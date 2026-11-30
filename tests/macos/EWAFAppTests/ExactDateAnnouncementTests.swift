import XCTest
import EWAFCore
@testable import EWAF

@MainActor
final class ExactDateAnnouncementTests: XCTestCase {
    func testExactDatesAnnounceValidationFailureWithoutChangingRange() throws {
        let workspace = FolderWorkspace(defaultWeekday: 4)
        workspace.start = try CivilDate(folderName: "09-03-2026")
        workspace.end = try CivilDate(folderName: "09-17-2026")
        var announcements: [String] = []
        workspace.announcementObserver = { announcements.append($0) }

        let message = try XCTUnwrap(workspace.applyExactDates(start: "02-30-2026", end: "03-02-2026"))
        XCTAssertFalse(message.isEmpty)
        XCTAssertEqual(announcements, [message])
        XCTAssertEqual(workspace.start.folderName, "09-03-2026")
        XCTAssertEqual(workspace.end.folderName, "09-17-2026")

        XCTAssertNil(workspace.applyExactDates(start: "03-01-2026", end: "03-02-2026"))
        XCTAssertEqual(workspace.start.folderName, "03-01-2026")
        XCTAssertEqual(workspace.end.folderName, "03-02-2026")
        XCTAssertEqual(announcements, [message])
    }
}
