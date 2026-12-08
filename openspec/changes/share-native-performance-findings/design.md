# Design

ScidVault measured real scoped event first page 217.188→13.001 µs after one-time handle-level preparation (269.169 µs, 42,272 bytes, 1339 records). Application adapters should reuse immutable native database handles across short read scopes, not reopen/rebuild for each request. Audit existing M2 implementation first. Measure direct canonical ChessDB record streaming, reusable scratch, cancellation, fidelity receipts, native output staging and independent reopen. No PGN intermediary, duplicate game model, unsupported writer or SCID5 capability by implication. Separate preparation, open, transfer and reopen latency and resource usage. Wait for qualified official dependencies.

## Acceptance
Inspect existing implementation first. Use equivalent operations, independent semantic/error parity, pinned revisions, same runner/compiler, A/A and paired A/B median/p95, allocations/RSS, build versus steady state. Reject credible regressions. Update this WIP with new findings, applicability and disposition; do not mark complete without evidence and owner acceptance.

[ScidVault native performance report, 609d077](https://github.com/forceply/scidvault/blob/609d07720d64ffd145c8c6f5e4ff24432c1eb3d2/docs/qualification/native-performance-refinement.md), [SI5 isolated castling research, adeb387](https://github.com/forceply/scidvault/blob/adeb387f08781adf7584dd795cb3b0532b6caff1/docs/qualification/scid5-disposition.md), [independent conformance 48014570927](https://github.com/forceply/scidvault/actions/runs/48014570927).

## 2026-12-08 incremental findings (WIP)

F08: first million-game Lichess→official SCID4 corpus import failed before timing. SCID4 has a distinct-site limit of 524,287; unique game URLs are a likely cause, not yet independently confirmed. The benchmark-only projection normalizes Site to the provider URL, records every changed row, retains original and projected digests and preflights all name-table widths. Use this same projected input for any matched cross-format benchmark. Do not normalize production conversions silently: retain explicit representability preflight and loss reporting, refuse unapproved transformations.

Origin and status: https://github.com/forceply/scidvault/blob/38fd0b9fd371a4f07b04ffd58b2b10f43d80d6e5/docs/qualification/cross-library-performance-ledger.md
