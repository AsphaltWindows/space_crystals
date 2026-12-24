# Task LB1: the Laser Battery's numbers

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The user has set the Laser Battery's numbers (`factions/syndicate/units/laser_battery.md > Placeholder stats`):
- Silhouette **128 × 80 su**, a rectangle (length × width). It doesn't fit one-tile gaps, and leaves the Tunnel Network only through a Tier 2 Tunnel's wider paths.
- MaxHP **250**; PointArmor **1**. Its FullArmor follows from the area rule (`systems/units.md > FullArmor`).
- Mobile movement (SpeedTurnRadiusMovement): MaxSpeed **160 su/s**; ReverseMaxSpeed **160 su/s**; Acceleration **160 su/s²**; Deceleration **320 su/s²**; TrackWidth **64 su** (treads 16 su each, flush with the sides).
- Range (`> Attack`, `> Placeholder stats`): **6 grid units** mobile, at the ground; **7** deployed, at the air. The Relay's reach from the Battery to a Prism is the deployed weapon's Range, so 7. A Prism's link range (8, 9 with Precision Collimators) and an armed Prism's Range (6) stay as they are.

The code still has 64 × 44, 220 HP, PointArmor 3, and the old movement values. The turning law is changing too (law F), but that is another task's: keep today's spin formula and only set the TrackWidth.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Laser Battery's tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aef5dc22d6c87826e/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- laser_battery 2>&1; cargo test --workspace --test sim_syndicate laser_battery:: 2>&1; cargo test --workspace --test tunnel_paths 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/lb1_base.txt`

## The map
- `crates/sim/src/defs/syndicate/units/laser_battery.rs`: `LASER_BATTERY_DEF` (~101: `footprint`, `max_hp`, `armor`), `LASER_BATTERY_UNIT` (~128: the mobile `MovementAttrs::SpeedTurnRadius`), the deployed type's movement (~28: it moves nothing, but give it the same TrackWidth), the def's own tests (~170).
- The ranges: `LASER` (~78, its `range`) is the mobile laser; the deployed type's attack at the air (~35) takes it with `..LASER`, so give that one its own Range. `relay.rs` reads the Relay's reach from the deployed weapon's Range. Check that `defs/syndicate/units/prism.rs`' armed attack keeps its own Range when `LASER` changes.
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml` (corrected by the Director's message after launch). `sim_syndicate` holds `laser_battery`, `relay`, `smoke`, `syndicate_kinds`, `syndicate_research` and `tunnel_network`; `sim_movement` holds `vehicles`; `sim_combat` `approach`; `sim_game` `robustness`.
- Tests that use it (grep `LaserBattery`): `tests/laser_battery/`, `tests/vehicles/scrape.rs`, `tests/approach.rs`, `tests/relay/`, `tests/syndicate_kinds.rs`, `tests/smoke/`, `tests/syndicate_research/amounts.rs`, `tests/robustness.rs`; the goldens `syndicate_lasers` and `syndicate_relay`.
- `crates/sim/tests/tunnel_paths/main.rs`: it gives the Laser Battery a 68 su square through `SetRules`, because no def was that wide. Put it on the real def instead: its own test program then has no reason left to exist apart. Move its test into a test program that already exists (`tests/tunnel_network/`, say) and remove the `[[test]] tunnel_paths` entry from `crates/sim/Cargo.toml`.

## Your goals, in this order (one commit of your own, `LB1: the Laser Battery's numbers`, amended after each)
1. **The base**: your first command's output.
2. **The numbers**, as above, in the defs. In comments, cite the design's location and don't restate its numbers.
3. **The design's checks as tests**:
   - a Laser Battery can't pass a one-tile gap, and a unit 64 su wide or less can (name the test if one already shows it);
   - it leaves a Tier 2 Tunnel by the exit path (the moved `tunnel_paths` test, on the real def);
   - a rifle shot against it loses 1 to armour;
   - from a standstill it reaches 160 su/s in about 1 s and stops in about 0.5 s;
   - ordered to Reverse, it backs up at up to 160 su/s and keeps firing at a target within its arc;
   - it shows 250 HP.
   - mobile, it engages a ground target whose edge is within 6 grid units of its centre, and not one beyond (`systems/combat.md > Range Measurement`: centre to edge);
   - deployed, it engages an aircraft at up to 7, and a Relay reaches only Prisms within 7 (name where the client's Relay highlight reads that reach, and check it follows);
   - an armed Prism's Range stays 6.
4. **Every test your change moves**: settle each from its cause, and list any your change doesn't explain. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old numbers (say which; never open a `.json`);
   - then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
5. **The docs**: `docs/architecture/` where it gives the Laser Battery's size or numbers; regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 … cargo test --workspace --test game playtest_docs::`.
6. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: RI1 (round infantry: every infantry kind round and FullArmor's reference area; it touches the defs, combat, movement and every golden) and RV1 (the Reverse order's planning and the scrape rule for blocked turns: movement, paths, tracked vehicles). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the numbers, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the Laser Battery's numbers**: the turning law, other units, the Tunnel's paths, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a definition's comment.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- the numbers as built;
- the design's checks and their tests;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks;
- your commit's hash.
