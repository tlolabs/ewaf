## Current weekly distribution policy (2026-11-12)

This section supersedes the historical push-triggered CI descriptions below.
Wednesday morning scheduled runs select new unattempted version tags only. The
existing baseline and attempt ledger are unchanged; failed attempts are not
retried automatically. No push, PR, tag event or manual-dispatch builds run.

Linux x64/ARM64 uses the existing Ubuntu 24.04 `.deb` packager; package integrity,
installation/dependency resolution, and installed core/window smoke checks must
pass. Windows x64/ARM64 uses the existing portable ZIP packager; package integrity
and core/window launch from extracted final bytes with a minimal system PATH must
pass. These are basic automated checks, not full installer/UI/regression suites.
Windows direct-download ZIPs are unsigned and manual-install only. Windows and
Linux are best-effort; neither platform requires signing credentials or blocks
a verified macOS release.

Successful targets publish independently even if a sibling fails. A trusted,
isolated contents:write publisher validates exact tag-to-commit provenance,
same-run artifact identity/inventory and SHA-256 before uploading the package and
checksum to an **existing published release**. Missing releases fail visibly;
the workflow never creates a release, changes Latest, changes update feeds,
overwrites assets, or moves tags. macOS notarized packages remain local work.
Publication implementation has local helper/static tests; native packaging and
scheduled publication require their first live scheduled run for verification.

# Releases

GitHub Releases are EWAF's canonical direct-download source. `Cargo.toml`
owns the version; stable tags use `vMAJOR.MINOR.PATCH` and must match it.
Do not invent versions or retag an existing release. DCO sign-off is a
contribution convention; commit and tag signatures, pull requests, reviews,
status checks and manual release approval are not required.

| Channel | Trigger | Publication |
| --- | --- | --- |
| Stable | Exact `vMAJOR.MINOR.PATCH` matching Cargo | Published GitHub Release |
| Prerelease | Matching `vMAJOR.MINOR.PATCH-beta.N` or `-rc.N` tag | Published GitHub prerelease |

No nightly channel is currently configured. Do not invent a nightly version or
tag convention; adding one requires an established versioning rule.

## Nonblocking CI and independent publication

Scheduled native builds run through `.github/workflows/weekly-release-smoke.yml`.
See the [release audit loop](audits/RELEASE_AUDIT_LOOP.md) for an explicitly
requested two-provider audit and local distribution.
The former push-triggered release, retries, and diagnostic workflows were
[archived](../.github/workflow-archive/2026-11-08/README.md) and are inactive.
A failed platform build must not publish its artifact or block another
platform. GitHub build attestations are optional provenance, not update
signatures or a substitute for platform verification.

## Direct downloads and authenticated updates

Direct-download packaging does not generate automatic-update metadata. Windows
is manual-download only; its unsigned packages are excluded from authenticated
feeds. macOS Sparkle feed/archive verification and the shared Ed25519 manifest
and exact artifact digests are not changed. Production trust is currently
unenrolled; see [updater status](UPDATING.md) and the
[signing policy](../CODE_SIGNING_POLICY.md).

The separate authenticated macOS/Linux tooling (`script/update_receipt.py`,
`script/check_update_trust.py`, `script/build_update_release.py`) still
requires verified platform receipts and enrolled trust. Local distributable
macOS packaging requires `SIGNING_IDENTITY` and `NOTARY_PROFILE`; explicit
`--unsigned` is for dev/test only and cannot be combined with
`EWAF_PRODUCTION=1`. Authenticated publication is not part of the scheduled
direct-download workflow.

## GitHub notarization for a direct Mac download

Local distribution still defaults to `./script/package.sh --notarize`. For an explicitly authorized GitHub handoff, use `UNIVERSAL=1 ./script/package.sh --github-candidate` with a Developer ID Application identity in `SIGNING_IDENTITY`. This creates a signed, unnotarized intermediate ZIP in a fresh `dist/github-candidate.*` directory. It cannot enable the production updater or publish anything. Never distribute this file.

From a clean checkout matching the pushed tag, use the [shared staging tool](https://github.com/tlolabs/ativ/tree/main/script/macos_release_ci) with the printed ZIP, explicit `--tag` and `--dry-run`. After functional verification and publication authorization, the same command without `--dry-run` uploads an unpublished candidate and dispatches the existing manual workflow. That workflow requires Apple acceptance, stapling, signature verification and Gatekeeper assessment before publishing. Download the tagged ZIP and checksum, verify both against the release digests, then run `script/verify_notarized_zip.sh` against the final ZIP and `EWAF.app`. Leave the intake draft unpublished. The Wednesday jobs select the tag after its public macOS asset exists.

## Build commands and distribution notes

- macOS: `UNIVERSAL=1 ./script/package.sh` after
  `./script/build_core.sh`. Minimum macOS is 14. Required signing inputs are
  read from the local Keychain/environment.
- Windows: `./script/package_windows.ps1 -Architecture x64` or `ARM64` on the
  corresponding Windows runner. It stages the shared Qt application, native
  helper components and Qt runtime libraries for the unsigned manual ZIP.
- Linux: `./script/package_linux.sh` builds the Ubuntu `.deb`;
  `./script/package_appimage.sh` builds and smoke-tests the AppImage using
  checksum-pinned packaging tools. Qt 6 and X11/Wayland remain system
  dependencies.

The Windows portable ZIP still includes per-user `Install.ps1` and
`Uninstall.ps1`. The Linux `.deb` is removed with the package manager. Removing
the macOS app does not delete generated folders or preferences. Never commit
generated binaries or signing credentials.

The Qt reference is internal-only, has identity
`com.tlolabs.ewaf.qt-internal`, and is excluded from `EWAF-*` production
artifacts. Never rename it to a production package. The versioned release
history documents prior artifact formats; do not infer current availability
from historical entries.
