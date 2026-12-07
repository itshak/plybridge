## MODIFIED Requirements

### Requirement: Native dependency and driver identity
The conversion core SHALL use a single pinned compatible authoritative native chess-record contract and report the selected driver and format capabilities.

#### Scenario: Native dependency unavailable
- **WHEN** the required coherent dependency baseline cannot be resolved or qualified
- **THEN** report the integration blocker and do not substitute synthetic production data or a competing chess-record schema.

#### Scenario: Source inspection
- **WHEN** a supported PGN, PlyByte or ChessBase source is opened
- **THEN** report actual detected format, driver identity and capabilities, and a bounded preview without modifying source data.

## ADDED Requirements

### Requirement: Read-only ChessBase conversion
The shared conversion core SHALL support qualified CBVault read paths directly to new PGN and PlyByte outputs, preserving the existing safety and verification contracts.

#### Scenario: Qualified ChessBase database or archive
- **WHEN** an explicitly supported CBH, 2CBH or CBV/CBZ source is opened with all required companion data
- **THEN** detect the actual format/version, inspect bounded native records and report coverage and supported destinations.

#### Scenario: Missing or unsupported data
- **WHEN** source files are missing, corrupt, encrypted, unsupported or coverage cannot be established
- **THEN** report the reason and refuse any unsupported conversion without claiming complete coverage.

#### Scenario: Direct native conversion
- **WHEN** a qualified ChessBase source is converted to PlyByte
- **THEN** use shared native playable records and representable attributes without a mandatory PGN intermediate.

#### Scenario: Source family preservation
- **WHEN** conversion succeeds, fails or is cancelled
- **THEN** preserve the original source family/archive, never replace existing destinations, and clean or explicitly report only owned staging.

### Requirement: Explicit ChessBase record coverage and verification
The conversion core SHALL report source coverage, record kinds, omissions and destination verification with exact counts where known and explicit unknowns otherwise.

#### Scenario: Unsupported record kind or field
- **WHEN** a source record or field cannot be represented in the destination
- **THEN** strict mode refuses publication; compatible mode permits only explicitly authorized enumerated losses with exact accounting and bounded examples, otherwise refuses publication.

#### Scenario: Verified output
- **WHEN** staged output has been reopened
- **THEN** compare expected logical content and counts against actual output and allow publication only for equal content after approved projections.
