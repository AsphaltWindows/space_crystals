# Task M8-CA1a2: finish M8-CA1a: the workspace compiling, the Carrier's and the Hangar carrier's tests written and green, the end checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-CA1a's brief for its design locations, its goals and its "Not in this phase" (skip its "Your first command"): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-ca1a-carrier-hangar-boarding.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-CA1a spent 141k context in 88 calls before writing a test: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); don't read the whole diff (its file list: `git show --stat HEAD`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. **Amend after each step that works.**

## Your first command
Your worktree starts at origin/master. Bring in M8-CA1a's work in progress (one commit, `c983e9fa`, `crates/sim/src` only), seed your build cache from its worktree (idle; built with it, though its last build was cut short), and build, in the background:
`git cherry-pick c983e9fa && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ace2769959ae20d43/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-CA1a stopped (its report; nothing tested)
- **Written, the sim's library compiling:** `defs/colonists/units/carrier.rs` (the def, the RECIPE 400/960 requiring the Navigation Spire, `hold: None`), registered as the last `ObjectKind` (`Carrier`), in the Star Portal's recipes (its test updated to [Talon, Carrier]); `CarrierArchetype::Hangar { launch_interval: u32, passengers_survive: bool }` = (8, true); `CarrierDef::only` (Talons only, by kind; `CarrierDef::admits_kind`, checked in `carry::places`, so in `takes`, `admits`, `board`); `carry::{hangar, passengers_survive, unloads}`; `orders/enter.rs::run` (a Hangar target: `go_to` the carrier whenever not Moving, the walk never over: a Glider circles it and re-chases it); `sim/network/entries.rs::board` (a Hangar's `follows` keeps the Enter when full or when the walk ended away from it); the gate's `check_unload` refuses a Hangar (`LacksAbility`); `sim/holding/hangar.rs` (`ThrowOut`, `Sim::throw_outs`, `Sim::throw_out`, `Sim::leave_hangar`, the hook for M8-CA2's Overcharge); `sim/removal.rs::remove_objects` throws a dying Hangar's passengers out at its centre and facing after `evacuate` (the air layer spreads them); `SimEvent::ThrownOut { unit, carrier }` (last in the enum). No new object state, so no hash tag.
- **The workspace doesn't compile:** the client's `crates/game/src/kinds.rs:43` (no arm for `ObjectKind::Carrier`: map it to an existing KIND, the Talon's or the Observer's, as a placeholder) and `crates/game/src/viewer_events.rs:373` (no arm for `SimEvent::ThrownOut`: treat it as `Unloaded` is treated, or an empty arm). Then the sim's test targets may show more.
- **Unchecked readings:** the Carrier gone ends a following Talon's Enter (it idles) by the existing removal path; stasis makes a Talon wait by `board`'s existing `(true, true) if room && held` arm.

## Goal, in this order
1. The workspace compiling (the two client arms, then whatever the test targets show); the def's and the Star Portal's tests by name (`cargo test --workspace --lib -- carrier`, `-- star_portal`).
2. **`crates/sim/tests/carrier.rs`** (`mod carrier;` in `tests/sim_gdo_colonists.rs`; helpers as `tests/talon.rs` has them: `field`, `quiet`, `bank`, `production`), a test for each:
   - the Carrier trained at the Star Portal only with a Navigation Spire;
   - only the Talon boards (`carry::takes` false for every other kind with the Glider base, e.g. the Sparrow, and for a Hover or ground unit);
   - Talons ordered to Enter from a distance fly to the Carrier while it moves and board it in the air;
   - a seventh Talon follows the full Carrier (still its Enter, circling) and boards once a place is free: if nothing in this phase frees a place (Launch is M8-CA1b's), check whether a debug removal of a passenger does; if neither does, leave that half for M8-CA1b and say so;
   - Unload All refused on the Carrier;
   - stasis (a Shield Battery's Stasis Shield on the Carrier, as `tests/shield_battery.rs` casts it): a Talon reaching it follows and waits, then boards after the stasis ends;
   - the Carrier destroyed (`DebugCommand::Remove`, through `remove_objects`) with six aboard: six Talons alive, idle, in the air, each with a `ThrownOut`, spread apart within a few ticks; a carrier whose `passengers_survive` is false still takes its passengers along (the Transport's existing test stays green);
   - the Carrier gone while a Talon follows it: the Enter ends and the Talon idles;
   - a save/load round trip and the state hash with Talons aboard and one following (the loop in `tests/transport/saves.rs`).
3. A failing test: check the rule against the design first; fix the code if it's wrong (in your commit), the test if it set things up outside the rules; a design gap goes in your report.
4. `cargo test -p sc_sim --no-fail-fast` green, then the end checks.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Design change since M8-CA1a's brief
0587: the rally into a Carrier is a Star Portal rule, not a general container rule (M8-CA1b's; nothing for you to build). Don't add a general container-rally check.

## Running beside you
**MQ8a3b** (the invariants: `crates/sim/src/testing/`, `crates/sim/src/sim/stasis.rs`'s visibility, `crates/sim/tests/transport/surfacing.rs`, `crates/sim/src/disable/` tests, `docs/architecture`'s invariant list). Keep out of those.

## Commit
Amend M8-CA1a's commit as you go, its subject at the end `M8-CA1a: the Carrier and the Hangar carrier (Talons board in flight, follow when full, are thrown out alive)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report, with the reading you built), **the goldens**, **the AI's behaviour**, **the client's looks** (placeholder arms only), **Launch Talons and the rally** (M8-CA1b's), **the service aboard** (M8-CA2's).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only M8-CA1a's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the build fixes; each test (green, or what it found and what you changed); the readings checked (the Carrier gone, stasis); design gaps; the checks (each, green or not). Then **Handoff**, at most 3 lines, for M8-CA1b (Launch Talons; the Star Portal's rally into a Carrier).
