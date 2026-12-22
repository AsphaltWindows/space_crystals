# Task SY1: the Assault Bike at ground only, the Raptor at air again, the Vehicle Assembly without a Chemical Plant

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then start your one commit from the revert of the Raptor's change, and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3374f7391a0ea2f8/target target && git revert --no-commit d2bea6db2 && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
Commit it as your one commit, `SY1: the Bike at ground only, the Raptor at air, no Chemical Plant for the Vehicle Assembly`, then amend as you go.

## The design (cite locations, never quote)
Three change entries, each short: read them whole (`artifacts/designer/changes/`): `0851-vehicle-assembly-no-chemical-plant.md`, `0852-bike-mortar-ground-raptor-air.md` (its Raptor half stands), `0853-bike-rockets-ground-only.md` (it corrects 0852's Bike half: the rockets stay, ground only). The docs: `factions/syndicate/units/assault_bike.md > AttackAttributes`, `factions/gdo/units/raptor.md > AttackAttributes`, `factions/syndicate/structures/vehicle_assembly.md > TechPrerequisite`.

## The map
- **The Raptor**: `d2bea6db2` (on master) made its missiles ground only: its def (`crates/sim/src/defs/gdo/units/raptor.rs`), `crates/sim/tests/chopper_transport/main.rs` (Twisters for the anti-air), two tests in `crates/sim/tests/factory/raptor.rs`, four golden games re-recorded (`colonists_carrier`, `colonists_psion`, `gdo_research`, `gdo_vehicles`) with the carrier's scene checks in `crates/sim/tests/golden/colonists.rs`, and `docs/playtest/m6.md`. Your revert brings each back as it was before it.
- **The Bike**: `crates/sim/src/defs/syndicate/units/assault_bike.rs` (its attack: `TargetDomain::Universal`, the rockets at 896 su a second, 40 su, `BlastDomain::Target`; its def test), `crates/sim/tests/assault_bike_rockets.rs` (target `sim_combat`: tests firing at a Sparrow and at a flight of five), `crates/sim/tests/vehicle_assembly/mortar.rs` (its Attack Ground test: an attack on a Phantom over a Guard).
- **The Vehicle Assembly**: `crates/sim/src/defs/syndicate/structures/vehicle_assembly.rs` (about 52: `requires: &[ObjectKind::ChemicalPlant]`; its def test about 131). Tests that build a Chemical Plant first or check the refusal: `grep -rln ChemicalPlant crates/sim/tests | xargs grep -l -i -E 'VehicleAssembly' `. The client's requirement text: `grep -rn -i -E 'chemical plant' crates/game/src | head`.
- **The goldens** are re-recorded by `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`; each has scene checks in its `golden/<faction>.rs` that must still hold (never open a `.json`); the client plays them back (`cargo test --workspace --test game replay::`).

## Your goals, in this order (your one commit, amended after each)
1. **The Raptor at air again** (0852): the revert builds and its tests pass; the four goldens as they were pass, or are re-recorded with their scene checks holding (say which). 0852's check 2 as a test in `factory/raptor.rs`: a Raptor attacks and hits an aircraft with its homing missiles (cite an existing test instead if one checks exactly that).
2. **The Bike at ground only** (0853): its TargetDomain Ground, the rockets otherwise as they are. Its tests: an order to attack an aircraft is refused (`Reject::CannotHit`) and an idle Bike ignores one overhead, in place of the tests that fired at aircraft; the walker that dodges and the flight time against the Rocketman's kept (0853's check 2); `mortar.rs`'s Phantom case: the attack on the Phantom refused, an Attack Ground's blast sparing it. Its def test.
3. **The Vehicle Assembly without a Chemical Plant** (0851): only its Tier Requirement; its def test; 0851's check as a test (a Syndicate player with a tier-2 Tunnel and no Chemical Plant builds a Vehicle Assembly and trains an Assault Bike from it); a test that checked the refusal without a Chemical Plant, re-derived; the client's requirement text, if it names the Chemical Plant for it.
4. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from the new rule (its terms in the comment). A golden game: re-record it, then make sure its scene checks hold, or re-derive the one that rested on the change (say which). Any other failure: report it.
5. **Docs**: `docs/playtest/` and `docs/architecture/` lines on the Bike's air fire, the Raptor's ground-only fire and the Vehicle Assembly's Chemical Plant (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
6. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement and the units' numbers (another base), the Arena's Tunnels, the start jitter's tests and the Warden. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: any other value in the defs, any other unit, the AI's choices, the design. A golden game only by its re-recording (goal 4), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the Raptor's revert (what came back, what you re-did); the Bike's domain and its tests; the Vehicle Assembly's prerequisite; the checks' tests; every test that moved, its cause and what you did; the goldens restored or re-recorded and their scene checks; the client and the docs; the checks; your commit's hash.
