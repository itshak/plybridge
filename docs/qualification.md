# Qualification matrix
| Candidate | Build smoke | Window/runtime | Parity workload | Real accessibility | Packaging |
| --- | --- | --- | --- | --- | --- |
| GPUI | pending | pending | pending | blocked: desktop needed | pending |
| Slint | pending | pending | pending | blocked: desktop needed | pending |
| egui | pending | pending | pending | blocked: desktop needed | pending |
| Tauri | pending | pending | pending | blocked: desktop needed | pending |

Record commit-linked CI evidence; no winner inferred from builds.

## Initial evidence
Root commit 3fc23282d76d93da3a0e4cbd9ca1eb6ccf01696e: aiserver OpenSpec strict validation, core unit test and clippy passed. All four candidate lockfiles generated. Initial GitHub Actions: [correctness](https://github.com/itshak/plybridge/actions/runs/47779155334), [GUI smoke](https://github.com/itshak/plybridge/actions/runs/47779155151). Compilation, launch and AT status remain pending until actual evidence. No user desktop accessed.

## Expanded shared fixture evidence

Commit [f5628dd](https://github.com/itshak/plybridge/commit/f5628dd440a15812b01daa61be8d858045e61a91).

- Aiserver: fmt, clippy, 3 tests (bounded paging, deterministic checksum/progress, cancellation), OpenSpec strict validation passed.
- [Correctness](https://github.com/itshak/plybridge/actions/runs/47779344012): all 5 jobs passed (Linux x64/ARM64, Windows runner, macOS runner and OpenSpec).
- [Synthetic benchmark smoke](https://github.com/itshak/plybridge/actions/runs/47779375013): passed, downloadable compiler/host/commit/JSON evidence artifact. Synthetic arithmetic diagnostic only, not real database throughput or GUI performance.
- [GUI builds](https://github.com/itshak/plybridge/actions/runs/47779344000): launched for all four candidates; pending at this checkpoint. Earlier run was superseded by updated commit. No runtime/accessibility pass asserted.

All 4 direct framework dependency pins and lockfiles have resolved. Full dependency license audit and cross-platform build/runtime/packaging are still outstanding.

## First GUI build results
[Linux build run 47779344000](https://github.com/itshak/plybridge/actions/runs/47779344000):
GPUI Kit, Slint and egui passed locked compilation. Tauri failed at its
context-generation macro because icons/icon.png did not exist. The
second-stage probe supplies generated placeholder PNG and ICO assets;
this is a build fix, not a renderer finding.

## Bounded navigation baseline
All four probes now use the same Rust PageState: 20 rows per page,
one million logical IDs, first/previous/next/last, reverse order and
even-ID filtering. No all-row allocation or framework-specific sorting.
This is a paginated list baseline, not the required multi-column virtual
table or accessible row-selection implementation. Local core test and
clippy passed. Candidate build and actual runtime results remain pending.

The bounded navigation baseline passed all four Linux build jobs on
[run 47781135845](https://github.com/itshak/plybridge/actions/runs/47781135845);
[correctness run 47781135808](https://github.com/itshak/plybridge/actions/runs/47781135808)
also passed. Candidate lockfiles and Linux compilation are qualified for that revision.

## Background work and executable evidence
The next revision adds a common single-worker state machine, cancellation,
restart, throttled progress snapshots, and start/cancel/refresh controls
to all four labs. Deliberate pacing (~1.2 s per completed synthetic job)
is for interaction testing; do not use it as throughput evidence.
The job checksum is 500000500000 when completed. Root tests exercise
completion, cancellation, restart and duplicate start. GUI runtime
behavior and accessible announcements remain unverified.

GUI lab push builds Linux. Manual dispatch builds all four candidates
on Linux, macOS and Windows. Artifacts contain a debug executable
archive, compiler/commit/lock/host identity and Linux launch evidence.
Debug binaries are for functional/accessibility trials, not matched
release performance; they are unsigned and not packaged installers.
Xvfb uses software graphics and checks window discovery and process
survival only; diagnostic RSS and discovery latency are not comparative
desktop performance evidence. Missing window discovery may be a
platform/virtual-display limitation and requires triage.
