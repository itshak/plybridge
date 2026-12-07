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

## Runtime diagnostic, commit 3fcc6f0
Linux [run 47781862155](https://github.com/itshak/plybridge/actions/runs/47781862155):
Slint, egui and Tauri built and opened visible Xvfb windows. GPUI failed
before application code compilation: gpui-pre-macros requires
trim_prefix_suffix, unavailable on pinned Rust 1.97.1. The prior
successful stable build used 1.100.1; pin this compiler for all GUI
candidates. Keep the core compiler gate independent.
These are single debug virtual-display process-tree RSS samples and
window discovery times, not matched renderer benchmarks:
Slint 193752 KiB / 2782 ms, egui 193016 KiB / 1328 ms, Tauri
452312 KiB / 743 ms. Tauri includes WebKit subprocesses.

## Virtual table experiment
The four probes now expose the same lazy four-column synthetic game table
(Game, White, Black, Result). GPUI uses DataTable with explicit cell_label
and cell_text hooks; Slint uses StandardTableView with a lazy Model;
egui uses ScrollArea::show_rows; Tauri uses a bounded DOM table with
windowed Rust IPC requests (maximum 100 rows) and aria-rowcount/rowindex.
Navigation and stable identity selection share TableOrder and LabState.
A filtered-out selection is invalidated; a retained game ID survives
reordering. Actual UIA/AX behavior, large-range scrolling, keyboard
navigation and performance still require the new revision's evidence.

## First interactive desktop evidence (old paginated baseline, 3fcc6f0)
Native macOS ARM64 test binaries from run 47781861909 launched on an
Apple Silicon desktop: Tauri (800x600 window), egui (800x632), Slint
(900x682 after eight seconds). AXIsProcessTrusted returned false;
neither macOS AX inspection nor actual VoiceOver speech is qualified.

Windows 11 ARM64 interactive session 1, x64 binaries under emulation:
Tauri exposed 9 named keyboard-focusable UIA buttons, list/listitem
roles and status regions. Initial smoke: Next, Last and First keyboard
actions matched row evidence; completion did not match the initial
1.8 s wait. These initial checks used substring matching and must be
repeated with the strengthened exact assertion harness.

JAWS 2027.2610.428.400, actual COM speech-history round-trip passed.
Last focus captured "Last [Button] To activate press Enter." and
keyboard action matched the last page. Next action matched but speech
did not include its name; First capture was stale and the action was
not sent; Start work speech and completion were not confirmed.
No full JAWS accessibility pass.

NVDA 2026.3.2 ran concurrently with the Tauri probe (not with JAWS).
Next matched the initial row evidence; a foreground change prevented
remaining input, and diagnostic log had no matching speech lines.
No full NVDA pass. A test-started NVDA instance did not exit cleanly;
further Windows tests were stopped rather than modify elevation or
reader configuration. Real AT evidence must be acquired again on the
virtual table and preview revision.

The old-pc AllAloud reference desktop is separate from hosted CI.
AllAloud's CI replays recorded JAWS evidence and tests its own runtime;
it is not a hosted live JAWS instance. This lab uses the same FSAPI
capture principles in a standalone harness. The current server does
not expose the reference machine's opendesk executable on PATH.

## Matched release revision a9475db (2026-12-07)

[Run 47787154518](https://github.com/itshak/plybridge/actions/runs/47787154518):
16/16 builds passed (Linux x64, macOS ARM64, Windows x64, Windows ARM64;
4 candidates). All Linux release windows launched. Initial AT-SPI missed
three AccessKit clients because the private bus had not been activated.
[Artifact recheck 47790276142](https://github.com/itshak/plybridge/actions/runs/47790276142)
explicitly activated org.a11y.Status on a disposable bus and tested the
same release binaries, not rebuilt executables. All registered:
GPUI, Slint, egui each 7/7 accessible action/state assertions; Tauri
3/7 (navigation succeeded, four expected text states not found).
This is real AT-SPI API behavior, not Orca speech. The four Tauri states
need explicit text labels and retest.

Actual macOS ARM64 launch samples, three serial trials per candidate,
rotating order. Median discovery / application process-tree RSS:
GPUI 1935 ms / 74960 KiB; Slint 1765 / 107328; egui 2846 / 105520;
Tauri 603 / 108112. All 12 windows opened. RSS excludes externally
managed helpers; a running VM and large startup variation limit
interpretation. No AX trust or VoiceOver speech claim.

Actual native Windows ARM64 UIA/keyboard with preexisting NVDA active:
GPUI, Slint, egui 7/7 each; Tauri initially foreground-blocked, retry
2/7 (next and last), with a null-name harness failure and other
unconfirmed states. All four verified Tab/Shift+Tab focus sequence.
GPUI exposed a named keyboard-focusable DataGrid and named DataItems
including complete game row labels; Slint a Table; egui buttons and
text without a table role; Tauri a Table and status regions.
The test did not start, stop, reconfigure or capture speech from
the preexisting reader. Raw local JSON remains on the test desktop;
public sanitized summaries and bounded synthetic Linux trees are in
docs/evidence/gui-lab/a9475db. No final framework acceptance: speech,
table internals, magnification, dialogs, packaging and performance
under matched interactive workloads still require qualification.

## Post-release findings and settings/dialog work
Debug run 47791001340: explicit Tauri accessible status and chart labels
fixed all seven AT-SPI assertions. GPUI debug run exposed a real duplicate
accessibility node ID in chart labels generated at the same call site.
Release builds silently discard duplicate labels, so this is important
despite the earlier 7/7 release result. Assign unique stable label IDs
per chart series and retest in debug as well as release.

A separate GPUI-only native Windows ARM64 run repeated 7/7 UIA actions.
The already-running test-owned NVDA 2026.3.2 diagnostic speech log,
filtered to the run interval and fixture text only, contained speaking
records for Start work (11:34:13.359), Chart preview (11:34:15.642),
Board preview (11:34:16.279), Flip board (11:34:16.961). These are
speech-dispatch evidence, not proof of acoustic output or comprehensive
reader navigation. No personal speech lines retained.

The remaining lab UI now includes a settings view with explicit
100/150/200% text-scale controls and native open/export dialogs using
a pinned shared RFD helper. Native source selection validates extension
and existence without reading contents; the export writes a synthetic
report only with create_new, never overwriting an existing file.
Linux uses the desktop portal and requires an actual portal session for
dialog tests. The helper no-overwrite and cancellation unit test passed.
Full native modal behavior, focus restoration, scaling layout and
magnification are not marked qualified until measured.

## Engineering decision at the current evidence boundary
GPUI Kit leads the next qualification stage: the matched macOS initial
process-tree RSS was lowest, real Windows UIA exposed a focusable
DataGrid with full named rows, and both Linux AT-SPI and Windows
keyboard flows passed on the release revision. NVDA debug speech
dispatch was observed for four named controls. Slint is a strong
native fallback; egui is a lightweight control with weaker table
semantics; Tauri is a webview baseline with known accessible text
mapping issues, now corrected for the Linux seven-action check.
This is not production adoption: the GPUI chart debug-ID correction,
full table navigation and speech output, scaling/dialog behavior,
frame timing and package/licensing still require verification. Do not
archive the change or merge a production GUI decision yet.

Repeatable macOS startup source: scripts/macos/launch-smoke.swift.
Repeatable Windows interactive batch: scripts/windows/run-release-batch.ps1.
The batch is deliberately serial and refuses a new reader run if the
previous reader remains active. Run using an authorized interactive
test account and CI artifacts from one commit. It neither installs
readers nor alters elevation or accessibility permissions.

Extended debug run 47792063710 (e9a8f6b): egui 13/13 AT-SPI
actions, Slint 12/13 (100% scale reset not found after enlargement),
Tauri 12/13 (initial settings label not exposed). GPUI compilation
failed because ElementId does not accept (&str,&str); corrected to
a stable (&str,usize) chart series ID in 6af34ca. The follow-up
Slint settings view uses a scroll container and Tauri initial
settings text has an explicit accessible label. These fixes require
their own qualification, not retroactive passes.

## Exploratory lab closure — 2026-12-07
Final revision a514b45: [GUI run 47792900200](https://github.com/itshak/plybridge/actions/runs/47792900200)
completed successfully. Actual downloaded AT-SPI JSON confirms GPUI,
Slint, egui and Tauri each 13/13 extended debug action/state checks.
[Correctness run 47792900282](https://github.com/itshak/plybridge/actions/runs/47792900282)
also succeeded. Evidence is preserved under evidence/gui-lab/a514b45.
The owner accepts GPUI Kit for development and explicitly defers
remaining comprehensive qualification. This closes comparative research,
not production accessibility or packaging acceptance. See gui-decision.md
and roadmap.md. No Mac Accessibility settings were changed. No generated
mockup is presented as a screenshot.
