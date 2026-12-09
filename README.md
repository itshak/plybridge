# PlyBridge

**Your chess data. Any format.** A local-first GPL desktop application and CLI for chess database conversion, inspection, verification and reproducible comparison.

Status: M1 developer-preview foundation accepted at qualified production checkpoint 5e71a0b; M2 ChessBase read conversion is under development; direct native conversion and final driver qualification are not yet accepted. Real PGN/PlyByte conversion, inspection and logical verification are implemented in the shared native core and CLI; the GPUI desktop uses that core. See the [M1 product guide and qualification](docs/m1-product.md) for current evidence and limitations. Not a stable release.

- [Architecture](docs/architecture.md)
- [Product development roadmap](docs/roadmap.md)
- [GUI toolkit decision](docs/gui-decision.md)
- [Benchmark integrity](docs/benchmarks.md)
- [GUI and accessibility lab](docs/gui-lab.md)
- [Driver roadmap](docs/drivers.md)
- [Contributing](CONTRIBUTING.md)
- [Active OpenSpec change](openspec/changes/add-chessbase-read-conversion/proposal.md)

Developed by ForcePly, also the creators of PlyByte and CBVault. GPL-3.0-or-later application code; dependency compatibility must be audited before distribution.

## ForcePly ecosystem

[ForcePly](https://github.com/forceply) develops interoperable chess infrastructure:
[GigaChess Rust](https://github.com/itshak/gigachess-rs) and
[TypeScript](https://github.com/itshak/gigachess) provide chess rules and compact board representations;
[ChessDB](https://github.com/forceply/chessdb) defines shared database contracts;
[CBVault](https://github.com/itshak/cbvault), [PlyByte](https://github.com/forceply/plybyte)
and [ScidVault](https://github.com/forceply/scidvault) provide native database implementations
at their respective published or development stages.
[PlyBridge](https://github.com/itshak/plybridge) is a conversion application in development.
Each project has independent release and qualification criteria.
