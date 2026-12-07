# Desktop accessibility and interaction qualification

Apply the same test cases to each candidate. Initial minimal windows can only exercise A01–A03; all other cases await feature parity. Real desktop and actual assistive technology are required for a release pass. Linux virtual-display checks are smoke tests, not proof of real AT or performance.

| ID | Workflow | Expected outcome |
| --- | --- | --- |
| A01 | Launch and focus | Window named, initial focus logical and announced |
| A02 | Tab/Shift+Tab | Visible focus, no trap, controls correctly named |
| A03 | Enter/Space on test button | Operates once; result announced and visible |
| A04 | Open source / dismiss dialog | Keyboard accessible file selection, focus restored |
| A05 | Navigate virtual table | Row/column identity, headers, selection and offscreen access |
| A06 | Sort/filter | Correct state, stable selection, useful announcement |
| A07 | Run synthetic operation | Nonblocking UI, throttled understandable progress |
| A08 | Cancel | Keyboard action, bounded stop, outcome announced |
| A09 | Error | Accessible error reason and recovery, no focus loss |
| A10 | Compare | Accessible workload selector, results table equivalent to chart |
| A11 | Preview game | Orientation, square/piece and move descriptions without sight |
| A12 | Export result | Native dialog, successful status and error recovery |
| A13 | Scaling and contrast | 125–200%, text enlargement, high contrast, visible focus |
| A14 | Magnification | Stable focus and mouse tracking, no inaccessible clipped control |
| A15 | Reduced motion | No required animation, no flashing or disrupted focus |

Run with keyboard only and real VoiceOver on macOS, NVDA and JAWS on Windows, and Orca on Linux where supported. Separately inspect UIA, AX and AT-SPI roles, names, values, states, actions, focus and events. Record spoken output and reproduction steps. Test packaged binaries before any release. For each result record candidate/version, git SHA, OS/architecture, renderer, display/scaling, AT/version, exact steps, expected vs actual, pass/fail/blocked, trace or artifact. Do not record personal data; use synthetic fixtures.

A failure must be triaged to app, component kit, framework, accessibility bridge or platform. Maintain minimized repro, issue/upstream patch where warranted, and regression test. Unsupported or untested is blocked. No aggregate speed score can outweigh mandatory accessibility gates.

## Automated desktop smoke (Windows)
Use scripts/windows/desktop-smoke.ps1 in an interactive desktop, serially,
with the exact CI binary and separate evidence JSON for each reader and
candidate. This borrows the AllAloud JAWS reference method (FSAPI
ClearSpeechHistory, CopySpeechHistoryToClipboard, sentinel, foreground
guard). The script refuses a preexisting running JAWS or NVDA session.
It launches the selected installed reader, checks UIA control roles/names
and focus, sends Enter only to the confirmed probe foreground window,
and checks post-action UIA evidence. JAWS captures actual speech-history
text for the focus action after a synthetic round-trip check. NVDA debug
log matches are diagnostic, not authoritative speech assertions.
A successful window or automation transport is not an accessibility pass.
Test in an interactive logged-in session, never session 0. Do not install
or reconfigure readers, modify licenses, or upload unrelated speech.
Review actual reports and repeat with direct reader navigation before
marking A01–A15 passed. Use isolated desktops and release artifacts for
final qualification.
