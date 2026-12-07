# M2 direct native adoption — development checkpoint

Supersedes the upstream-blocked state in m2-progress.md. The previous
inspection checkpoint remains historical evidence.

- CBVault 0.5.1 development e2106f6355895f8d6dea5d75c926db8a87d226f1:
  original initial board, cancellable native traversal and resolved raw
  annotations; six-platform correctness/fuzz CI 47854891890 passed.
- PlyByte 0.3.0 development e5188aabbff40aedabf433ac7ce674420f8540d3:
  direct native records, catalogue/coverage and committed-prefix import
  receipts. Rust 1.88 strict Clippy passed after compacting the error receipt.
  The predecessor passed local paired conversion tests; revised CI required.
- Published ChessDB 0.2.0 and GigaChess 0.4.1 remain unchanged.

Native CBH and 2CBH conversion uses PlyByte's shared typed record adapter.
PGN is serialized only for a PGN destination; no intermediate PGN is used
to construct a native record. Both CLI and desktop use the same core.
Explicit AllowNativeProjection / --allow-native-projection authorizes
playable-only selection and documented omissions. Strict native conversion
remains refused; complete proprietary metadata fidelity is not claimed.
CBV/CBZ conversion remains unavailable. No ChessBase write route.

Local Linux: all 15 conversion/CLI tests passed against the exact revised
pin, including classic and modern fixtures to both destinations, reopened
logical verification, independent golden variation/comment/NAG assertions,
source family byte preservation, cancellation, and M1 regression tests.
Strict core/CLI Clippy and strict OpenSpec validation passed.
Modern synthetic fixture generator and bytes now mark absent entity
references as absent instead of invalid localized-tag references; no
reader validation was weakened.

Desktop route, consent and receipt UI changes are candidates awaiting
actual cross-platform builds and keyboard/accessibility tests. Native
coverage is included for successful full-source traversal; interrupted
PlyBridge conversions discard staged output and do not claim complete
source coverage. Full real-corpus fidelity, archive/version coverage,
resource/performance characterization and final packaging remain open.
No published versions were modified or new versions released.
