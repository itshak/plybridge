## Context
Exploration complete; GPUI Kit selected for development on 2026-12-07. Remaining release qualification is deferred to qualify-production-desktop, not waived.

## Goals / Non-Goals
Reproducible build and actual desktop qualification, not shipping a converter or deciding on compile times.

## Decisions
Use independent candidate workspaces, shared lazy synthetic model, hosted CI, pinned versions, public reports. Stage 1 minimal probes; stage 2 equal table, async tasks, chart, board and accessibility flows. Actual AT is mandatory. See docs/gui-lab.md and docs/benchmarks.md.

## Risks / Trade-offs
Dependency MSRV, pre-1.0 changes, packaging and real screen-reader support. Time-box and fall back if necessary.
