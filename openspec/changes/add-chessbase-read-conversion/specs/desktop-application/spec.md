## ADDED Requirements

### Requirement: Capability-driven ChessBase workflow
The CLI and desktop SHALL expose only qualified read-only ChessBase routes through the shared conversion core, including source family and coverage diagnostics.

#### Scenario: Source selected
- **WHEN** a supported ChessBase database or archive is selected
- **THEN** show actual format and coverage, available PGN/PlyByte outputs and fidelity limitations, with no ChessBase write option.

#### Scenario: Unsupported source
- **WHEN** a source cannot be converted safely
- **THEN** show a meaningful error and recovery guidance without enabling an unsupported route.

### Requirement: Enlarged-text focus and contrast regression
The desktop SHALL retain readable table headings in dark appearance and reveal keyboard-focused conversion controls at supported text scales.

#### Scenario: Enlarged keyboard workflow
- **WHEN** a user tabs through the conversion workspace at 200 percent text
- **THEN** focused controls are visible in the viewport and the user can complete conversion with the keyboard.

#### Scenario: Dark preview
- **WHEN** a user views the table headings in dark appearance at normal and enlarged text
- **THEN** headings retain readable contrast verified by actual desktop evidence.
