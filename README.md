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

## Audit remediation and v1 constraints

The current remediation scope is v1-only. Structural defaults must not be
invented: DXF parsing requires explicit storeys and material, and BOQ steel
ratios must be provided in `kg/m³`. GMDA rule data must remain unverified until
Jitu confirms exact clause sources and approved setbacks/coverage limits.

Verified seismic citations are IS 1893 (Part 1):2016 Cl. 6.4.2 for
`Ah = (Z/2) * (I/R) * (Sa/g)` and Cl. 7.2.1 for `Vb = Ah * W`. The minimum
base-shear floor in Cl. 7.2.2 / Table 7 is a future v2 enhancement, not a v1
default.

Phase 10 and `aec-core run-all` are deferred and are not part of this audit
remediation.

## Current implementation status

Phase 01 established the pinned Rust toolchain and locked Python bridge
environment. Phase 02 defines the shared engineering JSON schema. Phase 03
adds structural DXF parsing for `STR_GRID`, `STR_COL`, and `STR_BEAM` layers;
Phase 04 adds deterministic setback, seismic base-shear, and preliminary
concrete/axial-load calculations. Phase 05 adds configurable SOR CSV loading,
concrete/steel BOQ calculation, and JSON/CSV export. Phase 06 exposes these
capabilities through an rmcp stdio MCP server with four narrow tools. Phase 07
provides a thin IfcOpenShell bridge for ProjectSpec JSON to IFC4 export.
Phase 08 adds a Windows-only ETABS OAPI extraction bridge and a Rust
`compare-etabs` command for comparing base reactions with the preliminary Rust
base-shear result. The command accepts `--rust-base-shear-kn <value>` and an
optional `--etabs-results <path>` (default `etabs_results.json`). Without a
subcommand, `aec-core` continues to start the MCP stdio server.

ETABS extraction and comparison are decision-support outputs, not engineering
certification. The bridge can be mock-tested on Linux, but live model
validation requires Windows with ETABS installed.

Phase 09 adds `bridges/blender_clay.py`, which renders a ProjectSpec JSON file
to a 1280x720 clay preview using Blender's EEVEE renderer. Run it with Blender
installed:

```sh
blender --background --python bridges/blender_clay.py -- out/spec.json out/preview.png
```

The bridge uses a shared mesh for repeated geometry and marks the plot
boundary and setbacks. A real Blender render and memory measurement are still
required for visual and resource validation.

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
