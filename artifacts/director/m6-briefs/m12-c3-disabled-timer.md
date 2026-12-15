# Task M12-C3: the disabled vehicle's timer for its owner

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adb4dd6b7d87c1e92/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`/home/iv/dev/space_crystals/artifacts/designer/design/systems/mechanics/disabled.md > Shown`: the disabled look to every player who sees the vehicle (built), and a timer for its owner (not built; its look a placeholder).

## The map
- **The look:** `crates/game/src/combat_effects/disables.rs`: `DisabledMark`, `disabled_marks`, `disabled_mark` (a ring on every disabled object the viewer sees), drawn in `combat_effects/draw.rs`; its test `combat_effects/psion_looks_tests.rs`, `the_disabled_look_is_on_the_target_for_whoever_sees_it`.
- **The model for the timer:** the blight mark's owner timer, `combat_effects/buffs.rs` (`BlightMark`'s timer, `TIMER_FULL_SECONDS`, its module docs; drawn in `draw.rs`; tested in `combat_effects/blight_mark_tests.rs`): a short bar, as long as the seconds left over a full bar's seconds, for the owner alone. Reuse its shape: share a helper rather than copy it, if that is a small change.
- **The sim's timer:** `Object::disabled` (`sc_sim::disabled::Disabled`) or `Sim::disabled_of(id)`: find the ticks left there.

## Goal (commit after the first passing step, amend after each)
1. **The timer:** under the disabled look, for the vehicle's owner alone; its look and its full bar's seconds marked **Placeholder (not in the design: ...)**.
2. **Its test**, beside the disabled look's: the owner sees the timer, shrinking as the seconds go; another player who sees the vehicle sees the look without the timer.
3. **Generated files:** `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (the placeholders list gains the timer's marks; nothing else should move).
4. **Docs:** `docs/architecture/client-architecture-visuals.md`, where the disabled look is described (`grep -n -i disabled docs/architecture/client-architecture-visuals.md`). Cite design locations; never quote them.

## Checks, once each at the end
- your test by name;
- `cargo test -p space_crystals --lib` and `cargo test -p space_crystals --test game` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **M12-C2**, Refract in the client: the panels (`command_ui/`), `fog/sight.rs`, `object_render`, `combat_effects/shimmers.rs`; it regenerates the snapshot and the playtest docs, and may write in `docs/architecture/client-architecture-visuals.md` (keep to your own paragraphs there). If both of you move the placeholders list, the Director merges it.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M12-C3: the disabled vehicle's timer for its owner`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim**, **Refract**, **the panels**, **sounds**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines: the timer (where, its look, any helper shared); its test; the generated files (what moved); the docs; the checks (each, green or not).
