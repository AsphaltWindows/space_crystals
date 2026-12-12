# Task M8-6b: the client draws the anchor, the tether and the disabled look (design changes 0567, 0571, 0572, 0573)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-5a merged: the anchor in flight). Seed your build cache, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a79a83588e555e661/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `systems/mechanics/anchored_teleport.md > Stage 1: launch`: the anchor **seen by every player who sees the space it crosses**, flying straight over everything (no lob); no vision of its own.
- `systems/mechanics/disable.md > Rules`, its last bullet, **Shown**: a visible tether line between the caster and the target, and a disabled look on the target, to every player who sees them.
- Their looks are placeholders until the art pass: simple shapes and colours of your choosing, distinct from the stasis shell and from beams.

## As built
- **The sim's readers:** `Sim::anchor_of(id) -> Option<(Vec2, Anchor)>` (its position now, `crate::anchor::Anchor { from, to, launched, lands_at }`; an anchor lives on its caster's `Object::anchor`); `Sim::disabled_of(id)` (`Disabled { caster, until }` on the target's `Object::disabled`); the events `SimEvent::{AnchorLaunched, AnchorFizzled, Disabled, DisableEnded}`.
- **The client's models:** `crates/game/src/combat_effects/projectiles.rs` (a flying thing drawn while over a tile the viewer sees), `combat_effects/beams.rs` (a line between two objects, seen by whoever sees either), `combat_effects/stasis_looks.rs` (a look on a unit while a state lasts, and its tests); `combat_effects.rs` (where effects are registered); the fog's per-viewer visibility (grep how `projectiles.rs` asks whether a point is Visible).

## Goal
1. **The anchor** (`combat_effects/anchors.rs`): drawn at its position each frame (interpolated between ticks as projectiles are), while that point is over a tile the viewer sees; gone when it fizzles or its caster shifts (M8-5b's teleport clears it as a fizzle does: just read `anchor_of`).
2. **The tether** (`combat_effects/disables.rs`): a line from the caster to the disabled target while the Disable lasts, seen by a viewer who sees either end.
3. **The disabled look:** on the target while it is disabled, seen by whoever sees it.
4. All three follow the replay viewer's vision as the other effects do (nothing to build for it if they use the same visibility query).

## Tests
Beside `stasis_looks.rs`' (or `combat_effects`' own tests), with sims built as they are:
- an anchor in flight is drawn at its position over a seen tile, not over a fogged one, and not after it fizzles;
- the tether is drawn while the Disable lasts, seen from either end's side, gone when it ends;
- the disabled look is on the target while it is disabled, and gone after;
- **The docs:** where the client's combat effects are described (grep `docs/architecture` for "stasis shell" or `stasis_looks`): the three looks.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. Not the seed sweep, `ai_games` or perf.

## Running beside you
- **M8-5b** (Phase Shift: `crates/sim`, the client's `viewer_events.rs` and its table) and **the M9 phases** (`crates/game/src/front_end*`, `crates/game/src/replay*`, `lib.rs`' `AppConfig`). Keep out of those; your files are `crates/game/src/combat_effects*` and its docs.

## Commit
One commit, `M8-6b: the client draws the anchor, the tether and the disabled look (0567, 0573)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The buttons, hotkeys and targeting** (M8-6a) and **the Psion's def** (M8-7).
- **The sim:** change nothing in `crates/sim`; if a reader you need is missing, say so in your report.
- **The design:** don't change its rules; a gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: each look (what it is, when it's seen); the tests and checks; anything left. Then **Handoff**, at most 3 lines, for M8-7 (what its QA shots should show).
