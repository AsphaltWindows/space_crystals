# Task DR1b: the Damage Ramp counts hits, finished

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with one commit on top, not on master: the WIP of the agent before you (yours: amend it). Cherry-pick it, seed your build cache from that agent's worktree, and build, in the background (it has never been compiled: follow the compiler):
`git cherry-pick efea5e4a8 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a2e4268d6d756ccfa/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^error' -A7 | head -60`

## The design (cite locations, never quote)
Seven change entries, each short (`artifacts/designer/changes/`): `0867-damage-ramp-per-hit.md` (the mechanic counts hits; the Demolisher's placeholder values), `0866-light-vehicle-damage-shapes.md` (**only** its Lancer part), `0868-lancer-ramp-no-cap.md`, `0871-lancer-damage-hit-count-only.md`, `0838-lancer-ramping-beam.md` (the ramp replaces the Lancer's damage by distance; read its Lancer lines only). The docs: `systems/mechanics/damage_ramp.md > Rules` (the per-hit rule, the resets), `factions/colonists/units/demolisher.md`, `factions/colonists/units/lancer.md`. `0876-ramp-upgrades-start-higher.md` gives the upgrades' rule (decision 3); `0877-bike-mortar-90-lancer-075.md` (**only** its Lancer part: one hit every 0.75 s).

## The map
- **The ramp**: `crates/sim/src/combat/ramp.rs` (the state under way, by time held), `crates/sim/src/combat.rs` (about 330–410 and 505: the state on the attacker, the resets), `crates/sim/src/combat/hash.rs` (its hash), its save (`grep -rn -i ramp crates/sim/src/stasis.rs crates/sim/src/sim/removal.rs crates/sim/src/scenarios.rs`), `crates/sim/src/defs/units/attack.rs` (`RampDef`; the Lancer's `falloff` about 103–110).
- **The units**: `crates/sim/src/defs/colonists/units/demolisher.rs` (about 54: its ramp), `crates/sim/src/defs/colonists/units/lancer.rs` (its falloff), each def test; the upgrades' bonus per hit (`crates/sim/src/combat/upgrades.rs`).
- **Tests that use the ramp**: `grep -rln -i ramp crates/sim/src crates/sim/tests crates/game/src | grep -i test`; the Lancer's damage by distance: `grep -rln -i -E 'falloff|by_distance' crates/sim/tests crates/sim/src | grep -i test`. The client, if it reads the ramp (the beam's look): `grep -rn -i ramp crates/game/src | head`.
- **The goldens** are re-recorded by `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`; each has scene checks in its `golden/<faction>.rs` that must still hold (never open a `.json`); the client plays them back (`cargo test --workspace --test game replay::`).

## Decided (technical: the Director's)
1. **The def**: a ramped attack's Damage is its starting damage; `RampDef` gives the step per hit and an optional cap. The Demolisher: start 6, step 1.2, cap 18 (0867's placeholder: a `Placeholder` mark citing `factions/colonists/units/demolisher.md`); the Lancer: start 1, step 1, no cap, its falloff removed, one hit every 0.75 s (0877: Aim, Firing and Cooldown 0.0625 s each, Reload 0.5625 s, through `secs`).
2. **The state** counts the hits on its target (in place of the time held): a hit's damage is start + step × (hits − 1), at most the cap; every reset that exists stays as it is and brings the next hit back to the start. Hashed and saved as the count.
3. **Upgrades** (0876): a hit's damage is start + the upgrades' bonus + step × (hits − 1), at most the cap where the unit has one (the Lancer's Energy Weapons: 2, 3, 4 … at level 1), for both units; armour then applies as to any hit.
4. **Attack speed** changes how soon hits land, so a faster attack reaches the cap sooner: nothing to add.

## Done by the agent before you (the WIP, never compiled: build on it, don't redo it)
- **The def**: `RampDef { step: f32, cap: Option<f32> }` (`crates/sim/src/defs/units/attack.rs`); the attack's Damage is the start. **The ruleset's check** (`ruleset/check.rs`, the ramp block): a negative or NaN step refused (field `step`), a cap below the Damage refused (field `cap`).
- **The state**: `Ramp { target, hits: u32 }` (`crates/sim/src/combat/ramp.rs`); `ramped(def, damage, hits)` gives the start (upgrades in it) + step × (hits − 1), up to the cap; `Holding::damage(def, target, damage)` counts the hit, in place of `scale`/`multiplier` (`Holding` has no `tick` field any more), called from `phases/effects.rs`, `hit`; `phases.rs` builds `Holding` without the tick. Hashed (`hash.rs`, `ramp.hits`), saved by serde; the stasis shift of its time gone (`stasis.rs` and its doc).
- **The upgrades**: their bonus is in `attrs.damage`, so it starts the ramp higher (decision 3); only the doc of `upgrades.rs` changed.
- **The units**: the Demolisher step 1.2, cap 18 (its Placeholder mark citing its design doc's placeholder stats); the Lancer Damage 1, step 1, no cap, its falloff removed, Reload `secs(0.5625)` (a cycle of 2 + 2 + 2 + 18 ticks); both def tests updated.
- **Tests updated**: invariant R3 checks the count (`testing/invariants/reloads.rs`, its logic and test), `ruleset/check/tests.rs`, `ruleset/tests.rs` (`a_ramp_is_structure_and_its_step_and_cap_live`), `sim/holding/carriers/tests.rs`, `sim/stasis/tests/frozen.rs` (`a_kept_reload_keeps_its_time_and_a_damage_ramp_its_hits`).
- **The map for the ramp's own tests** (`crates/sim/src/combat/ramp/tests.rs`, which doesn't compile yet): `DEMOLISHER` becomes `RampDef { step: 1.2, cap: Some(18.0) }`; the `ramped(held)` helper becomes `nth(n)` = the smaller of 6 + 1.2 × (n − 1) and 18 (so `ramped(8)` becomes `nth(2)`, 7.2); the turret test and the save test track `hits` in place of `since`; `the_hits_climb...` (renamed to the rule) expects `damage[10..]` all 18, the fast attack reaching 18 at its 11th hit, 40 ticks in; "×1" in the docs becomes "the start".

## Your goals, in this order (your commit, the WIP, amended after each; its subject `DR1: the Damage Ramp counts hits`)
1. **It builds**, the ramp's lib tests by the map below green (`cargo test --workspace --lib ramp`), then the lib tests the WIP updated (`cargo test --workspace --lib -- ramp reloads stasis carriers ruleset`), clippy clean.
2. **The design's checks** as tests beside the ramp's: a Demolisher's damage per hit rises hit by hit on one target and goes back to its start after the target leaves its arc; a Demolisher under an attack-speed buff reaches its cap in fewer seconds, after the same number of hits; a Lancer's hits do 1, 2, 3 … before armour at any distance within its Range, and 1 again after its target leaves its arc; with Energy Weapons level 1 they do 2, 3, 4 …; a Demolisher with Energy Weapons level 2 deals its start + 2 on its first hit, then one step more a hit, never past its cap; a Lancer on a structure has no ceiling (its 40th hit does 40); a Lancer's beam hits every 0.75 s. Each expected value from the rule (its terms in the comment).
3. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from the rule (its terms in the comment). A golden game: re-record it, then make sure its scene checks hold, or re-derive the one that rested on the old ramp or the falloff (say which). Any other failure: report it.
4. **The client**, where it reads the ramp's time held: the count.
5. **Docs**: `docs/architecture/` and `docs/playtest/` lines on the ramp by time or the Lancer's damage by distance (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
6. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement (another base), the armour rule (`Armor`: every def's armour line; its commit and yours touch different lines), and gates run. Your cargo runs wait for the build lock while theirs run.

## Commit
Your commit is the one you cherry-pick (the WIP), amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: any other value in the defs (the Lancer's range, HP and Shields stay), any other unit, the AI, the design. A golden game only by its re-recording (goal 4), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the ramp's def and state (files, types, hash and save); the two units' values; the upgrades; the checks' tests; every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the client; the docs; the checks; your commit's hash.
