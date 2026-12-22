# Task LV1: the light vehicles' HP, the Seeker's gun, the Raptor's burst

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the four vehicles' def tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a80b69c6136d0a50d/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib -- raptor seeker assault_bike lancer 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
Ten change entries, each short (`artifacts/designer/changes/`): `0864-light-vehicle-hp.md` (MaxHP: Raptor 130, Seeker 115, Assault Bike 85; the Lancer's MaxShields 20), `0865-lancer-hp-85.md` (the Lancer's MaxHP 85), `0866-light-vehicle-damage-shapes.md` (the Seeker's Damage 5 per bullet; the Raptor's missiles bursting on their target; its Lancer part is another task's), `0873-raptor-burst-40-24.md` (the burst's radius 24 su, its domain the target's), `0874-raptor-damage-30.md` (its Damage 30, replacing 0873's 40), `0875-raptor-cycle-1-75.md` (the Raptor's phases), `0878-bike-mortar-80-every-2.md` (the Assault Bike's mortar: Damage 80, its phases; it replaces `0877`'s Bike half, and 0877's Lancer half is another task's), `0869-seeker-fire-cycle.md` (the Seeker's Aim, Firing and Cooldown) and `0872-seeker-reload-6-32.md` (its Reload, replacing 0869's). The docs: `systems/units.md > Light vehicle relationships`, each unit's placeholder stats (`factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md`, `factions/syndicate/units/assault_bike.md`, `factions/colonists/units/lancer.md`).

## The map
- **The defs**: `crates/sim/src/defs/gdo/units/raptor.rs`, `crates/sim/src/defs/cults/units/seeker.rs`, `crates/sim/src/defs/syndicate/units/assault_bike.rs`, `crates/sim/src/defs/colonists/units/lancer.rs`: each unit's MaxHP and MaxShields, the Seeker's attack (its damage and phases, given in seconds through `secs`, as the other units' are), each def test.
- **The Raptor's burst**: its missile (`raptor.rs`) becomes area damage bursting on its target as the Rocketman's locked missiles do (`crates/sim/src/defs/syndicate/units/rocketman.rs`: TargetType AoE, `BlastDomain::Target`), still homing; Damage 30, AoERadius 24 su; its phases from 0875.
- **Tests that pin them**: `grep -rln -E 'Raptor|Seeker|AssaultBike|Lancer' crates/sim/tests crates/game/tests crates/game/src | xargs grep -l -E 'max_hp|MaxHP|max_shields|shields|damage'` (read only the lines that pin a changed value). The client's InfoPanel tests: `crates/game/src/hud/info_panel/tests.rs`.
- **The goldens** are re-recorded by `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`; each has scene checks in its `golden/<faction>.rs` that must still hold (never open a `.json`); the client plays them back (`cargo test --workspace --test game replay::`).

## Your goals, in this order (one commit of your own, `LV1: the light vehicles' HP and the Seeker's gun`, amended after each)
1. **The values**, each as its entry gives it: the four MaxHP, the Lancer's MaxShields, the Seeker's Damage 5 and its four phases (Reload 6/32 s: the cycle comes to 16 ticks, half a second); the Raptor's burst and its four phases (a cycle of 1.75 s, 56 ticks); the Assault Bike's mortar Damage 80, its phases Aim 0.125 s, Firing 0.125 s, Cooldown 0.25 s, Reload 1.5 s through `secs` (a cycle of 2 s). Each def test.
2. **The design's checks** as tests: the InfoPanel shows each vehicle's new HP (and the Lancer's 85 HP and 20 Shields), as `a_psion_shows_90_hp_and_25_shields`-like tests do, or one test over the four; a Seeker's bullet does 4 to a PointArmor 1 target; a Seeker fires exactly 2 shots a second (shots over a whole number of cycles, from the phases: its terms in the comment); a Raptor missile hitting a light infantry unit in a tight clump also damages its neighbours within 24 su of the burst, and a lone one hit squarely takes about 9.5 before armour (from the blast's share of a light infantry unit's area); a Raptor attacking on fires one missile every 1.75 s; a Raptor's missile at an aircraft spares the ground units under its burst; a Bike fires one shell every 2 s, its shell leaving 0.125 s after it starts aiming at a fresh target, and a light infantry unit wholly inside its blast takes about 6.3.
3. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from the new values (its terms in the comment). A golden game: re-record it, then make sure its scene checks hold, or re-derive the one that rested on an old value (say which). Any other failure: report it.
4. **Docs**: `docs/playtest/` and `docs/architecture/` lines giving an old value (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
5. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement and the infantry's numbers (another base), the armour rule (`Armor`: every def's armour line), the shapes of vehicles, and the Damage Ramp (the Demolisher's and the Lancer's attacks). Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: any other value in the defs, any other unit, the AI, the design. A golden game only by its re-recording (goal 3), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the values set; the checks' tests; every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the docs; the checks; your commit's hash.
