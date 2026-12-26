# AEC Automation Core

AEC Automation Core (`aec-core`) is planned as a Rust-first toolkit for turning
structural DXF drawings into engineering data, preliminary IS-code checks, and
a bill of quantities, with small Python bridges for IFC, ETABS, and Blender.

The project is in its foundation phase. The current scope and proposed
technology are described in the `prd v1` and `teck stack` working notes.
Those notes are currently untracked local inputs; include them in the
repository before relying on them from another clone. They are not proof that
dependencies, APIs, or engineering calculations have been independently
verified.

## Project guidance

- [`AGENTS.md`](./AGENTS.md) defines the working rules for contributors and
  coding agents.
- [`docs/PROJECT_MEMORY.md`](./docs/PROJECT_MEMORY.md) is the durable project
  context and phase status. Update it when a phase changes decisions, scope, or
  progress.
- [`scripts/install-hooks.sh`](./scripts/install-hooks.sh) installs the
  repository's local Git safety hooks.

Each phase is developed on its own `phase/<NN>-<slug>` branch and submitted
as a pull request to `main`. Agents may push phase branches and open pull
requests, but must never merge a pull request or push directly to `main`.

## Current implementation status

No Rust or Python application code, dependency manifests, or automated test
suite have been created yet. The first implementation phase should establish
and validate the toolchains before building application features.
