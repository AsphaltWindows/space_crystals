# Task M17-S2: a map's delivery interval in seconds, at 16 with no change in play (before the switch to 32)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one built at master's code and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9b7319fdfd5aab42/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The simulation rate goes from 16 to 32 frames a second in a later phase. Before it, every timing is written so it holds at any rate, and the game plays exactly as today at 16. A map file stores a Supply Delivery Station's delivery interval in ticks: a map saved at 16 would deliver twice as often at 32.

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame` (FramesPerSecond: 16 becoming 32) and `> Units in the design docs`; `core/map.md > SupplyDeliveryStation` (DeliveryInterval).

## The map
- **The setting**: `SpawnSettings::SupplyDeliveryStation { starting_supplies, delivery_size, delivery_interval: Tick }` (`crates/sim/src/scenario/settings.rs` about 28 to 35); `DEFAULT_DELIVERY_INTERVAL = 60 * TICKS_PER_SECOND` (`crates/sim/src/defs/map/supply_delivery_station.rs:12`). The sim and the state hash use the ticks (`hash.rs` about 283, `supply_run.rs` about 140): they stay in ticks.
- **The file**: `MAP_FORMAT_VERSION = 3` (`crates/sim/src/scenario/mapdef.rs:24`); `MapDef`'s `Serialize` writes a `MapFileRef` with the version (about 260 to 276), its `Deserialize` reads a `MapFile` and refuses any other version (about 280 to 290). Replays embed the map in this format.
- **The client** shows and sets the interval in seconds already (the editor, `crates/game/src/editor/ui/fields.rs` about 95 to 127; the info panel, `hud/info_panel.rs` about 232 to 240): rate-free.
- **The files**: `maps/dev_skirmish.json`, `maps/playtest.json`; the goldens (`crates/sim/tests/golden/*.json`) embed version-3 maps and must keep loading, unchanged.

## Goal, in this order (amend the commit after each)
1. **Version 4**: the file holds a Supply Delivery Station's interval in seconds (a key that says its unit, or the same key: your call, said in the format's doc); in memory it stays in ticks, converted at load and save. A value that isn't a whole tick at the rate is refused as a bad map. Version 3 is still read, its interval in ticks at 16 (converted to ticks at the rate: exact at 16 and at 32). Any other version is refused as today. The file is written at version 4.
2. **The repo's maps** at version 4: `maps/*.json` and any other map file outside the goldens (`grep -rl '"version": 3' --include=*.json crates maps | grep -v '/golden/'`), re-saved by the code or a careful script, everything else in them unchanged.
3. **Tests**: a version-4 round trip; a version-3 file read gives the ticks it gave before; a version-4 interval that isn't a whole tick refused; the editor's field still shows and sets seconds.
4. **Docs**: where the map format is described (`grep -rln -E 'MAP_FORMAT_VERSION|map format|delivery_interval' docs | head`): the interval in seconds, version 3 read with its ticks at 16.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks): every test green, every golden unchanged (nothing in play changes at 16; a golden that moves is a fault: find why, don't re-record it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M15-SM2c** (infantry strides' docs and checks, on its own commit: `docs/architecture/`'s movement pages). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is `mapdef.rs`, `settings.rs`, the map files, their tests and the map format's docs.

## Commit
One commit, `M17-S2: a map's delivery interval in seconds`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rate itself** (it stays 16 here), **replays and DragMovement** (another phase's), **infantry strides**, **re-recording a golden** or editing one, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the format (version 4, the key, the conversions, what is refused); the maps re-saved (each file, its interval before and after); the tests; the docs; the checks (each, green or not; the goldens unchanged); any gap.
