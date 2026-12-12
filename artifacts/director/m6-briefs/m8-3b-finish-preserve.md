# Task M8-3b: finish M8-3 (a self-cast stasis on its own cooldown, the Psion's Preserve): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Then M8-3's brief, for its goal and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-3-preserve-self-stasis.md`. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix.**

## Your first command
Your worktree starts at origin/master, with M8-2 merged (`5f21a1fd`). Bring in M8-3's work, one WIP commit made on M8-2's earlier copy (it should apply cleanly), seed your build cache from its worktree, and build, in the background:
`git cherry-pick af65cc52 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aae534316745008b4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M8-3 wrote (its report)
- **Archetype:** `SpellDef::OnSelf(OnSelfDef { effect: OnSelfEffect, cost: CastCost, time, cooldown })`, its one effect `OnSelfEffect::Stasis`, its key `SpellKey::OnSelf` (hash sub-tag 1); helpers `SpellDef::is_free`, `on_self`, `stasis_time`; `affordable`, `needs`, `key`, `cooldown` extended; exported in `defs.rs`.
- **Cast:** `Ability::CastSelf { spell }`, `crates/sim/src/sim/cast_self.rs` (`def_of`, `may_cast_self`, `Sim::check_cast_self`, `Sim::cast_self`), hooked into the gate's `check_ability` (which refuses `InStasis`, falling, a Transport's delay); `check_cast_self` refuses `IllusionsCantCast`, `CoolingDown`, `stasis::takes`, `NotEnoughEnergy` (a `Free` cost needs no pool); cast at once in `use_ability` (`modes.rs`): pay, `ability_cooldown::start`, `Sim::stasis`. No event. In `testing::every_command`.
- **Queueing:** `Command::Ability` has no queue flag, so a Shift press casts at once and leaves the queue as it was.
- **X1:** `frozen.rs`' `longest(...)` takes a closure; the stasis bound is `longest(SpellDef::stasis_time)`.
- **`Ruleset::check`:** refuses a self-stasis `time` of 0 and a free cast with a `cooldown` of 0.
- **Tests written, none run:** `crates/sim/src/sim/cast_self/tests.rs` (held exactly its time, no hit lands, orders resume; `InStasis` then `CoolingDown`, ready at t + time + cooldown; free with no pool; a fixed cost spent; a press behind queued orders; save and load; X1 with a self-stasis longer than the Shield Battery's); `ruleset/check/tests.rs::a_self_stasis_lasts_and_free_has_a_cooldown`; `ruleset/tests.rs::a_cast_on_itself_is_structure_and_its_numbers_live`. Docs: `crate::stasis`' and `defs/spells.rs`' module docs, `Ability::CastSelf`'s, `docs/architecture/combat.md` ("Casts on itself").
- **State:** its one full build stopped on one error in `frozen.rs`' tests (line 246), which it fixed without recompiling (the test module may need `SpellDef` in scope); `sc_sim`'s other targets and the client may not have compiled yet.

## Goal
1. **Build** the whole workspace and fix each error (the client: only a stub where an exhaustive match on `Ability` or `SpellKey` breaks).
2. **Test:** `cargo test -p sc_sim --lib -- cast_self::`, then `-- ruleset::`, then `-- invariants::`; fix what fails (a wrong scene: fix the test; a wrong rule: fix the code, as the design and M8-3's brief say). Check the doc comments on `game_with` and `PLAIN` in the tests, which M8-3 thought stale after it switched the caster to a Sabre.
3. **Review the diff once** against M8-3's brief: each Goal item built and tested; no golden moves.
4. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the tuning test program.

## Running beside you
- **M9-S1 or M9-U1** (the Custom Game's setup roll in `crates/sim/src/scenario/`; the menus' widgets in `crates/game/src/front_end*`). Keep out of those.

## Commit
Amend M8-3's commit as you go; at the end its subject is `M8-3: a self-cast stasis on its own cooldown (the Psion's Preserve; 0567)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Psion's def:** give it nothing yet (M8-7).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the review; the checks (each, green or not); anything left. Then **Handoff**, at most 6 lines, for M8-4a (Disable) and M8-7 (the Psion's abilities).
