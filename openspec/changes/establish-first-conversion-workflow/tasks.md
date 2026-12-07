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
- [ ] Implement keyboard-first controls, named accessibility elements, meaningful errors and readable layout; capture actual synthetic-fixture application screenshots, not mockups.
- [ ] Verify CLI and desktop output equivalence.

## 4. Milestone acceptance
- [x] Create lawful independent golden fixtures and regression tests for nested annotations, custom starts, malformed inputs, loss policy, cancellation, destination conflicts and verification mismatch.
- [ ] Run locked fmt, strict Clippy, tests and strict OpenSpec validation.
- [ ] Run native CLI round trip and builds on Linux x64, Windows x64/ARM64 and macOS ARM64; Linux desktop runtime smoke and targeted physical/VM interaction where available.
- [ ] Publish exact commit/dependency identities, actual test results, limitations, user instructions and developer-preview acceptance evidence; record blocked checks.
- [ ] Review M1 exit gate with owner; archive only when real workflow meets scoped acceptance. No stable publication, no full AT certification claim; M5 remains deferred.

Implementation evidence: [M1 product guide](../../../docs/m1-product.md). Checked items describe implemented and locally exercised scope; the first real Linux desktop interaction passed at c6827fd, but latest desktop requalification, full native qualification and owner exit gate remain open.
