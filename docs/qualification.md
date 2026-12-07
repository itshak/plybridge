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
