# Changelog

All notable changes to EWAF will be recorded here. Entries follow [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/). Existing Git history and GitHub Releases remain the record for earlier versions.

## [Unreleased]

## [1.0.11] - 2026-12-13

### Changed

- Refresh Rust, Sparkle, Windows Qt, CI actions and AppImage build inputs. Replace unmaintained Chrono with Jiff civil dates and a dedicated RFC 3339 parser for update manifests.
- Bind signed Sparkle feeds to the app identifier and disable package-based updates.
- Add a Privacy Policy link to Help on macOS, Windows and Linux. Supply the macOS Utilities category.
- Separate signed GitHub notarization candidates from distributable packages and derive the Windows dependency inventory from the active ZIP workflow.

## [1.0.10] - 2026-12-08

### Fixed

- Show manual update downloads in the Windows Help menu and remove the automatic-update control from Windows Settings.
- Clarify in the Qt interface that folder creation uses all planned dates when search limits the preview.

### Added

- Document the Codex, Gemini, and Copilot release audit loop.

### Security

- Update serde_json to 1.0.157 to address three RustSec advisories and refresh the yanked Serde and pin-project-lite versions.

## [1.0.9] - 2026-11-29

### Fixed

- Clear pending folder creation when destination selection is canceled on macOS, and verify that the plan still matches the current date inputs before creating folders.
- Keep Qt preview searches responsive during folder creation while preserving progress and status.
- Report the retained Linux AppImage backup using a path that remains usable after the update finishes.

### Changed

- Narrow localized year searches to the matching year and skip impossible matches for other date queries.
- Update Rust dependencies and the locked toolchain used by local builds and the weekly Linux and Windows workflow.

## [1.0.8] - 2026-11-16

### Fixed

- Report permission-denied destination access distinctly from unavailable destinations.
- Isolate Qt application smoke-test preferences before the first persistent-store access, preserving normal user preferences.

### Changed

- Compare parsed full-date search queries directly against planned dates, avoiding formatting nonmatches while preserving localized input, ordering, duplicates and preview limits.

See the [1.0.8 release notes](docs/releases/1.0.8.md) for validation and distribution limitations.

## [1.0.7] - 2026-11-11

### Changed

- Skip impossible normalized date-search shapes before scanning the supported range.
- Serialize complete date lists without an intermediate string collection and avoid unused previews during macOS plan initialization.
- Preserve Qt preview rows during progress updates using the rendered list comparison.
- Require Developer ID signing and Apple notarization for local macOS distributable packages; keep explicit development packages separately identified.

See the [1.0.7 release notes](docs/releases/1.0.7.md) for validation and platform limitations.

## [1.0.6]

### Fixed

- Qt preview text dragging, copy fallback, context-menu selection, menu availability, search-plan preservation, and full-range calendar selection.
- Calendar pickers now retain valid exact dates with surrounding whitespace, using the shared Rust parser.
- JSON preferences retain numeric and boolean values; regression tests exercise each platform's actual preferences backend.
- Windows installer error dialogs use UTF-16 conversion.
- Version diagnostics detect stale application versions in Cargo.lock and every native Xcode build configuration.

See the [1.0.6 release notes](docs/releases/1.0.6.md) and [follow-up verification](docs/audits/2026-10-30-follow-up-and-version-1.0.6.md) for evidence and platform limitations.

## [1.0.5]

### Changed

- Standardized repository documentation and recorded the unresolved licensing and Windows redistribution review.
- Reduced allocations in shared date calculations, search previews, and macOS date bridging without changing folder creation behavior.

See the [1.0.5 release notes](docs/releases/1.0.5.md) for platform and verification status.

## [1.0.4]

See the [1.0.4 release notes](docs/releases/1.0.4.md). Historical changes are not reconstructed here.

[Unreleased]: https://github.com/tlolabs/ewaf/compare/v1.0.11...HEAD
[1.0.11]: https://github.com/tlolabs/ewaf/compare/v1.0.10...v1.0.11
[1.0.10]: https://github.com/tlolabs/ewaf/compare/v1.0.9...v1.0.10
[1.0.9]: https://github.com/tlolabs/ewaf/compare/v1.0.8...v1.0.9
[1.0.8]: https://github.com/tlolabs/ewaf/compare/v1.0.7...v1.0.8
[1.0.7]: https://github.com/tlolabs/ewaf/compare/v1.0.6...v1.0.7
[1.0.6]: https://github.com/tlolabs/ewaf/compare/v1.0.5...v1.0.6
[1.0.5]: https://github.com/tlolabs/ewaf/compare/v1.0.4...v1.0.5
[1.0.4]: https://github.com/tlolabs/ewaf/releases/tag/v1.0.4
