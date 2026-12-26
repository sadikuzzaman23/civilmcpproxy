# Agent and contributor instructions

## Rule #1: Follow project rules and protect quality

- Follow the repository instructions and keep this guidance and
  `docs/PROJECT_MEMORY.md` accurate whenever work changes project scope,
  decisions, phase status, or validation results. If instructions conflict or
  cannot be followed, stop and explain the conflict instead of silently
  ignoring a rule.
- Aim for production-quality, maintainable work. Never claim the project or a
  change is "100% clean" or defect-free; report the checks performed and their
  limits honestly.

## Project boundaries

- Read [`docs/PROJECT_MEMORY.md`](docs/PROJECT_MEMORY.md) and the relevant
  project brief before starting a phase.
- Keep v1 within the agreed scope: DXF input, a Rust core, and thin Python
  bridges only where Rust lacks the required ecosystem support. Do not add a
  custom web frontend, native Revit plugin, DWG parsing, or automated
  reinforcement detailing without an explicit scope change.
- Treat dependency versions and capabilities in the project notes as proposed
  until checked against authoritative package documentation and a build.
- Keep engineering calculations deterministic, cite the applicable code
  clauses, report assumptions and validation errors, and do not present
  preliminary outputs as certified engineering. Calculation behavior requires
  review and sign-off by a qualified engineer.
- Do not add duplicate or unused code. Search for existing implementations
  and shared helpers before adding logic; reuse them when appropriate, and
  remove dead code introduced by your change. Avoid unrelated cleanup of
  pre-existing code.
- Never guess or fabricate facts, outputs, test results, citations, or
  dependency behavior. Base claims on inspected code, command results, or
  authoritative sources. Clearly label assumptions and uncertainty; if
  required information is unavailable, say so and ask rather than inventing it.
- Preserve existing user files and unrelated work. Make small, scoped changes
  and update directly related documentation.

## Phase, branch, and pull-request workflow

1. Work on exactly one project phase at a time. Start each phase from the
   latest `main` on a fresh branch named `phase/<NN>-<slug>` (for example,
   `phase/01-project-initialization`); never reuse a completed phase branch.
2. Build and run the phase's defined checks before declaring it complete. If a
   required check cannot run, state why and leave the phase unverified.
3. Update `docs/PROJECT_MEMORY.md` with durable decisions, completed work,
   validation results, and the next phase.
4. Push only the phase branch and open a pull request targeting `main`.
   Agents may push their phase branches and create or update pull requests.
5. Never push directly to `main`, merge a pull request, or otherwise land
   changes on `main`. Stop after opening/updating the pull request and leave
   review and merge to an authorized human.

Repository hooks provide local safeguards, not authoritative access control.
The repository owner should protect `main` in GitHub by requiring pull
requests, prohibiting direct pushes and force pushes, and restricting who can
merge. Do not claim these server-side settings are active unless verified.

## GitHub pull-request quality

- Keep each pull request focused on one phase and target `main`. Do not mix
  unrelated cleanup, generated artifacts, or drive-by refactors into it.
- Use the repository pull-request template. Explain the problem and approach,
  summarize behavior or interface changes, and identify risks or known
  limitations.
- List the validation commands actually run and their results. Identify checks
  that were skipped or unavailable; never imply CI passed without checking its
  result.
- Review the complete diff before opening or updating a pull request. Confirm
  only intended files are included, directly related documentation and project
  memory are current, and no secrets or accidental generated files are present.
- Keep review and merge decisions human-controlled. Agents may create or
  update pull requests and respond to review feedback, but must not approve or
  merge their own changes or bypass required checks.
- Configure GitHub `main` protection to require pull requests and applicable
  checks, block force pushes and direct updates, and limit bypass/merge rights
  to authorized maintainers. Add required status checks only after those checks
  exist and their names are verified.

## Local setup

Run `./scripts/install-hooks.sh` once per local clone to enable the versioned
hooks. Hooks reject commits made on `main` and pushes targeting `main`. They
can be bypassed and do not replace GitHub branch protection.

## Validation and reporting

- Use the narrowest relevant formatter, linter, build, and tests available in
  the project. Do not invent passing checks when no toolchain or test exists.
- Report what changed, which checks ran, and any remaining limitation.
- Do not commit secrets, generated output, or unrelated user data.
