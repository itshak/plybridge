# First conversion workflow (M1 developer preview)

Status: M1 accepted for development on 2026-12-07 following independent review authorized by the owner. The accepted production code and extended desktop harness are exactly 5e71a0b. Later experimental visual refinements are preserved but not adopted. This is not a stable release; use disposable data copies.

## Architecture

The root workspace contains three production crates: `plybridge-conversion` (no GUI or CLI dependencies), `plybridge-cli` (binary `plybridge`), and `plybridge-desktop` (binary `plybridge-desktop`). The previous laboratory remains independent of production. The default workspace members exclude the desktop so headless development does not require graphics libraries. Both interfaces invoke the same core operations for detection, inspection, planning, execution, verification and receipt export. The conversion core uses PlyByte's native PGN reader/writer, playable records, record attributes, cancellation and native database; it does not contain a second chess model.

## Build and use

Install Rust 1.100.1 with rustfmt and Clippy, plus a native C toolchain. Linux desktop prerequisites are enumerated in [the product CI workflow](../.github/workflows/m1-product.yml); Windows requires MSVC and macOS requires Xcode command-line tools. For Windows source builds, enable Git long paths and use a short Cargo home if needed for the temporary Git dependency. This is a build-time dependency only: conversion itself is offline.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy
cargo +1.100.1 build --locked -p plybridge-cli
cargo +1.100.1 build --locked -p plybridge-desktop
cargo +1.100.1 run --locked -p plybridge-cli -- --help
cargo +1.100.1 run --locked -p plybridge-cli -- inspect games.pgn --limit 20
cargo +1.100.1 run --locked -p plybridge-cli -- --json convert games.pgn games.plybyte --receipt import.json
cargo +1.100.1 run --locked -p plybridge-cli -- convert games.plybyte restored.pgn
cargo +1.100.1 run --locked -p plybridge-cli -- verify games.pgn restored.pgn
cargo +1.100.1 run --locked -p plybridge-desktop
```

All output paths must be new. CLI options include explicit source/destination formats (`pgn`, `plybyte`), `--json` for structured stdout, `--receipt` for a new receipt file and `--allow-entity-id-loss` for PGN output only. Progress goes to stderr; Ctrl+C requests cooperative cancellation. Exit statuses: 0 success/equality, 1 failure, 2 logical inequality for standalone verification, 130 cancellation (argument errors use Clap's exit status). A preflight failure is an error rather than a completed conversion receipt.

Desktop: open a source, inspect its real preview and driver, choose a new destination of the opposite format, review fidelity limitations, start conversion, and inspect the verified outcome. Use Cancel while working and Export receipt afterwards. Optional positional source and destination paths support repeatable fixture runs. Larger/smaller text controls adjust the application theme font size and table sizing from 100% to 200%. The experimental visual refinement attempted better preview heading contrast and automatic focus reveal; it was not adopted because its extended viewport test failed. These fixes are tracked in M2. The initial appearance follows the native window; the appearance button toggles the application theme only. Full keyboard/screen reader and rendering certification is deferred to M5; targeted M1 smoke evidence is tracked separately.

## Capabilities and fidelity

| Content | PGN import/export | Native PlyByte |
| --- | --- | --- |
| Headers, moves, result, comments, NAGs, nested variations | Supported logical fields | Supported |
| Custom starts, Chess960, null moves, underpromotion | Supported native parser/serializer cases | Supported |
| Native entity IDs | Not representable; explicit drop authorization only | Supported |
| Other native-only record facts | Rejected even with compatible policy | Native records retain these |
| Malformed, truncated or unsupported PGN | Native parser errors (including inconsistent explicit move indicators) prevent publication | Invalid native data fails |
| Compressed PGN and other formats | Not implemented | Not implemented |

Strict is the default. Compatible mode allows only dropping native white/black/event/site entity IDs when exporting PGN, with separate field counts, affected record count and up to ten examples. No blanket ignore-errors switch. PGN canonical spelling, whitespace, tag order, unknown-value spellings and source-local game IDs are not byte identity. Verification compares canonical board state, logical headers, moves and annotations/variation trees, and native record attributes in record order. The permitted projection is applied to the source only. SHA-256 uses the versioned logical digest schema in the receipt; JSON here is a digest encoding, not a native interchange format.

Inspection previews at most 200 records (desktop 40); a PGN count beyond its preview is unknown until traversal. Preflight checks paths, format selection and policy, not the entire source; strict validation occurs during execution. Input detection uses a bounded content prefix and validates via the native reader. There are no fake progress events.

## Safety and limits

Output is written to a uniquely owned staging directory in the destination parent; native imports commit bounded batches of four games. Writer closure and native reopen are required before publication. Record counts and logical digests must agree. Finalization uses a same-filesystem hard link with no replacement, so filesystems without suitable hard-link support fail rather than silently overwrite. Cleanup is restricted to owned staging resources; a cleanup failure is reported in the receipt. Receipt export is also non-replacing. A failed or cancelled conversion never reports completion. The source is opened for read-only data access; native LMDB lock/ownership sidecars can be created or modified by the upstream read-only API. Do not concurrently change, rename or replace input files or parent directories while converting; PGN is not an external-write-resistant snapshot. This is not a crash-recovery or hostile-directory guarantee.

The native map default is 16 GiB and its read lease is 120 seconds. Very large native reads may hit upstream resource limits. No throughput or scalability claim is made from the small regression corpus. A single local 1,000-game debug diagnostic took 577 ms wall time (19,252 KiB child-process-family maximum RSS, including an earlier cancelled child); this is not a qualified benchmark. An actual Linux CLI SIGINT after 256 records returned exit code 130, preserved source bytes, and published no destination or staging residue. [Diagnostic evidence](evidence/m1/d6da089/local-diagnostics.json). UTF-8 PGN with explicit result and native supported variants only. The upstream parser bounds tokens to 1 MiB, records to 32 MiB, and variation depth to 128; it refuses inputs exceeding these limits. More formats, alternate drivers, benchmark UI and public distribution remain out of scope.

### Strict PGN move indicators

The previous native reader discarded explicit move-number indicators, so it accepted `99... e4 *` from the initial position. This was corrected in the owning PlyByte parser, not by adding another PGN parser to PlyBridge. The pinned revision checks explicitly supplied move numbers and canonical white/black dot indicators against the branch-local native board, including custom starts, null moves and nested variations. Omitted indicators remain valid. Noncanonical explicit dot patterns and duplicated indicators are refused. The isolated [upstream PR #10](https://github.com/itshak/plybyte/pull/10) passed the [full correctness matrix](https://github.com/itshak/plybyte/actions/runs/47806663617); the release coordinator's branch and release tags are untouched.

The local production CLI now rejects the reproducer with exit 1, a structured failure receipt, no published destination and no staging residue. [Diagnostic evidence](evidence/m1/7891113/local/incorrect-move-indicator.json). Strict means logical fidelity under the documented native parser's accepted syntax, not byte-identical PGN or a claim of complete specification conformance.

## Dependency provenance

The exact resolved graph is in `Cargo.lock`; no mutable Git branch is used.

| Dependency | Version / source | Identity |
| --- | --- | --- |
| GigaChess | crates.io 0.4.1 | d7aa8387acf9ed6e838248e6b3607b377ce652af |
| ChessDB | crates.io 0.2.0 | 42d3ff7bec25590abb7f74a86c2137988b46e128 |
| PlyByte native workspace | 0.3.0, immutable Git revision until registry publication verified | d97f75439210acf559b42ebeb89dd338becc4afd |
| GPUI Kit | crates.io 0.12.0 | locked registry checksum; prequalified GUI dependency family retained |
| gpui-pre | crates.io 0.3.15 | locked registry checksum |
| rfd | crates.io 0.18.0 | locked registry checksum |

Published GigaChess and ChessDB archive VCS identities were checked locally. PlyByte revision d97f754 is based on 0a5f594 with the isolated, qualified explicit-indicator correction. Historical baseline and ChessDB qualification: [PlyByte correctness](https://github.com/itshak/plybyte/actions/runs/47796741895), [PlyByte packaging](https://github.com/itshak/plybyte/actions/runs/47796741898), [ChessDB qualification](https://github.com/itshak/chessdb/actions/runs/47796798154). Native upstream crates are MIT; application crates GPL-3.0-or-later. Full third-party distribution/license inventory remains a release gate. CBVault is not integrated or compiled into M1.

## Reproducible evidence

Implementation checkpoint [c6827fd](https://github.com/itshak/plybridge/commit/c6827fdeb7f7e2425e0fb8281447097995ec3512). Local Linux x64 diagnostic compiler 1.97.1; hosted product compiler 1.100.1.

- Local locked fmt, strict headless Clippy, 10 regression tests and strict OpenSpec validation: passed.
- Actual three-record CLI import/export/verify: passed, zero logical losses. [Receipt evidence](evidence/m1/c6827fd/cli-roundtrip.json).
- Initial [product CI](https://github.com/itshak/plybridge/actions/runs/47798595408): Linux/macOS headless operations passed; desktop strict Clippy flagged a nested conditional; Windows checkout failed on long Git paths. Corrections are included in c6827fd.
- [Corrected product matrix](https://github.com/itshak/plybridge/actions/runs/47800215145), c6827fd: Linux x64 passed full build, CLI round trip, GPUI launch, AT-SPI Start conversion action, Tab and Shift+Tab focus observations, and standalone CLI verification of the actual GUI output. Both Windows jobs passed locked Rust tests but the independent CLI export exposed stack overflow (0xC00000FD).
- Actual Linux screenshots at c6827fd: [source preview](evidence/m1/c6827fd/linux/desktop-preview.png), [verified conversion](evidence/m1/c6827fd/linux/desktop-completed.png). [Accessibility and parity results](evidence/m1/c6827fd/linux/desktop-smoke.json). These are real X11 captures using the original redistributable regression fixture, not design renders.
- [Worker-stack correction](https://github.com/itshak/plybridge/commit/d6da0893681456c5bb95cdaef7643eb0343b2509): CLI and GUI native tasks use named 8 MiB worker stacks. [Product matrix](https://github.com/itshak/plybridge/actions/runs/47800673595) independently cleared the previously failing Windows CLI export on both architectures. All four jobs completed successfully: Linux x64, macOS ARM64, Windows x64 and ARM64. Each passed locked strict Clippy, native regression tests, CLI build and real import/export/verify, desktop strict Clippy and desktop build. Linux also passed actual desktop launch, AT-SPI activation, Tab/Shift+Tab and CLI verification of GUI output. [Per-target artifacts](evidence/m1/d6da089/).
- [Revised workspace and live announcements](https://github.com/itshak/plybridge/commit/21854c0bc08c0b381ae8913e5f7dd7d87572fef4): toolkit live region, theme colors, clearer driver and result labels. [Product matrix](https://github.com/itshak/plybridge/actions/runs/47801351542) records the exact revised code. The complete matrix finished successfully on all four targets. [Final source preview](evidence/m1/21854c0/m1-ubuntu-24.04/desktop-preview.png) and [final verified outcome](evidence/m1/21854c0/m1-ubuntu-24.04/desktop-completed.png) are actual captures of the revised application. [AT-SPI report](evidence/m1/21854c0/m1-ubuntu-24.04/desktop-smoke.json) confirms the status-bar role, forward/reverse focus, actual Start conversion action and independent CLI parity. [Per-target evidence](evidence/m1/21854c0/).

```sh
cargo +1.100.1 fmt --all --check
cargo +1.100.1 clippy --locked -p plybridge-conversion -p plybridge-cli --all-targets -- -D warnings
cargo +1.100.1 test --locked -p plybridge-conversion -p plybridge-cli
cargo +1.100.1 clippy --locked -p plybridge-desktop --all-targets -- -D warnings
python3 scripts/m1/cli-smoke.py target/debug/plybridge results/m1
openspec validate establish-first-conversion-workflow --strict
```

## Follow-up acceptance

- [Candidate 7891113](https://github.com/itshak/plybridge/commit/7891113b8b1c3651dba4b77c69a4734bd14e8248): 11 local native regression tests, strict headless Clippy, locked CLI round trip, strict OpenSpec and [hosted correctness matrix](https://github.com/itshak/plybridge/actions/runs/47807879708) passed. Native macOS ARM64 and both Windows product jobs passed. Linux basic desktop smoke passed; the first expanded interaction test failed to dismiss a chooser because it selected an auxiliary window. This failure remains recorded in the [original run](https://github.com/itshak/plybridge/actions/runs/47807879508).
- Earlier iteration 58dfccb failed desktop compilation due to an ambiguous toolkit/geometry Size name; fixed in 7891113. The intervening superseded product run was cancelled rather than wasting hosted resources.
- **Qualified functional checkpoint [5e71a0b](https://github.com/itshak/plybridge/commit/5e71a0b127842ed2cfc6bf9763fdeb0e6798f46e)**: [product matrix](https://github.com/itshak/plybridge/actions/runs/47809466706), [correctness](https://github.com/itshak/plybridge/actions/runs/47809466884), and [extended real desktop interaction](https://github.com/itshak/plybridge/actions/runs/47809466966) all passed. Both GUI directions were executed via real keyboard traversal and real native file chooser windows on a disposable X11/AT-SPI session, with matching independent CLI digests. Eight actual file chooser interactions included source cancellation, focus restoration, source selection, destination selection, and receipt export. The run also exercised actual conversion cancellation, source-byte preservation, stage cleanup, application-only appearance switching and all scale settings up to 200%.
- [Extended machine-readable report](evidence/m1/5e71a0b/extended/desktop-extended.json), [four native target evidence](evidence/m1/5e71a0b/).
- **Physical Apple Silicon Mac:** [test report](evidence/m1/7891113/physical-mac/report.json) and [actual window capture](evidence/m1/7891113/physical-mac/mac-desktop-preview.png). CI-built native executables were checksum-verified, the physical Mac CLI completed both directions with logical equality, and the ad-hoc-signed test app bundle launched and displayed the fixture. The screenshot is resized from the actual captured window. The executable's production source and lock graph are identical to 5e71a0b. Mac accessibility automation and event posting were not authorized by existing OS permissions; no settings changed. This is physical launch/render and CLI evidence, not macOS keyboard or VoiceOver qualification.
- **Final visual refinement [672ade5](https://github.com/itshak/plybridge/commit/672ade55fc2822eb92a8233313eae4506cfd9eb2)**: visual inspection of the actual dark and enlarged screenshots found low-contrast table column headings and motivated explicit keyboard focus reveal in the scrollable workspace. Uses toolkit theme and scroll APIs, not an alternative widget system. The extended test adds actual screenshot contrast diagnostics and a keyboard export at 200% with focused controls within the viewport. [New product matrix](https://github.com/itshak/plybridge/actions/runs/47831198131), [extended interaction](https://github.com/itshak/plybridge/actions/runs/47831198133). The native product matrix passed; extended interaction failed at 200% text because the focused destination control was outside the viewport. The accepted code/harness is restored to the exact green 5e71a0b baseline. The experimental change is preserved on the original implementation branch and in history.

### Actual screenshots

All screenshots below are actual app captures of the stated historical checkpoint, using the original redistributable fixture; no design renders.

- [Linux light workspace and source preview](evidence/m1/5e71a0b/m1-ubuntu-24.04/desktop-preview.png)
- [Linux verified conversion](evidence/m1/5e71a0b/m1-ubuntu-24.04/desktop-completed.png)
- [Linux keyboard-driven reverse conversion](evidence/m1/5e71a0b/extended/desktop-reverse.png)
- [Linux receipt exported](evidence/m1/5e71a0b/extended/desktop-receipt.png)
- [Linux cancellation outcome](evidence/m1/5e71a0b/extended/desktop-cancelled.png)
- [Linux dark appearance](evidence/m1/5e71a0b/extended/desktop-dark.png) and [200% text](evidence/m1/5e71a0b/extended/desktop-dark-200.png) (pre-refinement heading contrast).
- [Physical macOS preview](evidence/m1/7891113/physical-mac/mac-desktop-preview.png) (pre-refinement).

## Owner-authorized independent acceptance — 2026-12-07

The coordinator independently checked the code, exact CI head SHAs and
archived executable source/lock blob identities, reran 11 native
regression tests and 9 lab tests, fmt, strict headless Clippy and strict
OpenSpec, and exercised an independently authored two-game PGN fixture
through both conversion directions. Logical equality, nested variation,
annotation, NAG and underpromotion preservation, source-byte preservation,
no-replace behavior, malformed move indicator rejection and staging
cleanup passed. See [independent report](evidence/m1/independent-acceptance/report.json)
and [original independent fixture](evidence/m1/independent-acceptance/independent.pgn).

Accept M1 at production checkpoint 5e71a0b, with all documented
limitations. The later experimental 672ade5 refinement passed the native
product matrix but failed its new enlarged-text visibility assertion.
Restore the exact previously qualified production code and extended
harness rather than merge the failing refinement. The original
implementation branch at e39b03a preserves the experiment and its evidence.
M2 must independently fix and qualify both dark heading contrast and
keyboard focus visibility at enlarged text; M5 remains the comprehensive
reader, rendering, magnification and packaging gate. Full AT certification,
macOS GUI input automation, Windows interactive desktop and stable
distribution are not claimed. No release is authorized.
