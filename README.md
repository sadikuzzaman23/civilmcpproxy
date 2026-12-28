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
to a 1280x720 clay preview using Blender's EEVEE renderer.

**VERIFIED (manual E2E passed)** on Linux with Blender `5.2.0 LTS` (Flatpak
`org.blender.Blender`, build `2026-07-14`, hash `fbe6228777e7`). The test
command was:

```sh
flatpak run --filesystem=host org.blender.Blender --background --python "$PWD/bridges/blender_clay.py" -- "$PWD/out/spec.json" "$PWD/out/preview.png"
```

It exited `0` and saved `out/preview.png` after approximately `8.19s` render
time and `10.10s` total wall clock (`~19.5 MB` Flatpak launcher max RSS).
The visual check showed a 4-storey (G+3) moment frame, 3x4 bay grid (16
columns), beams, clay lighting, plot boundary, and setback overlay cleanly.
The ad-hoc spec used non-overlapping elevations (`0.0 / 3.25 / 6.5 / 9.75`,
height `3.0 m`) and a `(0, 0)` grid on a `12 x 18 m` plot to bypass the known
floating-point storey overlap bug.

Known non-blocking follow-ups in `bridges/blender_clay.py`: strict floating-point
storey overlap needs a `1e-6 m` tolerance, and Blender 6.0 warnings remain for
`material.use_nodes = True` (line ~300) and `world.use_nodes = True` (line ~404).
They are not fixed in this PR.

PENDING for Jitu: Windows ETABS live OAPI verification
(`bridges/etabs_pull.py` -> `etabs_results.json` -> `aec-core compare-etabs`);
confirmed GMDA bye-law setbacks/coverage and exact clause sources in
`rules/gmda_guwahati.json`; and final beam, column, and slab section sizes.
Phase 10 (`aec-core run-all`) is not started.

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
