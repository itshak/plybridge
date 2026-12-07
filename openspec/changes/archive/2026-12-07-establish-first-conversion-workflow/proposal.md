## Why
The comparative GUI lab is complete and GPUI Kit is selected for
development. PlyBridge now needs a real usable first milestone instead
of additional competing UI prototypes.

## What Changes
- Establish production Rust core, CLI and GPUI Kit desktop targets, separate from lab fixtures.
- Resolve and pin one qualified ChessDB/GigaChess/PlyByte dependency baseline; audit license and native API surface.
- Implement the first real PGN and PlyByte inspection and conversion routes: PGN to new PlyByte, PlyByte to new PGN.
- Provide bounded native game preview, explicit capabilities and strict/compatible loss handling, progress, cancellation, verification and structured receipts.
- Prove source immutability, staged destination safety, native logical round-trip fidelity and shared CLI/GUI behavior with lawful fixtures.

## Capabilities

### New Capabilities
- `conversion-workflow`: local inspection, conversion, safety and verification on initial supported formats.
- `desktop-application`: production GPUI desktop workflow and shared CLI integration.

### Modified Capabilities
None. Existing development qualification and deferred release gates remain authoritative.

## Impact
New production crates/targets, dependency locks, fixtures, tests and
CI. No modifications to upstream repositories or their releases in
this change. CBVault, compressed PGN, other formats, batch queue,
full game browser, comparative benchmarks, proprietary writes and
public stable distribution are outside M1; see docs/roadmap.md.
