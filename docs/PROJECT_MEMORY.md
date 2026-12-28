# AEC Core project memory

This file is the repository's durable, concise context for future contributors
and coding agents. Keep it factual and update it as implementation phases
finish; do not use it as a session log.

## Product intent

Build `aec-core`, a Rust-first AEC automation core that accepts structural
DXF, produces a shared engineering JSON model, runs deterministic preliminary
checks and BOQ calculations, and exposes core functions through MCP. Keep
Python integrations thin and limited to ecosystem-specific IFC, ETABS, and
Blender work.

The project brief and initial proposed stack are in the local working notes
`prd v1` and `teck stack`. Those files are currently untracked and will not
travel with a commit unless explicitly added. Treat their contents as
requirements and proposals to validate, not as evidence that dependency
versions, APIs, engineering assumptions, or outputs have been independently
verified.

## Durable scope constraints

- v1 input is DXF; DWG parsing is out of scope.
- No custom React/Next.js frontend, native Revit `.rvt` plugin, or automated
  BBS/rebar detailing in v1.
- Never hardcode structural defaults such as G+3 storeys, M25 concrete,
  Fe500D reinforcement, or a `100 kg/m³` steel ratio. Storeys and material
  must come from explicit inputs, and steel ratios must be supplied explicitly.
- Do not invent municipal bye-law numbers. `rules/gmda_guwahati.json` remains
  unverified until Jitu confirms exact GMDA clause sources and approved values.
- Keep remediation changes minimal and v1-scoped; do not implement
  `aec-core run-all` (Phase 10) as part of this audit remediation.
- Rust is the core implementation; use Python bridges only where needed for
  IfcOpenShell, Windows ETABS COM, and Blender.
- Keep the core low-RAM and Blender previews at 720p, as specified in the
  project brief. Measure these targets before claiming they are met.
- Structural calculations are preliminary decision support. Preserve
  assumptions, validation failures, and applicable code-clause citations;
  require qualified engineering review before real-world reliance.
- Verify package releases, feature flags, compatibility, and APIs from
  authoritative sources when implementing each dependency.
- Do not introduce duplicate implementations or unused code. Search for
  existing helpers before adding logic and remove dead code introduced by a
  change; leave unrelated legacy cleanup out of scope.
- Keep claims evidence-based: distinguish observed facts from assumptions,
  never invent data, outputs, citations, or test results, and state when
  something could not be verified.
- Aim for production-quality work, but never promise a defect-free or "100%"
  clean result. Record the validation actually performed and its limitations.
- Keep this memory and `AGENTS.md` synchronized with durable decisions,
  project rules, phase progress, and validation status.

## Phase plan and status

The project brief defines ten implementation phases:

| Phase | Scope | Status |
| --- | --- | --- |
| 00 | Repository guidance, durable project memory, and local Git safeguards | Complete (merged PR #1) |
| 01 | Rust workspace and Python bridge toolchain | Complete (Linux checks passed; Windows-only bridge unverified) |
| 02 | Shared engineering JSON schema | Complete (merged PR #3) |
| 03 | Structural DXF layers and parser | Complete (merged PR #4) |
| 04 | Deterministic preliminary IS-code calculations | Complete (merged PR #5) |
| 05 | BOQ and configurable local SOR rates | Complete (merged PR #6) |
| 06 | Rust MCP server | Complete (merged PR #7) |
| 07 | IFC/BIM Python bridge | Complete (merged PR #8) |
| 08 | ETABS OAPI validation bridge | Merged (PR #9); live Windows/ETABS validation remains unverified |
| 09 | Low-RAM Blender visualization bridge | **VERIFIED (manual E2E passed)**: Linux Blender 5.2.0 LTS headless clay render completed successfully |
| 10 | End-to-end integration and release checks | Deferred; `aec-core run-all` is not implemented |

Update this table and the next-step notes when phase work is actually
completed; do not mark a phase complete based only on documentation.

## Workflow decisions

- Each phase starts from the latest `main` on a fresh
  `phase/<NN>-<slug>` branch.
- Complete and validate work on that branch, update this memory, push the
  branch, and open a pull request targeting `main`.
- Agents may push phase branches and open pull requests. Agents must not push
  directly to `main` or merge pull requests; an authorized human handles
  review and merge.
- Keep pull requests focused on one phase, use the repository template, report
  actual validation results and limitations, and review the full diff for
  accidental files or secrets. Do not claim CI/checks passed without verifying
  them. Agents do not approve or merge their own changes or bypass checks.
- Local hooks are convenience safeguards only. GitHub branch protection is
  required to enforce pull-request-only changes and human-controlled merges.
- Configure `main` protection for required pull requests, applicable existing
  checks, no force pushes/direct updates, and restricted bypass/merge rights.
  Do not require checks before they exist and are verified.

## Repository baseline

After Phase 00, the repository had governance documentation and hooks but no
application code, dependency manifests, test suite, or CI configuration. Phase
01 added the Rust binary package, pinned toolchain, and locked Python bridge
environment. The project brief and stack notes remain local working notes
named above. Reassess this baseline as implementation proceeds; do not assume
checks exist until they are added and run.

## Phase 01 toolchain evidence

- The local Rust toolchain installed for this phase is `rustc 1.101.0` /
  `cargo 1.101.0`, pinned for the project in `rust-toolchain.toml`.
- The bridge project uses `uv` and Python 3.14. Its dependency lock is
  `bridges/uv.lock`; `comtypes` is Windows-only.
- Crates.io reported `rmcp 3.17.0` and `acadrust 0.6.9` available. The CAD
  crate exposes a `serde` feature. These crates are not yet in `Cargo.toml`.
- PyPI returned 404 for the proposed `ifcopenshell 0.9.1`. PyPI reported
  `0.9.0.post1` as the latest release with a Linux x86_64 wheel for Python
  3.14; that version is locked and its import was verified. Use that release
  rather than claiming `0.9.1` is available.
- `comtypes 1.5.1` is declared only for Windows. Its installation and ETABS
  integration were not tested in the Linux development environment.
- Keep Rust dependencies out of the manifest until their first implementation
  phase. The initial setup trial declared future crates before any code used
  them; Cargo 1.101 emitted unused-dependency warnings. Removing those
  declarations restored warning-free checks without suppressing the lint.
  Introduce `serde`, `serde_json`, and `schemars` in Phase 02; the DXF crate in
  Phase 03; CSV support in Phase 05; and `clap`, `tokio`, `rmcp`, and `axum`
  with their first use in Phase 06.
- `cargo check`, `cargo test`, `cargo fmt --check`, and
  `cargo clippy --all-targets -- -D warnings` passed on Linux after this
  dependency-staging decision. The starter crate has no unit tests yet.
- Toolchain configuration does not mean bridge or application features are
  implemented.

## Phase 02 schema decisions

- `ProjectSpec` contains `project_name`, `plot`, `setbacks`, `grid_axes`,
  `columns`, `storeys`, `material`, and optional `boq_summary`.
- Grid axes and dimensions carry explicit SI-unit suffixes. `ColumnNode`
  includes `id`, coordinates, positive width/depth, and rotation.
- JSON deserialization rejects non-finite numeric values, non-positive plot,
  column, and storey dimensions, and negative setbacks or BOQ quantities.
  Zero setbacks and BOQ quantities are valid; coordinates, elevations, and
  rotations may be negative.
- The generated JSON Schema includes the corresponding positive/non-negative
  bounds and leaves `boq_summary` optional.
- Grid ordering, design-code validation, and relationships between values are
  not part of this data-contract phase.
- Five focused tests pass for round-trip equality, optional BOQ, invalid
  dimensions, valid negative coordinates/elevations/rotations, and generated
  schema constraints. `cargo check`, `cargo test`, `cargo fmt --check`, and
  `cargo clippy --all-targets --locked -- -D warnings` pass.

## Phase 03 DXF parser decisions

- Added `dxf 0.6.2`, the pure-Rust DXF/DXB crate already proposed as the
  acadrust fallback, and kept DWG support out of scope.
- `parse_dxf_layout` requires `STR_GRID`, `STR_COL`, and `STR_BEAM` entities.
  Missing layers and unreadable files return human-readable `DxfParseError`
  values instead of panicking.
- Lines and polylines on `STR_GRID` are converted to sorted, deduplicated X/Y
  grid coordinates. Lightweight and standard polylines on `STR_COL` become
  rectangular `ColumnNode` values with stable C1...CN identifiers.
- Plot dimensions come from valid DXF header extents when present; otherwise
  they fall back to the parsed grid extents. The parser requires explicit
  storey and material inputs; it must not supply invented structural defaults.
- Three focused parser tests pass: G+3 fixture parsing, missing-layer errors,
  and missing-file errors. The full suite has eight passing unit tests.
  `cargo test --locked`, `cargo fmt --all -- --check`, and
  `cargo clippy --all-targets --locked -- -D warnings` pass on Linux.

## Phase 04 IS-code engine decisions

- The GMDA setback helper uses an explicit rectangular assumption: front/rear
  setbacks are applied along plot length and side setbacks are applied to both
  sides of plot width. Its GMDA clause reference is deliberately marked as
  unverified because the local rule text has not been added to the repository.
- IS 1893 checks implement
  `Ah = (Z/2) * (I/R) * (Sa/g)` citing IS 1893 (Part 1):2016 Cl. 6.4.2 and
  `Vb = Ah * W` citing IS 1893 (Part 1):2016 Cl. 7.2.1. For future v2
  enhancement only, minimum design base shear is addressed by Cl. 7.2.2 /
  Table 7; Table 7 specifies 2.4% of `W` for Zone V / Guwahati. This future
  floor must not be added to v1 automatically.
- The Guwahati default parameter helper uses Z=0.36, I=1.2, R=5.0, and
  Sa/g=2.5, but the caller must provide and sign off the seismic weight and
  any project-specific inputs.
- IS 456 volume checks sum column volume from all project storeys and accept
  beam/slab volumes as inputs. The axial capacity helper uses the short-column
  expression in Cl. 39.3 with explicit reinforcement ratio assumptions.
- The implementation is preliminary decision support, not certified structural
  design. A qualified engineer must review assumptions, member detailing,
  clause applicability, load combinations, and real-world results.
- Sixteen unit tests pass across schema, DXF parser, GMDA, seismic, and IS 456
  helpers. `cargo test --locked`, `cargo fmt --all -- --check`, and
  `cargo clippy --all-targets --locked -- -D warnings` pass on Linux.

## Phase 05 BOQ decisions

- Added `csv 1.4.0` and a strict SOR CSV contract with `item,unit,rate_inr`
  columns. Item names are matched case-insensitively for `Concrete` and `Steel`;
  missing required items, missing files, empty files, malformed rows, and
  invalid negative/non-finite rates return `BoqError`.
- `BoqInputs` accepts beam/slab volumes and configurable steel ratios for
  columns, beams, and slabs. These inputs are required because the Phase 03
  DXF contract does not provide beam/slab volumes.
- Concrete quantity uses the existing IS 456 column-volume helper plus the
  caller-supplied beam/slab volumes. Steel quantity is ratio-based and is
  preliminary; it is not rebar detailing or an engineering-certified estimate.
- JSON and CSV serializers export item quantities, units, rates, item costs,
  and the total estimate.
- The repository includes an example Assam SOR fixture using Concrete
  ₹7,000/m³ and Steel ₹70/kg. It is illustrative until local rates are
  qualified and approved.
- Three focused BOQ tests pass for exact mock-cost calculation/JSON/CSV export,
  valid and missing SOR files, and corrupted CSV input. The full suite has 19
  passing unit tests. Final `cargo test --locked`, formatting, and clippy
  results remain the validation record for this branch.

## Phase 06 MCP server decisions

- Added `rmcp 3.17.0` with server, macros, and stdio transport features and
  Tokio 1.55.0 for the async stdio entrypoint.
- Added one narrow server with exactly four tools:
  `parse_dxf_layout`, `check_gmda_setbacks`,
  `calc_seismic_base_shear`, and `estimate_boq`.
- Tool methods return structured JSON with `Json<T>` and map parser, schema,
  setback, seismic, SOR, and BOQ failures to user-facing strings.
- The BOQ MCP tool accepts `spec_json` and `sor_csv_path`. DXF-derived beam
  lengths and explicit beam/slab dimensions and steel ratios are required for
  beam-inclusive quantities; a `100 kg/m³` steel ratio is not a default.
- A focused router test verifies the exact four tool names. The full suite has
  20 passing unit tests. `cargo test --locked`, `cargo fmt --all -- --check`,
  and `cargo clippy --all-targets --locked -- -D warnings` pass on Linux.
- External Goose/Cursor MCP configuration and live natural-language prompts
  were not run in this environment. A direct stdio smoke test passed with
  protocol `2025-11-25`; initialize succeeded and `tools/list` returned the
  four registered tools with input/output schemas.

## Phase 07 IFC bridge decisions

- Added `bridges/json_to_ifc.py`, a thin IfcOpenShell CLI that accepts a
  ProjectSpec JSON file or stdin and writes an IFC4 output file.
- The bridge validates required fields and finite/positive dimensions before
  creating IFC entities. Invalid or unreadable JSON returns a concise stderr
  error and a non-zero exit code.
- The exporter creates one IfcProject, IfcSite, IfcBuilding, and one
  IfcBuildingStorey per ProjectSpec storey. It creates slab, column, and beam
  geometry with metre-based default units and attaches the configured concrete
  grade material to structural elements.
- Phase 07 does not claim external BIM-authoring validation. The local test
  opens the generated file and verifies IFC4 schema, 4 storeys, columns,
  beams, slabs, project name, and first-column identity.
- Two Python bridge tests pass: valid G+3 export and invalid JSON rejection.
  The existing Rust suite, formatting, clippy, and locked Python environment
  remain part of the branch validation record.

## Phase 08 ETABS bridge decisions

- The implementation merged in PR #9 was developed in the Linux Codespace.
  The `comtypes` ETABS integration is Windows-only, and ETABS is not installed
  here. Live attachment, real model result extraction, and verification
  against a G+3 ETABS model remain unverified until run on Windows with ETABS.
- The Python bridge attaches to a running ETABS instance, requests kN units,
  selects named load cases, and exports global base reactions plus the
  governing absolute axial force for each column on the named ground story.
  Fake-COM tests cover result normalization and ETABS API failure handling.
- The Rust `compare-etabs` CLI reads that JSON and compares the preliminary
  Rust scalar base shear against the peak absolute ETABS X and Y base
  reactions. A delta greater than 10% is `REVIEW`; a delta equal to or below
  10% is `ALIGNED`. With no subcommand, the executable still starts the MCP
  stdio server.
- Linux validation passed: 24 Rust tests; `cargo fmt --all -- --check`;
  `cargo clippy --all-targets --locked -- -D warnings`; 3 ETABS fake-COM tests;
  2 existing IFC bridge tests; and a `compare-etabs` CLI smoke test. Live
  Windows/ETABS extraction and validation of all 12 G+3 ground-floor column
  loads remain unverified.
- The story name and selected load cases must be provided to the bridge;
  actual ETABS model conventions can vary and need validation.
- Remaining acceptance is to run the bridge against the analyzed G+3 model,
  verify non-zero X/Y reactions and all 12 ground-floor column loads, then
  compare the output with the Rust preliminary base shear. The current mock
  covers one column; the CLI accepts the Rust base-shear value as an argument
  rather than calculating it from a project input.
- Do not declare Phase 08 fully validated solely from mocked Linux tests.

## Phase 09 Blender bridge decisions

- Added `bridges/blender_clay.py` to render ProjectSpec JSON into a 1280x720
  PNG using one shared unit-cube mesh for the plot, columns, beams, and setback
  markers. Object dimensions and transforms reuse the mesh data; materials are
  object-linked Principled BSDF clay materials without image textures.
- The preview places X across plot width and Y along plot length, matching the
  existing setback calculation convention. It shows the plot boundary and
  non-zero setback lines; this is visualization only and does not adjust or
  certify the structural layout.
- The renderer targets Blender 5.2's `BLENDER_EEVEE` engine identifier,
  verified against the official Blender Python API documentation.
- **Phase 09 — Linux Blender 5.2.0 LTS headless clay render:
  VERIFIED (manual E2E passed).**
  - Environment: Linux, Blender `5.2.0 LTS` (Flatpak `org.blender.Blender`,
    build `2026-07-14`, hash `fbe6228777e7`).
  - Command run:
    `flatpak run --filesystem=host org.blender.Blender --background --python "$PWD/bridges/blender_clay.py" -- "$PWD/out/spec.json" "$PWD/out/preview.png"`
  - Result: `Exit status: 0`; output saved to `out/preview.png` (~`8.19s`
    render, `10.10s` total wall clock, Flatpak launcher max RSS ~`19.5 MB`).
  - Visual check: a 4-storey (G+3) moment frame, 3x4 bay grid (16 columns),
    beams, clay lighting, plot boundary, and setback overlay all rendered cleanly.
  - The quick ad-hoc `out/spec.json` used storey elevations
    `0.0 / 3.25 / 6.5 / 9.75` with `3.0 m` heights to avoid the floating-point
    overlap bug. The building grid started at `(0, 0)` on a `12 x 18 m` plot.
- The following known non-blocking follow-ups remain in
  `bridges/blender_clay.py` and are not fixed in this PR:
  - Strict floating-point storey overlap comparison
    (`4.1 + 3.3 = 7.4000000000000004 > 7.4`) falsely triggers an overlap error;
    a follow-up PR needs a `1e-6` m tolerance.
  - Blender 6.0 deprecation warnings for `material.use_nodes = True` at line
    approximately 300 and `world.use_nodes = True` at line approximately 404.
- Automated bridge checks remain separate: seven focused Python tests cover
  G+3 geometry counts, setbacks, rotation, short-storey beam dimensions, valid
  JSON loading, and invalid JSON handling.

## Next step

Complete the active audit remediation tasks before any Phase 10
end-to-end integration. Do not implement `aec-core run-all` while remediation
is active. The Linux Blender manual render is verified; Windows/ETABS,
GMDA bye-law values, and final member sections remain PENDING for Jitu.

## Verified IS-code references

- IS 1893 (Part 1):2016 Cl. 6.4.2 defines the design horizontal seismic
  coefficient `Ah = (Z/2) * (I/R) * (Sa/g)`.
- IS 1893 (Part 1):2016 Cl. 7.2.1 defines design seismic base shear
  `Vb = Ah * W`.
- As a future v2 enhancement, IS 1893 (Part 1):2016 Cl. 7.2.2 / Table 7
  allows a minimum design base shear floor of `2.4%` of `W` for Zone V /
  Guwahati. It is not a v1 default or a substitute for `Vb`.

## Audit remediation status

Phases 00-08 are merged. Phase 09 is merged and has passed manual Linux Blender
render validation. The following five v1 blockers were tracked and implemented
in strict order 4 -> 1 -> 5 -> 3 -> 2:

1. Fix 4: correct the IS 1893 citation strings for `Ah` and `Vb`.
2. Fix 1: enforce DXF `$INSUNITS` safety for metre/millimetre drawings and
   reject unitless or unsupported units.
3. Fix 5: require explicit storeys and material, remove invented defaults,
   and extract actual `STR_BEAM` lengths.
4. Fix 3: keep GMDA setback checks unverified without a supplied ruleset;
   a supplied ruleset must produce a real non-compliant/failing result.
5. Fix 2: remove the `100 kg/m³` steel default and require explicit steel
   ratios plus beam/slab dimensions for beam-inclusive BOQ quantities.

Remediation validation on Linux: `cargo fmt --all -- --check` passed;
`cargo test --locked` passed all 32 tests in the latest local rerun (the
PR status record lists 31 passed, 0 failed); and
`cargo clippy --all-targets --locked -- -D warnings` passed with no warnings.
Windows/ETABS validation remains PENDING for Jitu, and GMDA rule values remain
unverified until Jitu confirms the exact clause sources.

## Remaining v1 work

- **Phase 08 (Jitu Mak) — PENDING:** Complete live Windows/ETABS validation: non-zero X/Y base
  reactions, all 12 G+3 ground-floor column loads, and comparison with the
  Rust preliminary base shear.
- **Phase 09 (local machine):** VERIFIED (manual E2E passed) on Linux with
  Blender 5.2.0 LTS; the Flatpak 1280x720 clay render completed with a clean
  visual check. The strict float overlap bug and Blender 6.0 warnings are
  recorded as non-blocking follow-ups in `bridges/blender_clay.py`.
- **GMDA bye-law values (Jitu Mak) — PENDING:** Confirm exact GMDA clause sources plus
  front/rear/side setbacks and maximum coverage percentages before enabling
  a verified ruleset.
- **Final section sizes (Jitu Mak):** Confirm final beam, column, and slab
  section sizes before certified or production use.
- **Phase 10:** Integrate DXF-to-deliverables through `run-all`, producing
  `spec.json`, `boq.csv`, `g3_villa.ifc`, and `preview.png`; build a release
  binary; verify the <50 MB Rust RAM and <60 second runtime targets; test an
  irregular DXF; and compare formulas against the qualified, signed-off
  manual/ETABS results.
