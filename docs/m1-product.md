# First conversion workflow (M1 developer preview)

Status: implemented and qualified M1 developer-preview candidate, pending owner acceptance. The final code checkpoint 21854c0 passed the four-platform product matrix and actual Linux GPUI interaction test. Scope boundaries and unexecuted checks are recorded below. This is not a stable release. Use disposable copies of your data until acceptance.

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

Desktop: open a source, inspect its real preview and driver, choose a new destination of the opposite format, review fidelity limitations, start conversion, and inspect the verified outcome. Use Cancel while working and Export receipt afterwards. Optional positional source and destination paths support repeatable fixture runs. Larger/smaller text controls are available. Full keyboard/screen reader and rendering certification is deferred to M5; targeted M1 smoke evidence is tracked separately.

## Capabilities and fidelity

| Content | PGN import/export | Native PlyByte |
| --- | --- | --- |
| Headers, moves, result, comments, NAGs, nested variations | Supported logical fields | Supported |
| Custom starts, Chess960, null moves, underpromotion | Supported native parser/serializer cases | Supported |
| Native entity IDs | Not representable; explicit drop authorization only | Supported |
| Other native-only record facts | Rejected even with compatible policy | Native records retain these |
| Malformed, truncated or unsupported PGN | Native parser errors prevent publication (see move-number limitation below) | Invalid native data fails |
| Compressed PGN and other formats | Not implemented | Not implemented |

Strict is the default. Compatible mode allows only dropping native white/black/event/site entity IDs when exporting PGN, with separate field counts, affected record count and up to ten examples. No blanket ignore-errors switch. PGN canonical spelling, whitespace, tag order, unknown-value spellings and source-local game IDs are not byte identity. Verification compares canonical board state, logical headers, moves and annotations/variation trees, and native record attributes in record order. The permitted projection is applied to the source only. SHA-256 uses the versioned logical digest schema in the receipt; JSON here is a digest encoding, not a native interchange format.

Inspection previews at most 200 records (desktop 40); a PGN count beyond its preview is unknown until traversal. Preflight checks paths, format selection and policy, not the entire source; strict validation occurs during execution. Input detection uses a bounded content prefix and validates via the native reader. There are no fake progress events.

## Safety and limits

Output is written to a uniquely owned staging directory in the destination parent; native imports commit bounded batches of four games. Writer closure and native reopen are required before publication. Record counts and logical digests must agree. Finalization uses a same-filesystem hard link with no replacement, so filesystems without suitable hard-link support fail rather than silently overwrite. Cleanup is restricted to owned staging resources; a cleanup failure is reported in the receipt. Receipt export is also non-replacing. A failed or cancelled conversion never reports completion. The source is opened for read-only data access; native LMDB lock/ownership sidecars can be created or modified by the upstream read-only API. Do not concurrently change, rename or replace input files or parent directories while converting; PGN is not an external-write-resistant snapshot. This is not a crash-recovery or hostile-directory guarantee.

The native map default is 16 GiB and its read lease is 120 seconds. Very large native reads may hit upstream resource limits. No throughput or scalability claim is made from the small regression corpus. A single local 1,000-game debug diagnostic took 577 ms wall time (19,252 KiB child-process-family maximum RSS, including an earlier cancelled child); this is not a qualified benchmark. An actual Linux CLI SIGINT after 256 records returned exit code 130, preserved source bytes, and published no destination or staging residue. [Diagnostic evidence](evidence/m1/d6da089/local-diagnostics.json). UTF-8 PGN with explicit result and native supported variants only. The upstream parser bounds tokens to 1 MiB, records to 32 MiB, and variation depth to 128; it refuses inputs exceeding these limits. More formats, alternate drivers, benchmark UI and public distribution remain out of scope.

### Upstream PGN validation limitation

The native reader validates legal moves, result consistency, tag syntax and nested variation structure; it does not validate the printed move-number indicator against the current board. For example, the actual CLI accepted the legal move in `99... e4 *` from the standard initial position. This is normalized to the authoritative move sequence, not preserved as printed notation. Strict in M1 means **logical fidelity**, not complete PGN syntax conformance. The owning PlyByte PGN reader (`plybyte-core/src/pgn.rs`, `numbered` / `parse_line`) should expose strict validation of explicit move-number and side indicators (including custom starts, null moves and branch-local variation numbering), with explicit diagnostic and independent regression tests, rather than adding a second parser to PlyBridge. This gap is not silently claimed as qualified syntax checking.

## Dependency provenance

The exact resolved graph is in `Cargo.lock`; no mutable Git branch is used.

| Dependency | Version / source | Identity |
| --- | --- | --- |
| GigaChess | crates.io 0.4.1 | d7aa8387acf9ed6e838248e6b3607b377ce652af |
| ChessDB | crates.io 0.2.0 | 42d3ff7bec25590abb7f74a86c2137988b46e128 |
| PlyByte native workspace | 0.3.0, immutable Git revision until registry publication verified | 0a5f59470ce36e03c2175c494aca1dc396597a69 |
| GPUI Kit | crates.io 0.12.0 | locked registry checksum; prequalified GUI dependency family retained |
| gpui-pre | crates.io 0.3.15 | locked registry checksum |
| rfd | crates.io 0.18.0 | locked registry checksum |

Published GigaChess and ChessDB archive VCS identities were checked locally. PlyByte and ChessDB qualification: [PlyByte correctness](https://github.com/itshak/plybyte/actions/runs/47796741895), [PlyByte packaging](https://github.com/itshak/plybyte/actions/runs/47796741898), [ChessDB qualification](https://github.com/itshak/chessdb/actions/runs/47796798154). Native upstream crates are MIT; application crates GPL-3.0-or-later. Full third-party distribution/license inventory remains a release gate. CBVault is not integrated or compiled into M1.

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

## Owner acceptance and remaining checks

All four target builds, headless CLI round trips and regression suites passed at 21854c0. Linux X11/AT-SPI exercised actual GUI PGN-to-PlyByte conversion and compared it through the independent CLI verification command. The PGN export direction is qualified through the same core and CLI on all targets; a separate GUI-driven reverse conversion has not been executed. The desktop CI smoke preselects real fixture paths via positional arguments and verifies keyboard focus and the accessible conversion action; native dialog selection/focus restoration, GUI cancellation/receipt export, text enlargement at 200%, dark appearance, and a full keyboard-only workflow have not been independently exercised in M1 runtime. macOS and both Windows targets have native builds and CLI runtime evidence, not physical desktop interaction or speech evidence. Comprehensive assistive technology qualification remains M5. The upstream move-number validation gap and native read-lease/map limits remain explicit.

Owner acceptance: launch the desktop application; choose a real disposable PGN through the native dialog; inspect the preview; convert to a fresh PlyByte destination; reopen that database in the desktop and export to a fresh PGN; verify with the CLI; exercise keyboard focus, text scaling, cancellation, conflict errors and receipt export on an available desktop. Accept the documented logical-fidelity scope or require upstream strict syntax improvements first. Do not archive or release before owner approval.
