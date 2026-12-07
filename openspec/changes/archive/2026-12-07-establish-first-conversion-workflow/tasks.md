## 1. Native foundation and workspace
- [x] Audit current upstream manifests, qualified commits, registry releases, PGN API and license; select and record one coherent immutable dependency graph.
- [x] Establish separate production core, CLI and GPUI targets; isolate lab code and pin lockfiles/toolchain.
- [x] Define typed driver capability, conversion plan, progress/cancellation and versioned receipt contracts using authoritative native records.
- [x] Add CI feature/build boundaries, native target matrix and headless core checks.

## 2. Actual data paths
- [x] Implement qualified PGN inspection and bounded game preview using native parsing contracts.
- [x] Implement PlyByte read-only inspection and bounded preview.
- [x] Implement streaming PGN-to-PlyByte and PlyByte-to-PGN writes to owned staging.
- [x] Implement preflight, explicit strict/compatible policy, loss accounting and source/destination alias rejection.
- [x] Implement safe no-replace finalization, cancellation, cleanup and explicit residue/error reporting.
- [x] Reopen staged outputs and verify logical content/counts independently; implement standalone verification.
- [x] Validate unsupported/invalid content handling and all supported annotated/custom-start cases.

## 3. CLI and desktop
- [x] Implement inspect, convert and verify CLI; documented options, JSON receipts, exit status and Ctrl-C cancellation.
- [x] Implement actual GPUI desktop source/destination selection, capability and preview, fidelity and preflight panels.
- [x] Connect background conversion, progress, cancellation, verification and outcome/receipt display to shared core.
- [x] Implement keyboard-first controls, named accessibility elements, meaningful errors and readable layout; capture actual synthetic-fixture application screenshots, not mockups.
- [x] Verify CLI and desktop output equivalence in both directions (real keyboard-driven Linux GUI import/export and independent CLI verification at 5e71a0b).

## 4. Milestone acceptance
- [x] Create lawful independent golden fixtures and regression tests for nested annotations, custom starts, malformed inputs, loss policy, cancellation, destination conflicts and verification mismatch.
- [x] Run locked fmt, strict Clippy, tests and strict OpenSpec validation.
- [x] Run native CLI round trip and builds on Linux x64, Windows x64/ARM64 and macOS ARM64; Linux desktop runtime smoke and targeted physical/VM interaction where available.
- [x] Publish exact commit/dependency identities, actual test results, limitations, user instructions and developer-preview acceptance evidence; record blocked checks.
- [x] Independently review and accept exact fully qualified 5e71a0b production checkpoint with owner-authorized acceptance. No stable publication or full AT certification claim; M5 remains deferred.

Implementation evidence: [M1 product guide](../../../docs/m1-product.md). The 5e71a0b functional candidate passed all four native target builds, CLI round trips, strict tests and expanded Linux keyboard/dialog interaction, including real import/export, receipt export, cancellation, focus restoration, dark appearance and text sizing. Physical Apple Silicon Mac launch/render and CLI round-trip evidence is preserved at production-equivalent 7891113. Physical macOS input/AX automation is blocked by existing OS permissions; Windows physical desktop and comprehensive AT qualification remain deferred to M5.

Upstream numbering validation is corrected in pinned d97f754 ([upstream PR](https://github.com/itshak/plybyte/pull/10)), with passing correctness and 11 PlyBridge regression tests. The 672ade5 experimental refinement passed the product matrix but failed enlarged-text focus visibility. The exact green 5e71a0b production code and harness are restored. Contrast and focus corrections are tracked in M2; no unexecuted test is marked passed. Independent acceptance authorized by owner; archive approved, no release.
