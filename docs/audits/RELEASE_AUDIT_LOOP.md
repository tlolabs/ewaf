# Release audit loop

Use this loop when the owner requests both independent reviewers. Codex owns
source changes, verification, and any separately authorized publication. The
[default audit policy](../../AGENTS.md) applies to other coding tasks.

## 1. Codex establishes the candidate

- Record the starting HEAD, original request, pre-existing edits, and one task
  ID in a private directory outside the repository. Use the same baseline,
  requirements file, task ID, and runner state directory for the entire task.
- Compare local changes with remote `main` before a release. Reconcile them in
  an isolated worktree when they diverge. Keep unrelated local files private.
- Review security boundaries (filesystem access, updater trust, and release
  provenance), memory safety (Rust FFI ownership and Qt/Swift lifetimes),
  performance (bounded work, cancellation, and UI responsiveness), and native
  fit (keyboard and focus behavior, accessibility, menus, dialogs, and settings).
  Use static evidence and benign regression checks.
- Run locked Rust formatting, Clippy, and tests. Check versions and run release
  helper tests. Build the core before running Swift tests and run the Qt suite
  with a freshly built Rust library. Record native results by OS and architecture.

## 2. Gemini reviews the candidate

From the candidate worktree, set `AUDIT_BASE`, `AUDIT_TASK`, and
`AUDIT_REQUIREMENTS` to the recorded values. Set `AUDIT_STATE` to the selected
runner state directory outside the repository. Set `AUDIT_PATHS` to an exact
JSON allowlist of code and supporting build inputs. Include the source and
manifests needed by the clean-copy checks and keep the inline payload within
the runner's 64,000-byte packet limit, including the complete requirements and
patch. Record omitted paths and their local coverage. The checks shown below
are examples for an allowlist that contains those files. Pass checks that fit
the actual allowlist and record full native check results separately.
Reuse these values in step 4.

```sh
codex-review review --repo "$PWD" --base "$AUDIT_BASE" \
  --task-id "$AUDIT_TASK" --requirements-file "$AUDIT_REQUIREMENTS" \
  --state-dir "$AUDIT_STATE" --reviewer antigravity --fallback-reviewer none \
  --review-paths-file "$AUDIT_PATHS" --model-profile gemini \
  --test 'rustfmt --check --edition 2021 crates/ewaf-core/src/lib.rs' \
  --test 'python3 -m py_compile script/check_update_trust.py'
```

Use the installed runner and its fresh, read-only Antigravity plan-mode
session. Freeze source mutations during the invocation. The `gemini` profile
starts with Gemini 4 Neon High and may fall back to Gemini 4 Hydrogen High only
on an explicit model access, selection, quota, or capacity failure.

## 3. Codex evaluates and fixes

Read the returned `result.json` and `review.md`. Record the full source hash,
review payload hash, CLI model selection, provider-reported identity when
available, validation status, and coverage limits. Reject conflicting model
attribution or source mutation. Preserve findings from partial reports, fix
substantiated issues, and record the evidence for findings closed without a fix.
Rerun affected checks before sending the new snapshot to Copilot. If the
runner needs a different allowlist for Copilot, record its exact scope and reuse
the task ID, baseline, original requirements, and state directory.

## 4. Copilot reviews the revised candidate

```sh
codex-review review --repo "$PWD" --base "$AUDIT_BASE" \
  --task-id "$AUDIT_TASK" --requirements-file "$AUDIT_REQUIREMENTS" \
  --state-dir "$AUDIT_STATE" --reviewer copilot --fallback-reviewer none \
  --review-paths-file "$AUDIT_PATHS" \
  --test 'rustfmt --check --edition 2021 crates/ewaf-core/src/lib.rs' \
  --test 'python3 -m py_compile script/check_update_trust.py'
```

The installed policy attempts Fusion Standard only when it can verify exclusion
of Gemini 3.8 Flash. Its approved fallback order is MAI Code 2 Max, Claude
Sonnet 5.5, then Grok 4.7. Use the same source freeze and report checks as for
Gemini. Respect the shared report budget and retain all attempts. An incomplete
review remains visible and does not block independent diagnostics or qualified
platform publication.

## 5. Codex verifies and releases

- Resolve substantiated Copilot findings and perform a final Codex diff review.
  Record the final source hash and which changes followed each external snapshot.
  List executed checks, failures, and unverified platforms and interactions.
- Build from the exact release commit. For macOS, use `UNIVERSAL=1
  ./script/package.sh --notarize` with the existing Developer ID Application
  identity and Keychain notary profile. Require Apple Accepted status, validate
  the staple and Gatekeeper assessment against the app extracted from the final
  ZIP, smoke-test that app, and verify the SHA-256 sidecar.
- For Linux and Windows, record native package, integrity, dependency, and
  startup checks per architecture. Keep the Wednesday schedule. The scheduled
  publisher requires the matching public release with an uploaded macOS asset
  before it selects targets. Each passing target uploads independently.
- When authorized, push the DCO-signed release commit and a matching version tag.
  Verify the remote tag resolves to that exact commit. Publish qualified packages
  and checksum sidecars on the matching GitHub Release. Compare any existing
  asset byte for byte and leave existing tags and assets intact. Verify the
  public URL, tag, asset inventory, and downloaded checksums.
- Keep development and internal reference builds out of the release. Windows
  manual downloads remain outside authenticated feeds. See the [release
  instructions](../RELEASING.md) for platform and trust details.
