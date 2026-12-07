# Coordinated shared logical record API

Conversion calls CBVault directly and writes the same ChessDB logical record type through PlyByte. PGN serialization occurs only at a PGN destination. Existing projection consent and receipt accounting remain mandatory. Archive handling and strict full-fidelity conversion are not qualified.

## Coordination

Development recovery linked to [establish-universal-database-api](https://github.com/itshak/chessdb/tree/2ec6cbd3d61c6aab81bbffdf281bf7ccb6a8a69f/openspec/changes/establish-universal-database-api). Pins ChessDB 159dcd4, CBVault cdef25c and PlyByte 35fbd69; dependency resolution confirms one identity each for ChessDB, GigaChess and both drivers. Formatting passed. Full conversion, desktop and performance gates remain open.
