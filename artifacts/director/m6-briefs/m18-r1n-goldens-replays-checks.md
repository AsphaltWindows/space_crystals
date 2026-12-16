# Task M18-R1n: Range from the attacker's centre: the goldens, the recorded replays, the checks (the last of fourteen phases of M18-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master (the make-way work merged, its goldens re-recorded). Bring in this task's commit (made on the make-way work's, which master now has with its goldens), seed your build cache from the last phase's worktree (built at nearly its code) and build, in the background:
`git cherry-pick 631c98f0b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af7a78eac5cc2ed1a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/combat.md > Range Measurement` (the attacker's own size doesn't add to its reach; acquisition reach measured the same way; from the firing unit's or structure's centre to the target's shape; ground points from the centre; everything defined as weapon Range likewise; Proximity unchanged; Melee); `systems/controls/command_behaviors.md > Proximity` (unchanged), `> AttackingObject` (step 2); `systems/mechanics/garrisoning.md` (an occupant's Range from the garrison's centre, with a bonus); `factions/cults/structures/garrison.md` (Range bonus), `factions/gdo/structures/bunker.md`, `factions/cults/units/bastion.md` (Weapons inside; Range); `systems/mechanics/disable.md`, `systems/mechanics/damage_by_distance.md`; LeashRange in `factions/colonists/units/demolisher.md`, `shield_battery.md`, `psion.md`; the relay in `factions/syndicate/units/laser_battery.md`. The design's frame numbers are at 16 frames a second.
- Blocked near the target: `systems/controls/command_behaviors.md > MovingToObject > Blocked near the target`, `> AttackingObject > Blocked by its own side`.
- Blocked near the target from the centre: `systems/controls/command_behaviors.md > MovingToObject > Blocked near the target`, `> AttackingObject` (Within 3 grid units of the target; Blocked by its own side).

## What is done (commit `631c98f0b`, WIP)
- **The measure**: Range and MinRange from the attacker's centre to the target's shape (`Shape::range_to`, `combat::range_distance`, `reaches`, `reaches_point`); melee and Proximity edge to edge (`Shape::gap`); every user of weapon Range moved to it (the scan, the chase, pursuit braking, the casts, the relay, damage by distance); occupants fire from the garrison's centre.
- **The acquisition reach's weapon part is the Range alone**; leashes from the creator's centre (the client's leash ring too); **blocked near the target** within 3 grid units from the unit's centre to the target's shape (`movement/stuck.rs`).
- **The garrisons' bonuses by kind** (`OccupantFire`) and **damage by distance at point-blank** (half the attacker's shorter side).
- **The tests moved**, each with its cause in its doc; the corridor test (`reach_inset`'s `no_room.rs`: the last Peacekeeper's chase drops in tick 223) and the second row's scene (seven Peacekeepers, a margin of 229 ticks) green; the docs (`docs/architecture/`, `docs/movement.md`); fmt, clippy, `design_citations`, `playtest_docs` green.
- **The last full run, on the make-way work** (before its goldens were re-recorded): only 45 goldens, the lib's golden and the two recorded replays fail. On master now (the make-way work's goldens re-recorded), expect about 44 goldens.

## Goal, in this order (amend the commit after each)
1. **The list**: `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moved).
2. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`: it cuts a whole run's later failures), then `grep -c FAILED` and `grep -c 'test result'` on it, and `grep FAILED` for the list. Only the goldens, the lib's golden (`combat::projectiles::golden::golden_area_attacks_with_test_throwers`) and the two recorded replays (`starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash`, `crates/sim/tests/starting_exploration.rs` about 270; the client's `replay::golden_games_play_back_in_the_client`, `crates/game/tests/replay.rs` about 488) should fail. Any other failure: find why; one the rules explain, moved, checked by hand, its doc saying so; else report it.
3. **The goldens' causes**: `cargo test --workspace --test sim_golden 2>&1 | grep -E 'FAILED|diverges at tick' > target/goldens.txt` gives each golden's first diverging checkpoint. Range touches nearly every fight, so the cause to check is when: a golden must diverge in the checkpoint interval holding its first combat event or after it (an attack or a scan acquiring a target, a shot, a garrison's occupant firing, a leash's reach, a unit blocked near its target). Find each golden's first such tick with one throwaway print (in the scan's acquisition and at a shot; taken out after) and one run of all the goldens; list them beside the diverging ticks. A golden diverging before its first combat event isn't re-recorded: trace it and report it.
4. **Re-record** the goldens that pass that check (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`, or all at once with no name; a golden whose script asserts a fight's outcome: its asserts hold, read from its run, or report it; a game whose end moves: its end tick set as its own doc comment says, as `VERSUS_END` in `golden/cults.rs` and `golden/syndicate.rs`, nothing else in a script), then the lib's golden and the two recorded replays: find how each takes its recording (grep each test for its file and any `SC_BLESS`), re-record it, and see it green.
5. **The checks** below, the full run first.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` as in goal 2: no failure;
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M15-AP2a** (the approach planner: a new module in `crates/sim/src/orders/` and its lib tests, on your commit's code; no goldens). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the goldens, the recordings, the generated list and the checks.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M18-R1: Range from the attacker's centre; the garrisons' range bonuses`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rules' code** (`shape.rs`, `combat/`, `orders/`, `movement/`): a failure the rules don't explain goes in your report; **infantry's shapes** (round, a later phase's), **melee's measure**, **Proximity**, **the approach planner**, **the client's code**, **the computer players**.
- **The goldens' causes**: a golden diverging before its first combat event isn't re-recorded: it goes in your report, with its diverging tick and its first combat tick.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the full run (the two counts; any failure beside the goldens and the replays, what you found); the goldens (how many re-recorded; any diverging before its first combat event, by name, both ticks; the scripts' asserts); the lib's golden and the two replays; the checks (each, green or not); any gap.
