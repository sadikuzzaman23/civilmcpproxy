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
| 00 | Repository guidance, durable project memory, and local Git safeguards | In progress |
| 01 | Rust workspace and Python bridge toolchain | Not started |
| 02 | Shared engineering JSON schema | Not started |
| 03 | Structural DXF layers and parser | Not started |
| 04 | Deterministic preliminary IS-code calculations | Not started |
| 05 | BOQ and configurable local SOR rates | Not started |
| 06 | Rust MCP server | Not started |
| 07 | IFC/BIM Python bridge | Not started |
| 08 | ETABS OAPI validation bridge | Not started |
| 09 | Low-RAM Blender visualization bridge | Not started |
| 10 | End-to-end integration and release checks | Not started |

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

At foundation setup, the repository had only a minimal README tracked and no
application code, dependency manifests, test suite, or CI configuration. The
project brief and stack notes are present as local working notes named above.
Reassess this baseline as implementation proceeds; do not assume checks exist
until they are added and run.

## Next step

Begin Phase 01 on a fresh phase branch from the latest `main`. Confirm Rust and
Python tooling and dependency availability, create the workspace/environment
with reproducible dependency configuration, and run the phase's build and test
checks. Resolve package/API discrepancies against authoritative sources before
pinning versions.
