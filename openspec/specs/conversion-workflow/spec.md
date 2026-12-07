# conversion-workflow Specification

## Purpose
Define the shared native inspection, conversion, fidelity, verification and safety contracts for supported chess data formats.

## Requirements

### Requirement: Native dependency and driver identity
The conversion core SHALL use a single pinned compatible authoritative native chess-record contract and report the selected driver and format capabilities.

#### Scenario: Native dependency unavailable
- **WHEN** the required coherent dependency baseline cannot be resolved or qualified
- **THEN** report the integration blocker and do not substitute synthetic production data or a competing chess-record schema.

#### Scenario: Source inspection
- **WHEN** a supported PGN or PlyByte source is opened
- **THEN** report actual detected format, driver identity and capabilities, and a bounded preview without modifying the source.

### Requirement: Real initial conversion routes
The core SHALL support qualified PGN-to-PlyByte and PlyByte-to-PGN conversion to a new destination with bounded streaming, progress and cooperative cancellation.

#### Scenario: Successful conversion
- **WHEN** a valid source and supported policy produce a fully verified staged destination
- **THEN** finalize without replacing an existing path and return a successful receipt.

#### Scenario: Destination collision
- **WHEN** the destination exists, aliases the source or becomes occupied before finalization
- **THEN** refuse replacement and preserve the source and existing destination.

#### Scenario: Cancellation or failure
- **WHEN** cancellation, decoding, writing or verification fails
- **THEN** return a non-success outcome and clean or explicitly report only owned staging without publishing a partial final output.

### Requirement: Explicit fidelity policy
Strict conversion SHALL be default, and compatible conversion SHALL require explicit approval for enumerated supported losses.

#### Scenario: Unsupported data
- **WHEN** required source content cannot be represented
- **THEN** strict conversion fails; compatible conversion proceeds only for explicitly permitted loss categories with accurate counts and bounded examples.

#### Scenario: Unsupported or corrupt source
- **WHEN** parsing or native source validation encounters invalid or unsupported records
- **THEN** report the error and do not silently drop or reinterpret the records.

### Requirement: Native verification and receipts
The core SHALL reopen staged output with the appropriate reader and compare logical content under the chosen policy before finalization; receipts SHALL distinguish observed losses, verification result and terminal status.

#### Scenario: Logical round trip
- **WHEN** a qualified fixture is converted to PlyByte and exported to PGN
- **THEN** independent expected native logical records match the supported content and formatting differences are not presented as data loss.

#### Scenario: Verification mismatch
- **WHEN** reopened destination content differs beyond explicitly approved losses
- **THEN** conversion fails and the receipt identifies the mismatch without claiming a completed output.
