# Driver roadmap
All independent native Rust drivers must use authoritative ChessDB contracts and GigaChess primitives; permissive licensing, provenance and documented clean-room separation from incompatible upstream source (including AI agents). GPL-compatible official upstream implementations may be used separately within PlyBridge for reference comparison; audit GPLv2-only, AGPL, assets and transitive obligations before distribution. A Rust rewrite is not clean-room; legal review where needed. Preserve attributions and upstream contributions.

| Format | Target (not implemented) |
| --- | --- |
| PGN / gz / zst | read/write |
| CBH, 2CBH, CBV, supported archives | CBVault read; write after qualification |
| PlyByte | native read/write |
| Scid SI4/SI5 | upstream and independent Rust driver |
| En Croissant | pinned DuckDB/AIX and historical versions; upstream and independent driver |
| Ruru .kbdb | version-specific SQLite schema and sidecar indexes |
| Scidb, OCGDB, Chess Assistant, legacy formats | research |
| CTG, Polyglot | separate book module |

Registry: stable driver identity, version, format/schema, read/write/search capabilities, provenance, index requirements, verified consumers. Detect format then select driver explicitly. Compare formats and same-format drivers separately; receipts name driver. Distinguish direct access, index-augmented access (build cost, storage, invalidation), and migration. Never present converted copies as native access. Read-only first, mutation on isolated copies, upstream app reopen and recovery qualification. Evaluate jja, cbh2pgn and existing tools before duplication.
