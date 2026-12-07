# PlyBridge product development roadmap
Status: accepted development direction, 2026-12-07. Milestone targets,
not claims of currently implemented format support. The application is
GPL-3.0-or-later, local-first, desktop plus CLI, format-neutral.

## Product direction
One application and one shared Rust conversion core: detect and inspect,
convert with an explicit fidelity policy, verify, and optionally compare
formats/drivers. GPUI Kit is the desktop toolkit (ADR-001). CLI and GUI
are thin consumers of the same typed operations and receipts. Storage
and native game/query contracts belong to the ChessDB ecosystem; no
competing record model or mandatory text intermediate. Maintain
independent, permissively licensed driver projects when appropriate;
keep GPL-compatible reference implementations clearly identified.
Keep sources immutable and never overwrite a destination by default.

## Milestones and planned OpenSpec changes

| Milestone | Change ID | Deliverable | Dependencies |
| --- | --- | --- | --- |
| M1 | establish-first-conversion-workflow | Working desktop and CLI: inspect PGN and PlyByte, convert PGN to a new PlyByte database and export back to PGN, verification receipts and real fixtures | coordinated native dependency baseline |
| M2 | add-chessbase-read-conversion | CBVault read capability detection, supported CBH/2CBH/CBV to PGN/PlyByte, explicit coverage and fidelity | M1; qualified CBVault contracts |
| M3 | expand-inspection-and-fidelity | Rich read-only game preview, annotations/variations, search/navigation, loss preview, independent verification and compressed PGN | M1; M2 for ChessBase paths |
| M4 | add-conversion-jobs-and-batch-workflows | Multiple sources, batch queue, per-job receipts, recovery of interrupted staging, disk preflight, reliable error and cancellation UX | M1–M3 |
| M5 | qualify-production-desktop | Actual JAWS/NVDA/VoiceOver/Orca, magnification, performance and packaging; owner-testable release candidate | M1–M4; applicable distribution/license review |
| M6 | add-driver-registry-and-format-discovery | Version-specific driver selection, neutral format directory, provenance and capability reporting; groundwork for alternative implementations | M1–M5 |
| M7 | integrate-additional-database-drivers | Separate per-format OpenSpec changes for Scid SI4/SI5, En Croissant historical and current schemas, Ruru SQLite; read first, then qualified writes | M6; legal/provenance and independent conformance |
| M8 | add-reproducible-comparison-workbench | Opt-in fair conversion/search benchmarks, equivalent workloads, driver-vs-format comparisons, charts plus accessible tables, exportable methodology and receipts | M6; at least two qualified comparable paths |
| M9 | qualify-proprietary-writes-and-legacy-formats | CBVault native writes only after independent writer, recovery, upstream reopen and round-trip qualification; additional legacy formats as separate changes | M2, M6; format-specific acceptance |

M1 was accepted at the qualified 5e71a0b production checkpoint on 2026-12-07. M2 is the only active implementation proposal. Subsequent IDs are
roadmap entries, not prematurely specified active changes. Keep
individual changes reviewable; split M7/M9 by concrete format/version.
Product functionality may progress before M5; public stable distribution
must meet applicable release gates. M5 can be advanced in parallel as
environments permit. No automatic publication. Browser/mobile, opening
books, engine analysis, full database editing and chess workstation
features are separate future scope.

## Accepted M1 exit gate
Real local workflow, not a mock: open lawful PGN, display detected
capabilities and bounded game preview, choose a new destination,
convert with cancellation/progress, verify staged output by reopening
and comparing native logical content, then export and compare PGN
round trip. CLI and desktop use one core and typed loss/error receipt.
Use published compatible dependencies or exact independently qualified
coordinated immutable revisions; do not infer API compatibility from
a version number, use mutable branch pins, maintain an old/new
compatibility layer, or substitute a synthetic backend for real data.
If the required upstream native contracts are unavailable, document the
blocker and finish only independent work; do not mark M1 complete.
No package release required at M1.

## M2 immediate follow-up
Requalify dark table-heading contrast and focus visibility at 200% text. The 672ade5 experimental refinement passed native builds but failed the new visibility assertion; it is preserved, not adopted. Do not silently drop this test. Preserve the accepted M1 conversion and extended keyboard evidence.

## Deferred acceptance inventory (from archived GUI lab)
M5 owns the following as uncompleted gates, with exact protocol and
evidence in accessibility-test-plan.md, qualification.md and gui-decision.md:
- Real complete keyboard and speech workflows on GPUI with JAWS, NVDA,
  VoiceOver and Orca where supported; accessible role/name/state/action,
  events, table header/cell/row navigation and focus restoration.
- Native dialog open/save/cancel/error, text scaling 125–200%, platform
  magnification, high contrast, reduced motion and no focus traps.
- Matched physical release workload input-to-paint, frame times at
  supported 60/120 Hz, CPU/GPU, loaded RSS and peak resources; publish
  methods and limitations, no extrapolation from startup.
- Native installer/package test on intended OS/architectures; license,
  notices, dependency/asset provenance, signed/notarized distribution
  requirements as applicable. Windows x64/ARM64, macOS ARM64, Linux x64
  are initial qualified build targets; other targets require their own
  evidence.
- The lab has actual partial AT evidence; missing Mac AX permissions
  and remaining live reader qualification are not passes. No personal
  data in published traces. Reuse existing Windows interactive harness
  and Linux AT-SPI CI, but do not conflate UIA or AT-SPI with speech.

## Cross-cutting acceptance
Every milestone: strict OpenSpec validation, fmt, Clippy, locked tests,
independent correctness fixtures, applicable native build/run CI, and
explicit limitations. Preserve GPL license and provenance, source
immutability, bounded resources, cancellation, fidelity and fair
benchmark disclosure. Use hosted CI for heavy builds and no private
databases or unapproved distribution.

## Proposed competitive-positioning refinement (pending review)
See `openspec/changes/refine-converter-product-positioning`. Position as the format-neutral local-first migration, inspection and verification utility, not another chess workstation. Preserve M2 scope. At M7 qualify ScidVault SI3/4 before integration and SI5 separately; at M9 evaluate CBVault-approved writer only. M8 shall compare equivalent driver routes with fidelity and resource metrics. Revisit sequencing only after research and owner approval; this is not a new implementation milestone or release promise.
