# development-qualification Specification

## Purpose
Ensure reproducible development, independent GUI evidence, explicit accessibility release gates and fair benchmark reporting. Record the accepted GPUI Kit development decision without treating deferred production qualification as passed.

## Requirements

### Requirement: Reproducible development
The project SHALL validate specifications and run correctness checks on the core.

#### Scenario: Push or PR
- **WHEN** code is submitted
- **THEN** CI runs checks and reports their status.

### Requirement: Independent GUI candidate evidence
The project SHALL compile candidates independently and distinguish compilation from runtime and workload parity.

#### Scenario: Candidate compiles
- **WHEN** compilation succeeds
- **THEN** only the compilation gate is passed.

### Requirement: Accessibility
The production GUI SHALL pass real assistive-technology and keyboard workflows.

#### Scenario: Assistive technology unavailable
- **WHEN** a required test environment is unavailable
- **THEN** record blocked, not passed.

### Requirement: Fair benchmark evidence
The project SHALL disclose affiliations and publish complete reproducible comparable results.

#### Scenario: Unsupported query
- **WHEN** equivalent semantics cannot be executed
- **THEN** mark unsupported rather than a measured performance win.

### Requirement: Development toolkit selection
The production desktop application SHALL use GPUI Kit as the selected
development toolkit, with an independent shared conversion core.
Comparative probes SHALL remain available as laboratory tools.

#### Scenario: Product development starts before complete release qualification
- **WHEN** the owner accepts the comparative evidence and defers remaining qualification
- **THEN** development may proceed with GPUI Kit, and deferred tests remain open release gates with explicit evidence status.
