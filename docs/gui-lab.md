# GUI qualification lab
GPUI Kit selected for production development; Slint is native fallback; egui and Tauri remain lab controls. See [ADR-001](gui-decision.md). Exact direct pins: GPUI Kit 0.12.0, Slint 1.19.1, eframe 0.38.0, Tauri 2.13.0. Independent Cargo workspaces. Stage 1: dependency resolution, compilation and minimal interactive window. Stage 2: equivalent lazy million-row sortable/filterable table, dialog, background cancellable operation and status, chart with textual alternative, board preview, settings. No million widgets. Measure launch, idle/peak memory, CPU/GPU, input-to-paint and frame times at 60/120 Hz where available, build size/time, responsiveness and packaging on supported OS/architectures. Record versions and exact workloads. Hosted compile smoke is not runtime qualification; use matched hardware for comparisons.

Accessibility mandatory: role/name/state/actions, focus and keyboard traversal, virtual table semantics, progress announcements, dialog recovery, error/status, accessible charts and board. Real VoiceOver, NVDA, JAWS, Orca where supported; magnification, 125–200% scaling, large text, high contrast and reduced motion. Test complete workflows on packaged apps; record exact steps, versions, pass/fail/blocked. No release if required accessibility gates fail. GPUI defects: isolate framework/Kit/AccessKit/platform vs app, contribute general fixes where practical, time-box and fall back if needed. Pre-1.0 does not guarantee eventual accessibility.

Board preview: research compatible existing Rust widgets/assets; simple read-only Board96/moves2 renderer, orientation, highlight, navigation, variations and textual equivalent. No engine or duplicated rules. WebView embedding only if justified.

Run cargo test --locked at root; cargo build --manifest-path labs/<candidate>/Cargo.toml --locked after lock generation. Graphical environment required to run. Comparative research closed; production release qualification is deferred, not waived.

## Shared diagnostic workload

The synthetic fixture implements bounded paging (maximum 4096 rows), deterministic reverse traversal, cancellable chunked work and an independently checked checksum. Run `cargo run --release --locked --example fixture_smoke` for a JSON diagnostic; manually dispatch Synthetic benchmark smoke for CI evidence. This is only a harness validation, not a measurement of real database or renderer performance. GUI probes consume the same fixture; final Linux action/state evidence is recorded in qualification.md.

The first four candidate Cargo.lock files resolved with Rust 1.97.1. The GUI build pins Rust 1.100.1 after dependency qualification. Do not interpret toolchain incompatibility as inferior runtime performance.

Use the [desktop accessibility test plan](accessibility-test-plan.md) for real workflow qualification.

## Current lab preview
Virtual table, job controls, chart preview and fixed chessboard
preview share one logical synthetic fixture. The chart is explicitly
labeled as synthetic, not measured. Board fixtures are two immutable
positions (start and after e4), square selection and flip; no chess
rules engine or production record model is introduced. GUI compilation,
actual accessible roles, zoom, focus retention and native performance
must be independently verified. Native file dialog and scaling probes are implemented; real modal, scaling and packaging qualification remain deferred.

The GUI workflow dispatch offers debug/release artifacts and native
Windows ARM64 in addition to x64, macOS and Linux. Use release artifacts
from one revision for performance comparisons. The macOS AX harness
requires user-granted Accessibility permission and does not claim
VoiceOver speech capture. Windows scripts require an interactive
desktop and serial execution.
