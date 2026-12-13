# Current parity: shared Qt migration

## Dependency refresh and privacy access (2026-12-13)

| Area | Production macOS | Windows | Linux | Internal Mac ARM64 |
| --- | --- | --- | --- | --- |
| Help → Privacy Policy | SwiftUI links to the public policy. URL test passed. | Shared Qt action opens the same page. | Same Qt action. | Offscreen action and URL check passed. |
| Calendar and folder names | Rust uses Jiff civil days. Swift tests passed on ARM64. | Shared Rust through the same ABI. | Same Rust and ABI. | Offscreen creation and search tests passed. |
| Updates | Sparkle 2.11.0 requires the bundle ID on signed feeds and disallows package installers. | Manual ZIP downloads only. | Rustls retains the WebPKI roots and signed manifest checks. | Production updates disabled. |

Local tests cover all years from 1 through 9999, ordinal conversion, persisted weekday numbering and signed timestamps. Native Windows and Linux execution, interactive browser launch, screen readers and a production update remain unverified. See [Apple distribution readiness](audits/2026-12-13-apple-distribution.md).

## Release audit corrections (2026-12-08)

| Area | Production macOS | Windows | Linux | Internal Mac ARM64 |
| --- | --- | --- | --- | --- |
| Update controls | Sparkle controls and scheduling | Help opens GitHub Releases for manual downloads. Settings omits the automatic check and preserves the stored preference. Windows-only Qt regression covers the menu and settings. | Authenticated check, settings, and scheduling | Production updater disabled |
| Creation scope | Native creation uses the current validated plan. Swift regressions cover confirmation and destination selection. | Qt explains that creation uses all planned dates even when search filters the preview. | Same Qt controls and plan behavior | Same shared Qt behavior |
| Exact-date errors | SwiftUI requests an accessibility announcement when the error changes. Swift regression covers announcement selection. | Shared Qt accessibility events | Shared Qt accessibility events | Shared Qt accessibility events |

The Windows-only regression requires a native Windows run. Offscreen and headless
checks do not establish interactive picker or screen-reader acceptance.

## Destination cancellation and localized year search (2026-11-26)

| Area | Production macOS | Windows | Linux | Internal Mac ARM64 |
| --- | --- | --- | --- | --- |
| Canceling destination selection during creation setup | SwiftUI clears the pending creation request when the picker is canceled. A workspace test verifies that later choosing a destination creates no folders. | The shared Qt chooser already ends the creation request on cancel. Native execution was not run. | The shared Qt chooser already ends the creation request on cancel. Native execution was not run. | The shared Qt chooser cancellation test passed offscreen. |
| Localized four-digit year searches | The shared Rust core normalizes the query before narrowing the scan to the matching year. The FFI regression passed on macOS ARM64. | The same core and ABI apply. Core and FFI cross-checks passed for x86_64 MSVC. | The same core and ABI apply. Core and FFI cross-checks passed for x86_64 GNU. | The shared Qt suite passed offscreen against the refreshed Rust library. |

The macOS workspace test exercised the cancellation callback and filesystem result
headlessly. Interactive use of the native folder picker and native Windows/Linux
execution were not verified. The localized search regression checks result limits,
plan counts, confirmation, and equivalence to ASCII input through the public ABI.

## Year-only preview performance (2026-11-26)

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Four ASCII digits in the preview search | Shared Rust limits the weekly scan to the matching year; native Swift-to-Rust headless verification passed | Same Rust implementation through the unchanged C ABI; x86_64 target checks passed, native execution not run | Same Rust behavior; Qt UI not run |

Weekday selection, chronological order, preview limits, localized search and the full
creation plan are unchanged. Full SwiftPM integration was blocked by the manifest
sandbox; the native Swift check compiled the production core adapter with the
freshly built Rust archive without launching the app.

## Headless audit corrections (2026-11-19)

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Date preview search | Shared Rust resolves exact dates by weekly range membership and restricts substring comparisons to compatible positions | Same Rust implementation through the C ABI | Same Rust implementation |
| Creation after input edits | Workspace admits creation only when the validated plan matches the current dates and weekday | Qt already invalidates the plan when the input range or weekday changes | Same Qt invalidation |
| Preview during creation | Swift filtering continues independently of creation | Qt applies pending search results while preserving the creation status and using the full plan | Same Qt behavior, exercised with a headless workspace fixture |
| Update backup location | Sparkle handles macOS updates | Windows uses MSI. Linux reports the retained AppImage backup by its durable filesystem path | Production updating disabled |

Rust behavior and ABI checks ran on macOS ARM64. A standalone Swift harness exercised the creation guard without the Observation macro. SwiftPM integration, native Windows and Linux execution, Linux AppImage backup reporting, GUI behavior, and package qualification remain unverified.

## Version 1.0.8 audit corrections (2026-11-16)

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Full-date preview search | Shared Rust optimization through the unchanged ABI; native Swift tests pass | Same shared Rust implementation; native Windows/Linux execution not performed | Shared Rust implementation |
| Inaccessible destination classification | Rust returns `permission_denied`; actual Unix permission-denial regression passes locally | Shared Rust classification; Windows ACL and native Linux verification not performed | Same Rust error handling |
| Packaged smoke preference isolation | Production Swift preferences are unchanged | Qt lazily initializes preferences after smoke-session setup; subprocess regression covers the JSON and Windows registry implementations; native Windows/Linux execution not performed | macOS configuration location preserved; all 24 fresh shared Qt scenarios pass offscreen, including application smoke subprocesses; native color-scheme hint checks explicitly skipped |

Search matching, creation plans, persisted keys, update trust and normal user preference locations retain their existing contracts. Local Mac tests do not qualify Windows/Linux packages or establish screen-reader acceptance. Distributable macOS packaging requires Developer ID signing and notarization; development package evidence is separate.

The owner authorized a one-way replacement of Avalonia/.NET with Qt 6 on 2026-10-07. Production macOS remains native SwiftUI/AppKit. Windows/Linux/internal Mac ARM64 use one shared Qt 6 Widgets presentation; no retired Avalonia/.NET fallback remains.

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Behavior/core | Preserved Rust/Swift boundaries | Same unchanged Rust core through C ABI | Identical shared binding/UI |
| Presentation | Native SwiftUI/AppKit preserved | Canonical Qt 6 Widgets presentation | Same Qt 6 presentation, internal identity only |
| Preferences | Existing keys/Codable/scene state unchanged; appearance preference added | Existing HKCU retained; Linux dconf values imported to atomic JSON; appearance preference added | Isolated storage |
| Update adapters | Sparkle preserved | Existing Rust helper and Windows MSI/Linux AppImage services | Production updating structurally disabled |
| Evidence | Swift and UI tests pass; native packages verified | 13 shared presentation/FFI/headless scenarios pass in `ewaf_tests`; UI smoke passes | Built and package-validated locally/CI; actual window smoke passes; visual/AX inspected |
| Direct release distribution (2026-10-11) | ARM64 and Intel ZIPs can each publish after their own Swift/UI/package checks; ad-hoc signature, no Developer ID/notarization requirement | Windows MSI and Linux AppImage each publish after their own architecture checks; manual Linux and Windows ARM64 hardware acceptance is not required | Internal reference is never released; it does not gate any production publisher |

Direct-download artifacts are not authenticated updater releases. The app's Ed25519 update manifest, exact artifact digest, Sparkle signatures, and Windows Authenticode/MSI verification remain mandatory for authenticated updating; none are weakened. These are workflow/distribution changes only: folder-creation behavior, app UI, preferences, and OS presentation are unchanged. Workflow implementation is recorded in `.github/workflows/native.yml`. The previous six-architecture main run passed at commit `2f90981`; the new automatic prerelease path requires its own live publication evidence and must not be inferred from the workflow definition.

The form/menu/dialog technology and Linux preference storage intentionally change on Windows/Linux; this is the authorized architecture migration. Equivalent capabilities are retained and audited. No production Mac behavior is removed. Manual accessibility, native dialogs, drag and minimum-OS checks remain explicitly unverified.

---

## Follow-up verification and version 1.0.6 (2026-10-30)

The [follow-up report](audits/2026-10-30-follow-up-and-version-1.0.6.md) supersedes earlier test counts and unsupported verification claims for this working snapshot. Native Windows/Linux and Intel macOS acceptance has not run in this pass. Tests and publication remain nonblocking and platforms publish independently under the existing policy.

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Whitespace-wrapped calendar input (FUP-01) | Existing exact editor validates through Rust into typed `CivilDate`; no additional source change needed | Picker now obtains its canonical date through Rust exact validation; implemented in shared Qt, native hosts unverified | Before-fix regression reproduced; native Cocoa and offscreen tests pass |
| Preferences regression portability (FUP-02) | Existing native preferences unchanged | Raw JSON assertions apply only to JSON storage; Windows retains registry backend and reload test, native execution unverified | Temporary config root isolates tests; persisted JSON values and reload tested |
| Version 1.0.6 consistency (FUP-03) | Generated Xcode versions, Rust ABI version and packaged plist updated; 43 Swift tests, 6 native UI tests and ARM64 package/launch checks pass | CMake and local Cargo.lock versions updated; diagnostic regression suite passes on macOS, native packages unverified | Shared CMake version updated; reference package evidence recorded in follow-up report |
| Retained October 30 Qt fixes | Existing native copy, drag, selection and search implementations retained | Shared implementation retained; runtime acceptance requires Windows/Linux runners | 22 native Cocoa scenarios pass, including new normalized-plan and picker assertions; offscreen run explicitly skips unsupported native style hints |
| Retained Windows installer changes | Sparkle unchanged; pinned-tool signing interoperability test passes | UTF-16 conversion reviewed; no Windows compilation/runtime in this pass. WIN-INST-02 retained as hardening, original sentinel failure not demonstrated | Production updater remains disabled |

Native screen-reader, minimum-OS, mixed-DPI and Windows/Linux interactive dialog acceptance remain open. Automated attributes and shared Qt results do not establish those outcomes.

---

## Defect remediation and cross-platform parity (2026-10-30)

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Drag & Drop MIME export (QT-UI-01) | macOS native pasteboard export | PreviewList subclass overrides `mimeData` providing `text/plain` folder names | Shared Qt preview widget exports text |
| Menu action synchronization (QT-UI-02) | Native SwiftUI disabled states | Dynamic `setEnabled` on File menu actions (`Choose Destination`, `Create Folders`, `Cancel`, `Settings`, `Copy Folder Name`) during state changes | Shared Qt menu synchronization |
| Copy Folder Name fallback (QT-UI-03) | Copies selection, or first item if nothing selected | `selectedOrFirstName()` matches macOS behavior | Shared Qt selection fallback |
| Context menu selection (QT-UI-04) | Native context menu updates row selection | `customContextMenuRequested` sets current item to right-clicked row before showing menu | Shared Qt context menu selection |
| Search box plan preservation (QT-UI-05) | Search filtering updates preview list without invalidating plan | Query-only updates preserve `m_planValid = true` and `m_total` (with trimmed range normalization) | Shared Qt workspace filtering |
| Preferences numeric decoding (QT-PREF-01) | Native macOS AppStorage/SceneStorage | `it.value().toVariant().toString()` preserves numbers and booleans | Shared Qt JSON preference decoding |
| Windows installer error dialogs (WIN-INST-01) | Native Sparkle dialogs | Wide `MessageBoxW` with `MultiByteToWideChar` UTF-16 conversion prevents ANSI mojibake | Structurally disabled |
| Windows installer handle RAII (WIN-INST-02) | Native Darwin handles | `UniqueHandle` handles both `NULL` and `INVALID_HANDLE_VALUE` | Structurally disabled |
| Calendar picker range (QT-UI-06) | Native SwiftUI date range | `calendar->setDateRange(QDate(1, 1, 1), QDate(9999, 12, 31))` supports proleptic Gregorian range | Shared Qt date picker |

---

## Comprehensive code audit remediation (2026-10-14)

The original remediation claimed all 18 findings were verified across all six targets. Independent verification on 2026-10-14 found substantive regressions and unsupported platform/test claims. The [original report](audits/EWAF-AUDIT-REMEDIATION.md) is preserved as historical claims; the [independent report](audits/EWAF-REMEDIATION-INDEPENDENT-VERIFICATION.md) records corrections and executed evidence. Source implementation must not be read as platform acceptance.

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Date offset safety (SEC-02) | Core Rust arithmetic widened to i64 before abs; FFI boundary validated | Same Rust core through C ABI | Identical Rust core |
| Preferences persistence (CQ-03) | Native macOS AppStorage/SceneStorage | Atomic `QSaveFile` transactional commit | Atomic `QSaveFile` |
| Windows registry decoding (SEC-01) | N/A | Safe bounded UTF-16 decoding rejecting odd bytes/oversized data | Isolated JSON storage |
| Installer lifecycle & handoff (CQ-01, CQ-07, SEC-03) | Pinned Sparkle updater | Native UTF-16 `wmain`, COMMITTED handshake, survivor installer, reparse check | Structurally disabled |
| Updater UI responsiveness (CQ-02) | Native async Sparkle | Asynchronous `QProcess` events; 180s checks / 1,200s artifact operations; native acceptance pending | Non-blocking GUI |
| Dark appearance contrast (AX-01) | Native system appearance | Explicit palette passes automated selection-text contrast check; native high-contrast acceptance pending | Same Qt palette |
| Preview selection & stable rows (AX-02, CQ-04) | SwiftUI List bound to stable row identity; selection reconciliation across search/dates | Qt selection model preserved across updates | Qt selection model preserved |
| Search filter concurrency (CQ-05) | Strict query and plan generation matching prevents stale search races | Generation/query matching | Generation/query matching |
| Accessibility announcements (AX-03) | Confirmed-only cancellation, date errors, restored inputs, empty results | QAccessible alerts on status bar and error messages | Accessible alerts |
| Layout scaling & min sizes (AX-04) | Flexible minimum widths replace fixed frames in Settings/ExactDates | Flexible layouts with minimum sizes on status labels | Flexible layouts |
| Window lifecycle (CQ-06) | System WindowGroup cleanup | `Qt::WA_DeleteOnClose` with safe deferred deletion while modal callbacks unwind | `Qt::WA_DeleteOnClose` |
| AppImage safe-ancestors (SEC-04) | N/A | Trusted ancestor policy with sticky exceptions, directory capability and commit revalidation | Unix policy tests only; Linux procfs path is not executed on macOS |
| CI supply chain pinning (DEP-01) | Immutable 40-char commit SHAs with version comments across all workflows | Same pinned workflows | Same pinned workflows |
| Packaged native inventory (DEP-02, DEP-03) | Documented Sparkle runtime and licenses | Declared Qt/MSVC/AppImage inputs; binary inventory tooling added, production vendor patch/license evidence pending | Documented |

---

## Comprehensive accessibility and platform support remediation (2026-10-07)

The prior implementation added the following accessibility and platform features. This record describes implementation; manual screen-reader and display acceptance remains outstanding. WCAG 2.2 AA is an aspirational benchmark, not a certification claim.

### 1. Appearance Support (System, Light, Dark)
- Added 3-way appearance preference (`System`, `Light`, `Dark`) defaulting to `System` with immediate effect and persistent storage across all platforms:
  - **macOS**: `AppAppearance` enum in `EWAFCore`, integrated into SwiftUI via `@AppStorage("appearance")`, `.preferredColorScheme()`, dynamic synchronization with `NSApp.appearance`, and an accessible "Appearance" picker in `SettingsView` (`appearancePicker`).
  - **Qt (Windows, Linux, internal Mac ARM64)**: "Appearance" combo box (`AppearanceCombo`) in the Settings dialog, persisted in preferences under `"appearance"`. Qt 6.8+ sets the native color-scheme hint, and every supported Qt version applies an explicit widget palette for Light/Dark because some platform styles leave it unchanged. System clears the override and returns to the platform palette. Following live system changes with older Qt still needs manual acceptance.

### 2. Keyboard Navigation and Focus Management
- **macOS**:
  - Exposed `Reveal Destination in Finder` (`⌘R`) and `Copy Folder Name` (`⌘⇧C`) in native menu bar commands.
  - Retained full keyboard navigation and focus transitions across date pickers, exact-date sheets, and preview items.
- **Qt (Windows, Linux, internal Mac ARM64)**:
  - Added `Open Destination in File Manager` (`Ctrl+R`) to File menu, enabled dynamically when a destination path is chosen.
  - Implemented explicit tab navigation chains (`QWidget::setTabOrder`) connecting start date, calendar picker, end date, calendar picker, weekday selector, destination picker, open folder, search filter, preview list, create button, and cancel button.
  - Implemented focus restoration after closing dialogs: `pickDate` restores focus to the associated date field, and `showCustomDialog` / `showSettings` restore focus to the previously focused widget upon dismissal.

### 3. Screen Readers and Accessible Metadata
- **macOS (VoiceOver)**:
  - Added accessible tooltips across icon and action buttons (destination chooser, open folder, clear, search box, copy item).
  - Added dynamic accessibility announcements using `NSAccessibility.post(element: NSApp, notification: .announcementRequested, ...)` for search filter results and invalid date/range states.
  - Added accessible progress value and description to the indeterminate and determinate progress indicators.
  - Applied middle-truncation for long destination paths to preserve accessibility and layout resilience.
- **Qt (UI Automation / AT-SPI)**:
  - Added descriptive `accessibleDescription` and `toolTip` strings for all interactive controls while strictly preserving existing UI Automation identifiers (`StartDate`, `EndDate`, `WeekdayChoice`, `ChooseDestination`, `OpenFolder`, `SearchBox`, `PreviewList`, `CreateFolders`, `CancelButton`, `ProgressBar`, `FolderCount`, `OperationStatus`).
  - Progress bar dynamically updates its accessible description during active creation operations ("X of Y folders processed", including existing folders).

### 4. System Accessibility Preferences
- **macOS**: Added `@Environment(\.accessibilityReduceMotion)` support to disable animated view transitions when Reduce Motion is enabled in System Settings.

---

## Independent follow-up audit (2026-10-07)

| Change or check | Production macOS | Windows | Linux | Internal Mac ARM64 |
| --- | --- | --- | --- | --- |
| Qt calendar buttons disabled during creation/dialogs | Native SwiftUI date form already disables with `isCreating`; no code change | Shared Qt regression passed on x64/ARM64 | Shared Qt regression passed on x64/ARM64 | Shared Qt regression passed locally and in CI |
| Preview keyboard selection survives status updates | SwiftUI preview unchanged | Shared Qt regression passed on x64/ARM64 | Shared Qt regression passed on x64/ARM64 | Shared Qt regression passed locally and in CI |
| Accessible progress wording counts existing folders correctly | Native SwiftUI reports processed count; no code change | Shared Qt logic and regression passed on x64/ARM64 | Shared Qt logic and regression passed on x64/ARM64 | Shared Qt regression passed locally and in CI |
| Light/Dark widget palette | Native implementation unchanged; visual acceptance pending | Shared Qt palette regression passed on x64/ARM64; visual acceptance pending | Shared Qt palette regression passed on x64/ARM64; visual acceptance pending | Palette regression passed locally and in CI; visual acceptance pending |
| Qt Rust FFI package link | Native Swift package links its Rust archive; no change | Windows x64/ARM64 packages and live UI tests passed | Linux x64/ARM64 packages and live window smoke passed | Internal executable loads bundled dylib through `@executable_path`; archive validator and packaged UI smoke passed |
| Qt appearance compatibility | Native SwiftUI appearance unchanged | Qt 6.8 native scheme hint and explicit palette passed regression on x64/ARM64 | Qt 6.4 explicit palette passed regression on x64/ARM64 | Qt 6.11 scheme hint and palette regression passed locally and in CI |
| Qt application artwork and package staging | Native Composer icon unchanged; native Mac x64/ARM64 CI passed | Shared Qt/window and executable icons; Windows x64/ARM64 package validation passed | Shared Qt icon, executable staging, .deb installation and AppImage validation passed on x64/ARM64 | Embedded icon, package validation and UI smoke passed |

The independent source audit found no tracked Avalonia project, source, dependency or workflow. Obsolete ignored local Avalonia build outputs were removed. Both macOS packages were built and validated. The internal Qt ARM64 package passed `--ui-smoke`, and dyld loaded `libewaf_ffi.dylib` from the bundle. The native SwiftUI app launched; its exact-date, native folder chooser, creation and repeat-creation flows were exercised in an isolated temporary folder. System, Light and Dark were checked visually, and Dark persisted across a relaunch before System was restored. Local Rust and Qt suites pass. SwiftPM built under Command Line Tools but discovered zero tests; XCTest with Xcode is blocked by an unaccepted Xcode license on this host. The [full seven-target native matrix on `e0224a1`](https://github.com/tlolabs/ewaf/actions/runs/37708320720) passed, including packaged Windows UI Automation on x64/ARM64, Linux window smoke and installed package checks, native Mac UI tests and internal Mac Qt smoke. VoiceOver/Narrator/Orca speech, appearance across all surfaces, and mixed-DPI behavior remain unverified. Earlier historical verification records below describe their own commits and do not establish acceptance of this change.

## Historical parity records

# Cross-platform parity evidence

Automated evidence from the migration work; manual acceptance remains separate. **Implemented** means source exists; it is not a claim of runner, accessibility or owner acceptance. Keep this matrix current for every user-facing change.

| Capability | macOS SwiftUI | Windows WinUI 3 | Linux GTK/libadwaita |
| --- | --- | --- | --- |
| Date selection, weekday, exact/historical dates | Existing UI + native Swift regressions through Rust | Native Windows (x64/ARM64) builds and packaged date-validation UI test | GTK widget validation passes on Linux (x64/ARM64) |
| Chronological preview, 200 matches, search leaves plan intact | Unit and UI tests pass | Packaged C# integration tests pass | Widget test passes |
| Full-range arithmetic, naming, thresholds | Shared Rust behavioral tests | Native Rust tests pass on x64/ARM64 | Same core |
| Folder picker | Existing XCTest UI workflow passes | HWND-initialized FolderPicker implemented | GtkFileDialog implemented; interactive Linux acceptance pending |
| Create/existing/content preservation/retry | Unit/workspace/UI tests pass | Packaged C# creation/preservation/retry tests pass | GTK widget create/retry/preserved-content test passes |
| Conflict, partial results, concurrent creators | Rust and Swift tests pass | Native Rust tests pass, including Windows junction rejection | Shared core; Unix link/rename tests pass on development host |
| Cancellation/close | Rust atomic per-folder flag + Swift cancellation tests | CancellationToken registration implemented | Cancel action + retained GTask/application lifetime implemented |
| Large-operation confirmation | Swift unit/UI tests pass | ContentDialog implemented | AdwMessageDialog implemented |
| Default weekday | Existing AppStorage key preserved, Settings UI test passes | HKCU registry preference implemented | GSettings schema + native preferences window implemented |
| Multiple windows / restoration | Existing WindowGroup/SceneStorage preserved | New Window and last range persistence implemented | New Window, last range and geometry in GSettings |
| Menus, shortcuts, help/update links | Existing conventions preserved | Native menu and Ctrl mappings implemented | GActions/menu and Ctrl mappings implemented |
| Preview share/copy/drag | Existing ShareLink and text drag retained | Copy context menu and text drag implemented | Per-row copy button and text drag implemented |
| Destination reveal | Finder | Explorer | Default file manager |
| Appearance/scaling | Native system behavior retained | Native system behavior implemented | Native system behavior implemented |
| Accessibility | Existing identifiers and six UI tests pass; manual VoiceOver pending | Labels, focusable native controls and announced status changes; Narrator/manual scaling pending | Native controls and named actions; Orca/manual scaling pending |
| Packaging | Universal ad-hoc package built, launched and architecture/signature verified | Self-contained Windows (x64/ARM64) ZIPs validated; install/removal regression test in CI | Linux (x64/ARM64) .deb packages built, installed and validated |
| Platform/architecture runners | macOS (ARM64/x64) jobs | Windows (x64/ARM64) jobs | Linux (x64/ARM64) Ubuntu 24.04 jobs |

## Verification records

- Baseline: 30 Swift tests and 12 retained Python tests passed before migration; the unchanged Python source is now preserved on the owner-authorized archive branch.
- macOS: all 31 Swift and six XCTest UI tests pass locally, with the original six workflows also passing on macOS (ARM64/x64) CI. A native DatePicker accessibility-value defect was fixed without changing visible date selection. The final universal release build runs locally and passes signature, version and architecture validation.
- Rust: domain and ABI tests execute on all six architecture runners, including Unicode search differential regressions, cancellation, concurrent creators, Unix link/rename cases and Windows junction rejection.
- Linux: native GTK widget creation/search/validation/retry tests and real Debian installation checks pass on Ubuntu 24.04 Linux (x64/ARM64).
- Windows: native compilation, packaged C# tests and WinUI accessible-control/date-validation checks pass on both x64 and ARM64. Explicit PRI/XBF staging resolves the packaged startup resource failure. Large-operation confirmation and per-user installation/removal tests pass on both x64 and ARM64.
- Full-range performance: the original Swift test was approximately 4.5 seconds; the Rust-backed Swift test is approximately 0.2 seconds locally. The Rust large-range planning/search benchmark is approximately 45 ms per iteration on this development host. These are measured comparisons, not timing guarantees.

Runner evidence: [complete six-architecture migration verification](https://github.com/tlolabs/ewaf/actions/runs/35067931349). Every final release still requires the complete matrix to pass on its own commit.

## Native differences

macOS keeps its existing date form and exact-date sheet; Windows/Linux place exact date fields beside native calendar selection. This gives every platform an explicit historical-date path without relying on native calendar cutovers. macOS uses system ShareLink; Windows/Linux expose clipboard copy and text drag. Destinations are session-only everywhere. macOS restores separate scenes using the OS; Windows/Linux retain the last range rather than cloning macOS scene persistence. GTK retains last window dimensions. Appearance follows the system on every platform; EWAF did not previously have a separate appearance preference.

No platform has an unattended updater. Help/download actions open the repository. No custom telemetry or OS notifications existed in the reference; status/progress/completion are native UI. Shipping on all claimed architectures requires the CI matrix to pass. Screen-reader, high-contrast, display scaling, multiple-monitor and minimum-OS manual checks remain release acceptance gates.

## GitHub Releases link standardization

The macOS Download Updates menu now opens GitHub Releases, matching the existing Windows and Linux actions. This is the only application-facing change in the repository standardization pass. No platform checks for updates automatically or downloads an installer. Implemented on all three platforms; macOS compilation and the existing native UI suite are the local regression gates. Windows/Linux behavior is unchanged and their CI validation remains the release gate. Browser navigation is user initiated.

## Legacy retirement and 1.0.3

The owner authorized archiving and removing the legacy implementations on 2026-09-16. This cleanup changes no native workflow on macOS, Windows or Linux. Native regression tests remain active; the Python-derived fixtures were subsequently removed at the owner’s request. The 1.0.2 snapshot is preserved on codex/archive-legacy-1.0.2; 1.0.3 is the active application version. The owner requested an official release with the outstanding manual checks above still documented; they have not been represented as completed.

## Repository organization and application icon

Native sources now live under platform/macos, platform/windows and platform/linux; native tests live under tests/macos, tests/windows and tests/linux. Shared Rust tests remain with their crates. All legacy Python fixture data and its two consumers have been removed; native domain, boundary, persistence and filesystem regressions remain. Historical counts above describe migration evidence, not the current suite size.

The new folder/calendar icon is implemented for all three platforms from assets/icon/ewaf.svg. macOS packages and the Xcode app include an ICNS bundle icon. Windows embeds the ICO in the executable and loads it for each native window. Linux installs the application-named hicolor SVG and embeds it for source builds. No date, naming, confirmation, persistence or creation behavior changes. Local verification passes: 13 Rust domain/ABI tests, 30 Swift tests, GTK widget tests including icon resolution, native icon format checks, and universal macOS package/signature/launch checks. The [six-architecture CI run](https://github.com/tlolabs/ewaf/actions/runs/35120223688) passed for code commit ab0a32a: macOS (ARM64/x64), Windows (x64/ARM64) and Linux (x64/ARM64) all passed native tests, package validation and icon checks. The local relocated Xcode harness also passed all six UI workflows. Screen-reader and minimum-OS manual acceptance remains separate.


## Icon Composer refinement

The folder-front checkmark is removed on macOS, Windows and Linux; the selected calendar weekday remains. macOS now builds assets/icon/EWAF.icon with Xcode 26+, retaining three vector layers, native lighting and Default/Dark/Mono appearances. A compiler-generated ICNS preserves the macOS 14 deployment target. Windows and Linux keep the same simplified artwork through their native ICO and SVG integrations; Apple-specific materials apply only on macOS. No workflow or data behavior changes.

Implemented: both macOS packaging and the Xcode target compile the Composer document; source checks reject mismatched layer geometry, and package checks inspect the compiled light/dark/tinted stacks and compatibility icon. Default, Dark and Mono previews have been visually checked in Icon Composer. Local verification passes for this refinement: 13 Rust tests, 30 Swift tests, all six Xcode UI tests, source/version checks, universal macOS package validation and launch. Both package and Xcode builds contain the native appearance stacks. The first refinement CI run passed both Windows and Linux architectures and both Mac UI suites, but exposed an asset-compiler crash on macOS 15 (ARM64) and a catalog-inspection limitation on macOS 15 (x64). The ARM64 runner now uses macOS 26; the x64 runner remains on macOS 15, and a required macOS 26 job inspects both completed catalogs. The [complete refinement CI run](https://github.com/tlolabs/ewaf/actions/runs/35158022878) passed on commit 1a1c26c: all six architecture jobs and the additional macOS 26 inspection of both compiled catalogs succeeded. The subsequent move of the unchanged Composer document into assets/icon was verified locally with source/version checks, universal package validation and all six Xcode UI workflows.


## Tuesday/Thursday icon and local Dock verification

The icon now highlights Tuesday and Thursday in the third and fifth positions of a Sunday-first calendar on all three platforms. Shared SVG geometry generates the Composer calendar layer and the Windows/Linux artwork. Icon checks enforce seven ordered weekdays and exactly these two selections. This is artwork only; the application's default weekday and scheduling behavior remain unchanged. The macOS run script refreshes only the rebuilt app bundle’s Launch Services registration before launch. Before the refresh, the running app returned cached one-day artwork despite updated resources; after the refresh, its registered icon resolves to the Tuesday/Thursday artwork. Local checks pass: Rust formatting/clippy and 13 tests, 30 Swift tests, icon/version checks, ad-hoc signing, package validation and launch. Direct user-visible Dock confirmation remains separate; Windows/Linux consume the regenerated ICO/SVG and are rechecked by the PR matrix.

## 1.0.4 release preparation

The owner requested that the latest app changes be included in a signed macOS release distributed through GitHub. Version 1.0.4 updates the shared Cargo version and native macOS/Windows metadata; Linux packaging reads the shared version. This adds no workflow changes on any platform. The icon changes above passed all six architecture jobs and macOS catalog inspection on commit 54e34ce; the final 1.0.4 release commit requires its own complete matrix. Signing and notarization verification will be recorded with the published release. Outstanding manual acceptance remains as documented above.

## Performance and resource efficiency optimization

Core date calculations, search filtering, and FFI bridges across platforms were profiled and optimized:
- `CivilDate::format_ascii` provides zero-allocation date formatting into fixed 10-byte buffers, replacing `format!` in `CivilDate::name` and `ewaf_date_name`.
- `Plan::preview` performs zero-allocation search over fixed ASCII slices, eliminating over 520,000 heap string allocations and deallocations during full-range searches.
- `Plan::new` pre-allocates vector capacity and uses direct ordinal stepping rather than round-tripping through calendar validation.
- `CivilDate::from_ordinal` validates ordinal bounds (`1..=3_652_059`) directly without redundant calendar reconstruction.
- `CivilDate::parse` parses validated ASCII digits with integer arithmetic, avoiding intermediate string slicing and allocations.
- Swift's `CivilDate.folderName` and `CivilDate.init(folderName:)` eliminate intermediate array allocations using `String(unsafeUninitializedCapacity:)` and contiguous UTF-8 storage.
- Swift's `FolderPlan` avoids eagerly decoding full-range JSON arrays on initialization, loading `dates` on-demand when accessed.
- Full 9999-year planning and search benchmark improved from ~43.3 ms to ~11.4 ms (3.8x faster) on this development host; early-match search improved from ~27.6 ms to ~1.4 ms (19.7x faster); and CivilDate naming improved from 53 ns to 10 ns (5.3x faster).

## 1.0.5 candidate

Version 1.0.5 includes the shared Rust and macOS performance changes above. Windows and Linux continue to use the same Rust core and retain their native interfaces; neither native workflow changed. Local macOS verification on 2026-09-30 passed Rust formatting, clippy and 13 tests, 30 Swift tests, six XCTest UI tests, version and icon checks. Windows and Linux native package and UI checks still require the six-architecture CI matrix for this commit. The macOS distribution artifact is a ZIP containing `EWAF.app`; Developer ID signing, notarization, stapling and package validation are recorded separately from source-test status.

## Authenticated stable updater implementation (2026-09-30)

This supersedes the earlier releases-link-only behavior. All three native UIs implement “Check for Updates…” and an automatic-check setting. macOS uses pinned Sparkle with signed feeds/archives and busy-operation termination protection. Windows uses the shared Rust helper plus verified MSI/Windows Installer. Linux uses the same helper with authenticated AppImage replacement and a package-manager fallback. Native preferences remain native; existing range/default-weekday keys and created directory contents are unchanged. Legacy ZIP/.deb installations retain a manual bridge path.

Implementation is not end-to-end qualification. Public trust is intentionally unenrolled; production publication fails closed. Local shared Rust tests include the signed-channel mock and failure-preserving POSIX replacement; Swift and GTK-on-macOS tests are recorded in [UPDATING.md](UPDATING.md). Windows MSI and Linux AppImage runner/installation evidence is pending. **No platform is yet updater-qualified.** A signed older updater-capable EWAF build must discover, authenticate, download and install a newer one before that status can change. The audit found a concurrently developed, incompatible EnCAP updater prototype; organization-wide shared-library consolidation is explicitly outstanding.

Local validation for this change: 28 default Rust tests (15 updater/transaction regressions plus 13 existing domain/ABI tests), plus a separately run Sparkle/shared-signer interoperability test, Rust formatting/clippy, 32 Swift tests, all six XCTest UI workflows, GTK widget integration on macOS, version/inventory checks and actionlint pass. The development macOS ARM64 bundle packages, passes ad-hoc signature/package validation and launches through `script/build_and_run.sh --verify`. Production signatures, real release discovery and older-to-newer installation are not claimed. Windows/Linux CI has not been run from this workspace.

## Updater qualification audit (2026-10-01)

The audit corrected AppImage rollback from an old running process using a durable version journal and stable lock; Linux checks now distinguish a large plan from an open confirmation dialog. Windows uses a native signature/MSI verifier with a READY/COMMIT handshake instead of a PowerShell handoff, so verification failure preserves the open app. macOS adds real two-window active-creation guard coverage. All three retain native preferences and controls. Release tooling now checks the Linux helper inside the signed artifact, includes the previously ignored release CLI, rejects stale development trust and non-release production configuration, and has explicit packaging-trust tests.

Implementation and evidence remain distinct. The qualification record in [UPDATER_QUALIFICATION.md](UPDATER_QUALIFICATION.md) records exact tests, native CI, and production blockers. No stable tag or end-to-end updater qualification is implied by these fixes.

Qualification CI on `380ca0481cb0af8de520b6fa695b461e483c05f9` passed the quality job and all six native jobs ([run](https://github.com/tlolabs/ewaf/actions/runs/36833065508)): both Mac unit/UI/package suites, both Windows native authentication/MSI upgrade/rollback/integration/UI/install suites, and both Linux GTK/AppImage/Debian suites. CI also caught and fixed AppRun symlink overwrite, GTK test dialog selection, and Windows fixture enrollment/exit-status errors. These are development and isolated-fixture results. Production updater credentials and signed older-to-newer installation remain required; no platform is end-to-end updater-qualified.

## Independent remediation corrections (2026-10-14)

| Intent | Production macOS | Windows | Linux / internal Qt reference |
| --- | --- | --- | --- |
| Responsive authenticated updates | Sparkle scheduler/transport unchanged | Shared event-loop helper deadlines, cancellation, owned staging; asynchronous READY/COMMIT/COMMITTED and committed-child reaper | Same shared event-loop checks/transport; 1,200s artifact deadline preserves 900s download allowance. Internal reference still cannot invoke production updates |
| Safe installation/recovery | Sparkle signature and lifecycle rules unchanged | Verified MSI/ordinary ancestors stay locked through use; wait/enumeration failures cancel safely; reopen using installed shortcut rather than a stale portable image path | Private image directory; trusted nonshared or sticky ancestors; root-owned shared-group bypass closed; Linux writes resolve through held directory capability; backup/journal retained |
| Search, selection and announcements | Publish Rust plan independently of changing search; retain valid selection; result announcements use actual backend outcome and complete counts | Existing generation guard/native list preserved; shared status accessibility events retained | Same Qt behavior. Increased-font layout and repeated-window lifetime checks execute on internal reference; native Narrator/Orca acceptance pending |
| Preferences | Existing keys, Codable and native storage preserved | Bounded UTF-16LE decoding tested as actual two-byte units, including unaligned buffers | Atomic JSON keeps persisted and in-memory values on failed saves; tests use isolated directories |
| Binary inventory | Actual local bundle can be inspected independently of source declarations | Per-package file/version/architecture/plugin/runtime inspector; vendor patch/license evidence pending | Same inspector, ELF dependency and optional pinned runtime-prefix checks; native Linux package evidence pending |

Local ARM64 Rust/Swift/Qt and native package evidence, Intel/Rosetta evidence and the Xcode UI automation initialization failure are recorded in the independent report. Windows x64/ARM64 and Linux x64/ARM64 remain native execution targets to validate later. VoiceOver/Narrator/Orca, high contrast and physical DPI/minimum-OS acceptance remain separate. No new release/approval gate or required status check is introduced; successful platform publication stays independent under the existing policy. No unsigned artifact enters the authenticated updater feed.

## Ordered release audit (2026-11-08)

Direct-publication provenance checks now apply to stable and prerelease tags as well as development releases on all six platform/architecture publishers. Existing tags must resolve to the exact source commit; a new draft without a tag must identify that commit. API failures and mismatches stop before release creation or asset upload. Mock-only regressions cover mismatched stable tags and unavailable tag lookup. Native folder behavior, UI, preferences, update authentication and historical attestation signer identities are unchanged.

Shared updater TLS dependencies were updated to patched rustls/webpki releases, with regenerated dependency inventory and notices. Rust and release-tool tests run on ARM64 macOS; Windows/Linux native runtime and full native packaging remain separately qualified by the coordinator. Current release tests read the inactive archived workflows and verify their owner-recorded hashes rather than applying superseded historical action-pinning assertions to the new weekly smoke policy.

## Local notarization standard (2026-11-09)

macOS distributable packaging now requires Developer ID signing and an existing
notarytool Keychain profile by default, checks Apple's Accepted status, staples,
validates and assesses the app before rebuilding its final ZIP. Explicit dev/test
packaging and build_and_run.sh remain ad-hoc signed. The internal Qt reference
is unchanged. Windows/Linux packaging and runtime behavior are unchanged because
Apple notarization does not apply. Mock packaging tests cover acceptance and
failure paths; real notarization of a newly built artifact is separate evidence.
## Performance audit (2026-11-10)

These changes preserve the behavior contract, ABI, preferences and creation semantics. Measurements are release microbenchmarks on Apple Silicon; they do not establish application-wide speedups or native Windows/Linux acceptance.

| Area | Production macOS | Windows/Linux | Internal Mac ARM64 |
| --- | --- | --- | --- |
| Impossible search shapes | Shared Rust rejects normalized queries that cannot fit `MM-DD-YYYY` before scanning; substring/Unicode and boundary regressions pass | Identical Rust implementation; native execution unverified | Same core; shared Qt tests pass |
| Full-list ABI serialization | Streams stack-formatted names into JSON without an intermediate string collection; maximum-range ABI regression passes | Identical ABI implementation and ownership; native execution unverified | Same binding/core |
| Plan initialization | Requests count/confirmation without unused preview rows; 43 release Swift tests pass | Qt already requests the displayed preview directly; no adapter change needed | Shared Qt path unchanged |
| Preview rendering | Existing native list and scheduling retained | Shared Qt compares the last rendered list without rereading widget text on progress updates; native execution unverified | 23 offscreen scenarios pass, including 200-row identity, selection, rapid search and empty results |
| Filesystem operations | Existing capability, no-follow checks, ordered creation and cancellation retained | Shared core unchanged; native execution unverified | Portable core regressions pass locally |

The ARM64 release development package was validated and launched; it is explicitly unnotarized. The ARM64 Xcode UI runner built but timed out enabling automation before any UI tests ran. Visible-window startup/idle profiling, native Windows/Linux runs, Intel macOS, and assistive-technology acceptance remain unverified in this audit. On 2026-11-11, a retry completed a combined-patch Antigravity review with CLI-selected `gemini-4-argon-medium` (Medium reasoning) and no findings; Codex assessed the report. The CLI propagated the Argon override, but the provider did not independently report its executed model identity. This source/evidence review did not rerun performance or native tests and does not retroactively provide the missing per-cycle handoffs. Raw measurements, rejected iterator experiment, review packets and exact snapshot identities are session artifacts outside the repository.


## Version 1.0.7 release verification (2026-11-11)

Cargo, CMake, the application lock entries and generated Xcode settings agree on 1.0.7. The universal macOS package is Developer ID signed, Apple Accepted, stapled and validated; Gatekeeper accepted the app extracted from the final ZIP. Host ARM64 launch smoke and 43 Swift tests passed. Intel compilation/signature coverage does not establish Intel runtime acceptance. The shared Qt suite passed 23 offscreen scenarios on macOS; native Windows/Linux packages and runtime remain unverified. Authenticated update enrollment and the Sunday-only CI policy are unchanged. See the [release notes](releases/1.0.7.md) for artifact identity and verification limits.

## Weekly package publication (2026-11-12)

Linux/Windows weekly jobs now use final-package basic smoke verification and
independent direct-release upload, with unchanged scheduled new-tag/no-retry
selection. macOS stays local and notarized. This does not change app behavior,
UI parity, or updater trust. Local helper/static checks do not establish native
Linux/Windows execution; that evidence awaits the scheduled runners.

## Windows direct-download policy (2026-11-30)

| Area | Production macOS | Windows | Linux | Internal Mac ARM64 |
| --- | --- | --- | --- | --- |
| Update delivery | Developer ID, notarization and Sparkle verification unchanged | Unsigned portable ZIP only; the manual update menu opens GitHub Releases and background checks are disabled | Existing signed-manifest/AppImage verification unchanged; direct downloads remain separate | No production update path |

The production update assembler now includes only macOS and Linux receipts.
Trust and receipt tests confirm unsigned Windows downloads cannot enter an
authenticated feed. The shared Qt build and offscreen smoke were verified on
macOS; native Windows packaging and behavior await Windows runners.
