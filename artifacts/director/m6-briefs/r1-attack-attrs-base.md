# Task R1: `AttackAttrs::BASE`, so a new attack field touches no literal (M7's first refactor)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a refactor: no behaviour changes.** **Your budget is 40 tool calls, a hard limit.**

## Why
M7 (the Colonists' remaining content) adds several fields to `AttackAttrs` (`crates/sim/src/defs/units/attack.rs`): damage by distance, a damage ramp, and later more. Today every one of the 63 `AttackAttrs {` literals in `crates/` lists every field, so each new field edits all of them (the multi-hit fields `hit_count: 1, hit_interval: 0` did). Unit and structure defs already work this way with `UnitDef::NONE` and struct-update syntax (`..UnitDef::NONE`): do the same for attacks.

## Goal
1. **`pub const BASE: AttackAttrs`** in `attack.rs`, with a doc saying what it is: the values an attack has unless its literal says otherwise. It gives every field whose value is the same in most literals its usual value: `min_range` 0, `projectile_speed` None, `surge` None, `fall_ticks` None, `hit_count` 1, `hit_interval` 0, `lock_on_ticks` 0, `lock_range` 0, and the others you find so (`draw`, `constant`: check what most literals give). The fields every attack sets for itself (its type, domain, target type, damage, range and phase ticks) get neutral values there, such as 0 and the first variant; a const can't leave them out.
2. **Every literal** keeps the fields whose values differ from `BASE` and ends with `..AttackAttrs::BASE`. A literal keeps a field equal to `BASE` only where it is one of the attack's own numbers (damage, range, the phase ticks): keep those always, so a def still reads as its design. Do it by script where you can (one `sed` or a short Python script over the files, then `git diff --stat` and a sample), not one Edit per site.
3. **New fields later** go at the end of the struct with their value in `BASE` (say so in `BASE`'s doc).

## Proof that nothing changed
- **The ruleset is the same:** export it before and after (`--export-data <dir>`, `crates/game/src/data.rs`, or the sim's own serialization of `Ruleset`; grep `export` in `docs/architecture/tunables.md`) and diff the two: they must be identical. Report how you checked.
- **Goldens:** none may move, and none is re-blessed.

## Checks
- **While you work:** `cargo build --workspace --all-targets`, then `cargo test --workspace --lib -- defs::` and `--test sim_combat`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**M8a** builds stealth and detection in `crates/sim/src/vision/` and may add fields to `UnitDef` or `ObjectDef`. Keep out of `vision/`, and don't touch `UnitDef`'s or `ObjectDef`'s fields.

## Commits
- **One commit:** `R1: AttackAttrs::BASE; every attack literal ends with ..AttackAttrs::BASE`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **Numbers:** change no attack's value. Rename nothing.
- **Comments:** keep each literal's existing comments where they are.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 5 lines: `BASE`'s values; how many literals changed and how; how you proved the ruleset unchanged; the checks; anything left.
