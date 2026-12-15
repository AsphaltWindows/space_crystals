# Task M17-U3: times in seconds: the Cults' and the Syndicate's defs, and the client's

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; **make the edits with a script** (python: an exact old/new per value, asserting each matches once), never one tool call per value; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a114ce72ee7f14969/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The simulation will later run at 32 frames a second instead of 16. Before that switch, every time in the game is written in seconds, every speed and turn rate per second, every acceleration per second squared, converted at the current rate by the helpers in `crates/sim/src/units.rs` (`secs`, `per_sec`, `per_sec2`; read their docs there), so that the switch changes one constant. The sim's tunables and constants are done; the defs are next. **At 16 nothing changes: every value converts to the very bits it has today**, so every test and every recorded game (golden) passes unchanged. A golden that moves means a value changed: find it, don't re-bless.

## Your files
`crates/sim/src/defs/cults.rs` and `defs/cults/`, `defs/syndicate.rs` and `defs/syndicate/` (a census by grep found about 160 durations and 80 speeds), and **the client's times** (`crates/game/src/`): its constants in ticks (`grep -rn -E '_TICKS|_FRAMES' crates/game/src --include=*.rs | grep -E 'const' | head -40`, e.g. `combat_effects/shimmers.rs`'s `REFRACT_SHIMMER_TICKS`) written through `sc_sim::secs`, and any bare 16 meaning the rate written as `sc_sim::TICKS_PER_SECOND` (the HUD's clock, the info panel, `conditions.rs`, the buffs' timers, the editor's fields, `shroud_view/stance.rs`). The Cults' abilities are in `f32` seconds already: leave them. The fixed clock (`sim_driver.rs`, from `TICKS_PER_SECOND`) and the replay intervals (`AUTOSAVE_TICKS`, `KEEP_INTERVAL`) stay as they are.

## How
1. **Find the fields**: the def structs' fields holding a time (`Tick`, or a `u32`/`u16` named `*_ticks`, `*_frames`, `frames`, a research time), a speed or turn rate (su or radians a tick: `max_speed`, `turn_rate`, `projectile_speed`, the movement attributes', the turrets'), an acceleration (su a tick²). Their types' doc comments say the unit. Counts, distances, shares and seconds already (`f32` seconds, `damage_per_second`) are not yours.
2. **Convert with a script**: a duration of `n` ticks becomes `secs(n/16)` (an exact decimal: `secs(0.25)` for 4); a speed `v` becomes `per_sec(16v)` and an acceleration `per_sec2(256v)`, **written as the shortest decimal that gives back the same `f32`** (`numpy.float32(v) * 16` printed with `repr`, or Rust's `{}`), so dividing gives the same bits; an expression stays an expression (`PI / 16.0` a tick becomes `per_sec(PI)`). A `u16` field takes `secs(0.75) as u16`. Write each as a **bare call** (`secs(1.0)`, not a path), importing the helpers in each file (`use crate::units::{per_sec, per_sec2, secs};`): the placeholders generator drops a field's name before a path.
3. A value that isn't a whole number of ticks can't be written in seconds: leave it, with a one-line comment saying why, and list it in your report. A doc comment that gives the design's frames keeps them (the design is at 16 until the Designer converts it).
4. Build, then the goldens (`cargo test -p sc_sim --test golden`, or the target holding them: `ls crates/sim/tests | grep -i golden`), then the rest.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (every golden unchanged; the seed sweep is in it);
- `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (the placeholders list quotes defaults' text; nothing else should move);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M17-U2**, finished, waiting for its merge: the GDO's, the Colonists' and the shared defs, converted the same way (177 durations, 65 speeds and turn rates, 40 accelerations); `drag_ratio`, a share a tick, left as it is. You both regenerate the placeholders list; the Director merges it.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M17-U3: times in seconds: the Cults' and the Syndicate's defs, and the client's`, amended as you go (commit after the first passing build). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The GDO's, the Colonists' and the shared defs** (M17-U2's, beside you), **the sim's systems** (outside `defs/`), **tests' tick literals**, **the rate**, **any golden** (none may move).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the fields converted (how many durations, speeds, accelerations, in how many files); the client's; any left in ticks and why; the checks (each, green or not; the goldens unchanged).
