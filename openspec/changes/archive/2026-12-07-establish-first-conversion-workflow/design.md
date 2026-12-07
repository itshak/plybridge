## Context
The owner accepted GPUI Kit for development after real lab qualification.
See docs/gui-decision.md and docs/roadmap.md. This is a vertical slice
of a local converter, not a chess workstation or another framework lab.

## Goals / Non-Goals
Run an actual conversion of supported chess records on all initial
desktop targets, with a useful first UI and equally capable headless
CLI. Do not use lab synthetic records in production. No second logical
game schema, new storage engine, compatibility aliases, private data
upload, benchmark league table, source mutation, or in-place conversion.

## Decisions
1. Production workspace: core library, CLI binary and GPUI desktop
   binary (exact crate names chosen after checking registry/workspace
   conventions). Lab workspaces remain isolated. Keep core independent
   of GPUI, webview and CLI libraries; UI events and CLI output consume
   typed results from one implementation. GUI uses GPUI Kit 0.12.0
   and existing qualified compiler/locks as baseline, unless a documented
   necessary compatible upgrade is qualified.
2. Before integration, identify current published or independently
   qualified immutable coordinated ChessDB, GigaChess and PlyByte
   revisions. Inspect exact manifests, native reader/writer contracts,
   PGN parser/exporter availability, package identity and license.
   Prefer released compatible versions; otherwise use pinned coherent
   revisions with explicit experimental status and reproducibility.
   Do not pin stale local worktrees or assume 0.2/0.3 packages exist.
   If unavailable, record dependency blocker; do not implement parallel
   chess game representation or silently use an obsolete API.
3. Shared native logical records at the driver boundary; use authoritative
   parsing/serialization where available. If additional PGN adapter
   work is required, keep it narrow, tested and based on those native
   contracts. Use direct native moves and annotated trees; text only at
   PGN boundaries. No mandatory PGN/FEN/SAN intermediate between native
   drivers. Register concrete format/version, driver ID/version,
   supported fields and read/write capabilities.
4. Job lifecycle: validate source/destination and policy, open read-only
   snapshot, inspect bounded preview, plan, stream bounded batches,
   write only to uniquely owned staging adjacent to destination, close
   and reopen using native reader, independently compare record count
   and canonical logical content, then commit without replacement.
   For directory databases use platform-appropriate non-replacing
   finalization or explicit safe unsupported result; no delete-then-move
   or check-then-overwrite race. Reject aliases and source/destination
   collisions, including symlink/hardlink cases where applicable.
   Never delete unrelated paths. Cancel/error removes or records only
   owned staging, never publishes a partial output as success.
   Document crash residue and failure behavior; robust recovery queue
   deferred to M4. Avoid unbounded in-memory game lists.
5. Strict is default: unsupported/invalid source data, fidelity loss or
   verification mismatch fails without final destination. Compatible
   mode only allows explicitly enumerated known losses after affirmative
   consent, with per-field/per-record counts and bounded representative
   examples; no blanket ignore-errors flag. Preserve tags, custom starts,
   moves, comments, NAGs and nested variations where representable,
   explicitly reject unsupported cases. Null moves, Chess960, malformed
   or unknown variants must have a documented capability and behavior,
   not silent normalization. PGN byte-identical output is not required;
   distinguish logical equality from formatting. No skipped corrupt
   record without explicit supported policy and receipt.
6. UI: a straightforward conversion workspace with source picker,
   detected format/driver and bounded preview, destination format/path,
   fidelity policy and preflight, start/cancel, progress and outcome.
   Readable typography, keyboard-first focus, meaningful accessible
   names, errors with recovery, text status not color alone. No
   account or network required. Only one actual toolkit. No fictional
   screenshot used as evidence. A source file is not modified by opening.
7. CLI: `inspect`, `convert`, and `verify` subcommands with help,
   typed options, machine-readable JSON results, nonzero exit codes
   for errors/cancellation/fidelity failures and stderr progress.
   Define a versioned receipt schema containing actual driver/format,
   policy, counts, losses, verification and terminal outcome; no
   timestamps/path secrets in public fixture evidence. Same core path
   as GUI. Handle Ctrl-C cooperatively. Do not imply output succeeded
   before finalization.
8. Tests: independently authored expectations plus native reopen and
   round-trip comparison; avoid self-confirming parser/writer tests.
   Include normal games, varied tags/results, annotations/nested
   variations, supported custom starts and explicit unsupported cases,
   malformed/truncated PGN, cancellation and destination conflicts.
   Use lawful redistributable fixtures. CI tests exact dependency
   identities and builds on Linux x64, macOS ARM64, Windows x64/ARM64.
   Run actual native CLI fixture workflow, Linux window smoke and
   targeted Windows/macOS interactive checks where available.
   Record blocked desktop checks honestly. No complete AT certification
   claim; later M5 gates remain mandatory for public stable release.

## Risks / Trade-offs
Native contract/publication coordination is the principal integration
risk. Refuse unsupported fidelity rather than invent representations.
Platform-specific non-replacing finalization may require a small
documented adapter. First GUI intentionally emphasizes reliable
conversion rather than elaborate charts or board editing. Keep
performance measurement honest: bounded streaming and correctness first,
real scale and rendering qualification later.
