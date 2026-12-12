# Task M8-2b: finish M8-2 (ability cooldowns; casts that cost no energy): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Then M8-2's brief, for its goal and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-2-ability-cooldowns.md`. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A5 | head -40`). Start no timers or sleeps of your own.

## Your first command
Your worktree starts at origin/master: M8-1 merged, with the Director's fix (the Psion's label `PSI`, the Bio Portal's test). Bring in M8-2's work, one WIP commit made on M8-1 before that fix (it should apply cleanly), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 449b56b8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a57bb206076873abf/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A5 | head -40`

## What M8-2 built (its report)
- **Timers:** `crate::ability_cooldown`; `Object::ability_cooldowns: Vec<AbilityCooldown { spell: SpellKey, left: Tick }>`, kept sorted, capability tag 44, saved and hashed only while not empty.
- **Key:** `defs::SpellKey::OnUnit(OnUnitEffect)` from `SpellDef::key()` (what the spell is, not its place in a list); the data `OnUnitDef::cooldown: u32` (ticks, 0 = none), read by `SpellDef::cooldown()`.
- **Start, refuse, step:** started in `Sim::cast_on` after paying (at-once and order casts); `may_cast_on` refuses with `Reject::CoolingDown` (its old `energy` flag renamed `now`: a queued step is judged at its turn and dropped there); `ability_cooldown::step` in `economy::step` beside `cooldown::step`, skipping a unit while `stasis::holds`.
- **Free casts:** `CastCost::Free`; `cast_on` skips the pool and the spend; `SpellDef::affordable(o)` replaces `energy::has` in `check_spell` and the client's `probes.rs`; `Ruleset::check` refuses a Free cast whose cooldown is 0.
- **Query:** `Sim::ability_cooldown(unit, spell) -> Option<(left, total)>` (`crates/sim/src/sim/ability_cooldown.rs`).
- **Tests written, none run:** `sim/ability_cooldown/tests.rs` (the brief's seven cases), `ruleset/check/tests.rs::a_free_cast_s_cooldown_is_positive`, `ruleset/tests.rs::a_cast_s_cooldown_lives_and_a_free_cost_is_structure`. Docs done: `docs/architecture/combat.md`, `stasis.rs`'s module docs.
- **State:** its last build found two errors, which it fixed after (a missing `cooldown: 0` in `sim/stasis/tests/untouched.rs`, an unused import in `sim/gate/orders.rs`); nothing has compiled since, and no test has run.

## Goal
1. **Build,** then run `cargo test -p sc_sim --lib -- ability_cooldown::`, then `-- cast_on`, then the two ruleset tests; fix what fails. A test whose scene is wrong: fix the scene (M8-2 asked to check that the Move point (220, 700) of the dropped-step test is reached well within 38 ticks). A rule that is wrong: fix the code, as the design and M8-2's brief say.
2. **Review the diff once** against M8-2's brief: each rule of its Goal is built and tested; the timers move no golden.
3. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the tuning test program (the checklist).
4. **Not yours:** the timers' soak invariant (MQ8a's); the panel's greying and time left (M8-6a's).

## Running beside you
- **M9-A2's finisher** (the client's launch and teardown): `crates/game/src/{front_end*, playtest_menu*, ai_players.rs, replay/, lib.rs, hud/minimap*, fog*, camera*}`. Keep out of those.

## Commit
Amend M8-2's commit as you go; at the end its subject is `M8-2: ability cooldowns; casts that cost no energy (0566, 0567)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the review; the checks (each, green or not); anything left. Then **Handoff**, at most 8 lines, for M8-3 (Preserve, a self-cast stasis with a cooldown) and M8-5 (Anchored Teleport).
