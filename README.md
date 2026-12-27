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

Phase 01 established the pinned Rust toolchain and locked Python bridge
environment. Phase 02 defines the shared engineering JSON schema. Phase 03
adds structural DXF parsing for `STR_GRID`, `STR_COL`, and `STR_BEAM` layers;
Phase 04 adds deterministic setback, seismic base-shear, and preliminary
concrete/axial-load calculations. Phase 05 adds configurable SOR CSV loading,
concrete/steel BOQ calculation, and JSON/CSV export. Phase 06 exposes these
capabilities through an rmcp stdio MCP server with four narrow tools. Add Rust
dependencies only when their implementation phase first uses them, and validate
each layer before proceeding.

## Toolchain setup

Install `rustup` and `uv`, then run these checks from the repository root:

```sh
cargo check
cargo test
cd bridges
uv sync --locked
uv run --locked python -c "import ifcopenshell; print(ifcopenshell.version)"
```

`rust-toolchain.toml` pins the Rust toolchain. The bridge Python version and
dependencies are pinned by `bridges/.python-version` and `bridges/uv.lock`.
The `comtypes` dependency is Windows-only; ETABS integration must be validated
on Windows with ETABS available.
