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
