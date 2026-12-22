# Task WD1: the Warden's torpedoes

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the Warden's tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3374f7391a0ea2f8/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_gdo_colonists warden:: 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
`artifacts/designer/changes/0850-warden-unguided-torpedoes-only.md` (short: read it whole). The doc: `factions/colonists/units/warden.md` (its turret, Weapons, torpedoes, placeholder stats), `factions/colonists/structures/exophysics_engine.md > Antimatter Generators`, `systems/combat.md > AoEDamage` (the burst's domain). `systems/mechanics/multiple_weapons.md` stands as a mechanic of its own, with no unit using it now.

## The map
- **The Warden's def**: `crates/sim/src/defs/colonists/units/warden.rs`: its module doc (1–3: two weapons), `MISSILES` (about 19), `TORPEDOES` (about 42: `DoublyDisjointed`, Ground, `BlastDomain::Attack`), the unit's `attack` and `second_attack` (about 103–104), its def test (about 128–160).
- **Multiple Weapons**: `crates/sim/src/combat/weapons.rs` (`Weapons::two`, `for_target`, `ground`), `crates/sim/src/combat.rs` (about 245–250). Its tests use the Warden: `grep -rn -E 'Warden|second_attack' crates/sim/tests crates/sim/src --include=*.rs | cut -c1-140`. A test that edits a unit's def for itself: `crates/sim/src/sim/stasis/tests/frozen.rs` (about 68).
- **Antimatter Generators**: `crates/sim/src/defs/colonists/research.rs` (about 340–360: the upgraded weapons of each Colonists kind, from `attack`, `second_attack`, a relay's and a structure's) and the weapon's `upgrade`.
- **Tests and goldens**: `crates/sim/tests/warden.rs`, `crates/sim/tests/colonists_research/`, `crates/sim/tests/pairings/soak/fight.rs`, `crates/sim/tests/robustness.rs`, the golden games' scenes (`crates/sim/tests/golden/colonists.rs`). The goldens are re-recorded by `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`; each has scene checks in its `golden/<faction>.rs` that must still hold (never open a `.json`), and the client plays them back (`cargo test --workspace --test game replay::`).
- **The client**: `crates/game/src/kinds/colonists/warden.rs`, `crates/game/src/command_ui/` (the Warden's card and its tests). **The AI**: `grep -rn -i warden crates/ai/src | head`.

## Your goals, in this order (one commit of your own, `WD1: the Warden's torpedoes`, amended after each)
1. **The def**: one weapon, the torpedoes, at TargetDomain Universal, their burst keeping the domain of what they were fired at (`BlastDomain::Target`, as the Assault Bike's and the Rocketman's); no second attack; every other value as it is. Its module doc and def test.
2. **Antimatter Generators** on the torpedoes only (+10 total area damage a level, as the doc gives it): check the research code applies it and its test says so.
3. **Multiple Weapons stays**: its code and its tests stand. A test that used the Warden as its two-weapon unit gets a two-weapon unit of its own (a def edited in the test, as `frozen.rs` does), its checks unchanged.
4. **The design's checks** as tests, beside the Warden's: a Warden attacking a hovering aircraft hits it, and one that keeps flying dodges (a scene where the aircraft, flying on at its speed, is outside the blast when the torpedo lands, derived from the torpedo's flight time and the aircraft's speed); a torpedo fired at an aircraft doesn't damage the ground units under its burst.
5. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A test that pinned the missiles or the torpedoes' ground-only domain: re-derive it from the new rule (its terms in the comment). A golden game: re-record it, then make sure its scene checks hold, or re-derive the one that rested on the missiles (say which). The client and the AI: where they name the missiles, follow the one weapon. Any other failure: report it.
6. **Docs**: lines of `docs/architecture/` and `docs/playtest/` giving the Warden two weapons or ground-only torpedoes (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
7. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement and the units' numbers (another base), on the Arena's Tunnels, and on the start jitter's tests. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: any other value in the defs, any other unit, the design; the AI only where it names the missiles. A golden game only by its re-recording (goal 5), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the def; Antimatter Generators; the Multiple Weapons tests' own unit; the checks' tests; every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the client, the AI, the docs; the checks; your commit's hash.
