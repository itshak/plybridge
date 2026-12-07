## Why
M1 established real, verified PGN/PlyByte conversion in a shared native core and GPUI desktop. M2 adds the high-value ChessBase read conversion paths with CBVault, preserving M1 behavior, explicit fidelity, source immutability and verifiable results.

## What Changes
- Qualify CBVault 0.5.0 (published crate VCS fa7e011a67ad0e2f4329be5a7e5723e273898a62, ChessDB 0.2.0, GigaChess 0.4.1 observed at planning) against the actual current coordinated dependency graph; prefer compatible published releases, otherwise exact independently qualified revisions.
- Detect and inspect qualified CBH, 2CBH and CBV/CBZ variants through CBVault; expose actual format, version, coverage, archive and record-kind capabilities.
- Convert supported ChessBase sources directly to new PGN or PlyByte destinations through the existing shared native record contracts, verification and receipts.
- Make unsupported, non-game, corrupt, encrypted or incomplete data and representational losses explicit; never silently skip or claim complete coverage.
- Extend existing CLI and GPUI workflow, preserve M1 regression evidence, and finish the outstanding dark header contrast and enlarged-text focus visibility fixes.
- Qualify actual fixtures and supported versions across native targets.

## Capabilities
### Modified Capabilities
- `conversion-workflow`: read-only ChessBase detection, inspection, conversion and source/destination fidelity.
- `desktop-application`: capability-driven source selection, archive handling, route/policy presentation, enlarged-text focus and contrast.

## Impact
CBVault dependency and shared core, CLI, desktop, CI, test corpus and evidence.
No ChessBase writes, proprietary format reverse-engineering research, opening books, additional database drivers, general driver marketplace or stable release. No separate CBVault-to-PGN intermediate for native conversion.
