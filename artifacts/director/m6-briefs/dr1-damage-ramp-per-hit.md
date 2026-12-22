# Task DR1: the Damage Ramp counts hits, for the Demolisher and the Lancer

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the ramp's lib tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a80b69c6136d0a50d/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib ramp 2>&1 | grep -E '^error|FAILED|test result' | head -20`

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

## Your goals, in this order (one commit of your own, `DR1: the Damage Ramp counts hits`, amended after each)
1. **The ramp and the two units** by the decisions: it builds, clippy clean.
2. **The design's checks** as tests beside the ramp's: a Demolisher's damage per hit rises hit by hit on one target and goes back to its start after the target leaves its arc; a Demolisher under an attack-speed buff reaches its cap in fewer seconds, after the same number of hits; a Lancer's hits do 1, 2, 3 … before armour at any distance within its Range, and 1 again after its target leaves its arc; with Energy Weapons level 1 they do 2, 3, 4 …; a Demolisher with Energy Weapons level 2 deals its start + 2 on its first hit, then one step more a hit, never past its cap; a Lancer on a structure has no ceiling (its 40th hit does 40); a Lancer's beam hits every 0.75 s. Each expected value from the rule (its terms in the comment).
3. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from the rule (its terms in the comment). A golden game: re-record it, then make sure its scene checks hold, or re-derive the one that rested on the old ramp or the falloff (say which). Any other failure: report it.
4. **The client**, where it reads the ramp's time held: the count.
5. **Docs**: `docs/architecture/` and `docs/playtest/` lines on the ramp by time or the Lancer's damage by distance (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
6. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement and the infantry's numbers (another base), the armour rule (`Armor`: every def's armour line), the vehicles' shapes, and the light vehicles' HP and the Seeker's gun (the Lancer's HP and Shields: not yours). Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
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
