# Task R9b: Make R9 green: the seed sweep's I2 on a Transport, the editor's palette, the controls doc

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

R9 (one garrison holder, for a structure and a vehicle; the Bastion's garrison) is one commit. The Director's merge gate found three failures in it. Everything else passes: fmt, clippy, and 3516 tests. You fix the three.

## Start
- **Take R9's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-ad73f27d38562ba68`. That branch is master plus R9's one commit.
- **R9's brief** is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/r9-the-garrison-holder.md`. What it built:
  - `ObjectDef::hold: Option<HoldDef { doors, fire, on_destroyed }>` (`defs/hold.rs`);
  - occupant fire keyed on the holder's def;
  - evacuation by `on_destroyed`, with `Sim::stood_spot` for a vehicle;
  - `HoldDef::CARRIER` (`Die`) on the Pilgrim, the Supply Chopper and the Subterranean Transport;
  - the new `ObjectKind::Bastion`, added last in the registry, which `robustness.rs` now lists.

## Goal
1. **The seed sweep:** `cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep` fails invariant I2 (`robustness.rs:289`: a unit's box is clear on the grid) at seed 24, tick 659. The unit is a Subterranean Transport (id 22), surfaced, Idle and Stationary, at (584.96, 100.94). The sweep passes on master.
   - **Find out which it is:**
     - R9's change broke something: the Transport is now a `HoldDef::CARRIER`, and evacuation and removal changed;
     - or a bug already on master that seed 24 now reaches, because the new kind changed what the sweep's seeds play. ST2a and ST2b (burrowing, surfacing, and the surfacing reservation) are recent.
   - **How:** replay seed 24 to that tick, and find how the Transport came to stand there: its last orders, a burrow and surface, an unload, a push.
   - **Fix the cause where it is.** If it is a design question, for example the Surface check against I2, don't decide it: report it with the facts, and leave the sweep failing.
2. **The editor's palette:** `cargo test -q -p space_crystals --test game editor::units::the_palette_lists_the_units_of_each_faction` fails, because of the new Bastion. Add it to the test's Cults units, in its place. If the doc comment above the test counts the Cults' units, fix the count.
3. **The controls doc:** regenerate it (`UPDATE_DOCS=1 cargo test -q -p space_crystals --test game playtest_docs::controls`), and check that only the Bastion's lines changed.

## Checks
- the seed sweep (above), and `cargo test -p sc_sim --test sim_game`;
- `cargo test -p space_crystals --test game`;
- for a sim fix: `cargo test -p sc_sim --lib`, the test programs of the code you touch, and `cargo test --workspace --test sim_golden` (no golden may move);
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Amend R9's commit** with the palette and the controls doc, and keep its message.
- **A sim bug that was on master before R9** goes in a commit of its own, before R9's: `Fix: <what>`. Say which.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **R9's design,** beyond the fix. Don't edit anything under `artifacts/`. Don't run the full test suite: the Director re-runs the gate.

## Report
At most 5 lines:
- the I2: its cause (R9's, or already on master), and the fix or the question;
- the palette and the controls doc;
- the checks.
