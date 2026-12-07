# ADR-001 — Desktop toolkit and development qualification
Date: 2026-12-07. Status: accepted for development; release qualification deferred.

## Decision
Use Rust with GPUI Kit 0.12.0 (GPUI-pre 0.3.15) for the production
desktop application. Pin dependencies and retain reproducible lockfiles;
review deliberate upgrades rather than silently floating versions.
Use the qualified GUI compiler 1.100.1 initially. Keep the conversion
core independent of GUI, CLI and storage-specific implementation.
Slint is the preferred native fallback. Retain all four laboratory
workspaces as reference and regression tools; do not build four
production UIs. Tauri and egui are comparison controls, not production
dependencies. Use native file dialogs and keyboard-first accessible
components; prefer existing compatible components rather than a bespoke
widget system. Desktop-first on macOS, Windows and Linux, with no mobile
or browser requirement for the initial product.

## Evidence and limitations
The owner closed the comparative exploration to prioritize product
development. Matched release revision a9475db: 16/16 build combinations,
12/12 physical macOS launches, median GPUI process-tree RSS 74960 KiB
versus Tauri 108112 KiB, Slint 107328 KiB and egui 105520 KiB.
Startup times varied; neither RSS nor startup establishes rendering
performance. Windows ARM64 GPUI, Slint and egui each passed 7/7 initial
UIA/keyboard actions. GPUI exposed a focusable DataGrid and complete
named row labels. GPUI-specific repeat passed 7/7 and NVDA diagnostic
speech dispatch contained four fixture control names. Tauri's initial
assertions were weaker. At final debug revision a514b45 all four
candidates passed 13/13 Linux AT-SPI action/state checks after app and
harness corrections. These are API observations, not full screen-reader
speech certification. See qualification.md and evidence/gui-lab.
Generated aesthetic concepts are not application screenshots or evidence.

## Deferred, not waived
Track remaining work in the roadmap's qualify-production-desktop
milestone. Full real JAWS, NVDA, VoiceOver and Orca workflows;
AX permission, table navigation and announcements; native dialogs and
focus restoration; 125–200% text and OS magnification, contrast and
reduced motion; frame and input-to-paint times, CPU/GPU and loaded
memory; installed package smoke, licensing and distribution. These
remain open acceptance items, not passed tests. Accessibility defects
found during product development must be addressed as they arise.
No public stable release until applicable release gates are passed.
Revisit the toolkit only for concrete, material blockers that cannot
be remediated within reasonable scope. No automatic publication.
