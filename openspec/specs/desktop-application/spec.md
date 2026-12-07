# desktop-application Specification

## Purpose
Define the production GPUI desktop and shared headless CLI user workflows, accessibility expectations and evidence gates.

## Requirements

### Requirement: One production application core
The production desktop SHALL use GPUI Kit and share the same typed inspection, conversion, verification and receipt operations with a headless CLI.

#### Scenario: Equivalent desktop and CLI operation
- **WHEN** identical source, destination policy and driver options are provided through either interface
- **THEN** both use the shared core and produce equivalent logical content and outcome receipts.

### Requirement: Accessible first conversion workspace
The desktop SHALL expose source selection, actual format/driver, bounded preview, destination, fidelity policy, progress, cancellation and verification outcome using keyboard-operable named controls and readable text.

#### Scenario: Conversion runs in the background
- **WHEN** the user starts a conversion
- **THEN** controls remain responsive, progress is available as text and the user can request cancellation without blocking the UI thread.

#### Scenario: Error or unsupported route
- **WHEN** preflight or conversion detects a problem
- **THEN** display a meaningful reason and recovery action without representing unsupported formats as available or losing keyboard access.

### Requirement: Scriptable CLI
The CLI SHALL provide inspection, conversion and verification with documented arguments, structured receipts and meaningful exit status.

#### Scenario: Headless invocation
- **WHEN** a user invokes the CLI without a graphical environment
- **THEN** the workflow runs without GUI dependencies at runtime and returns machine-readable results when requested.

### Requirement: Milestone qualification
The project SHALL demonstrate the real initial workflow with lawful fixtures, native builds and available desktop execution while preserving deferred release qualification gates.

#### Scenario: Development milestone reached
- **WHEN** the initial conversion routes, safety, verification, CLI and desktop tests meet documented acceptance
- **THEN** record M1 evidence and remaining limitations without claiming full release accessibility, performance or package certification.
