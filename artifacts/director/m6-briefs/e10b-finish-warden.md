# Task E10-2: finish E10, the Warden: the failing test, the torpedo's look, the golden, the client tests, the docs, the checks (design change 0545)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then E10's brief, for what was to be built and tested: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e10-warden.md` (its Design, Goal, Tests, Checks and Don't apply to you, but its "Your starting point"). Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read the functions you need, not whole files. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next: a foreground command that times out keeps running, and a retry queues another behind it.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-ad411bd4a0945f2c3`, one commit, `E10: the Warden (0545) WIP` (`fa28e891`), whose author ran out of context. Its notes:
- **Built:** `crates/sim/src/defs/colonists/units/warden.rs` (`MISSILES` its `attack`, `TORPEDOES` its `second_attack`; the recipe: 175 SC, 400 frames, an Exophysics Engine), in `kind_registry!`, the Heavy Portal's recipes and the robustness list; the client kind `crates/game/src/kinds/colonists/warden.rs` (`WD`, `ShotStyle::Missile` for both weapons, the basic combat panel); the Heavy Portal's E live, `Planned::Warden` gone; the editor's palette; `replay.rs`' count of 58; `replays-and-golden-hashes.md` and `sim-scenarios-and-tests-factions.md`.
- **Sim tests** (`crates/sim/tests/warden.rs`): 10 of 11 pass. `the_target_picks_the_weapon_and_each_weapon_keeps_its_reload` fails at about line 326: after 30 ticks the turret faces 36°, not 0°: the aircraft moves, so assert against the bearing to its target (or wait until it is aimed), not a fixed angle.
- **Written, never run:** the client tests in `crates/game/tests/commands/portals.rs` (E greyed, then live), `command_ui/interface/tests/colonists.rs` (the Warden's panel, D Attack Ground, no Reverse), `command_ui/resolution/tests.rs` (a right-click on an aircraft or a ground unit gives an Attack); the golden `warden` at the end of `crates/sim/tests/golden/colonists.rs` and `golden_colonists_warden` in `golden/main.rs` (counts: fifty-eight, the Colonists' thirteen), not blessed; its `expect`s (the Dragonfly and two Peacekeepers destroyed, the Warden alive) untested.

## Goal
1. **The failing test:** fix it as above, and run `cargo test -p sc_sim --test sim_gdo_colonists -- warden`.
2. **The torpedo's look:** today a client kind holds one shot style, so the torpedo is drawn as a missile. `SimEvent::ProjectileLaunched` carries `homing` (the missiles' true, the torpedo's false). If it is a small change in the client's projectile drawing (`grep -rn ProjectileLaunched crates/game/src`), let a kind give a second style for its non-homing projectiles (e.g. a slow shell's look, as a model's), and give the Warden's torpedo that; mark the look a placeholder. If it needs more than that (e.g. the sim naming the weapon), leave it and say in your report what it would take.
3. **The golden:** bless it alone (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden -- golden_colonists_warden`), with its scenario showing what E10's brief says (missiles down an aircraft, a torpedo blasting ground units) and its `expect`s true. **No other golden may move**: one that does is a bug, stop and report it.
4. **The client:** run `cargo test -p space_crystals --test game` and the lib tests E10 wrote; bless the panel snapshot (`SC_BLESS=1`, its test alone); regenerate the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`); `grep -rln Warden docs/playtest`.
5. **The checks**, once each, at the end:
   - `cargo test --workspace --no-fail-fast` to the end (`crates/ai` builds; lists naming every kind);
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - `cargo test --workspace --test sim_game design_citations` (cite, don't quote; no question numbers in comments) and `cargo test -p space_crystals --test game playtest_docs`.
   **Not run by you:** the seed sweep and the perf A/Bs.
6. **The commit:** amend E10's one commit and drop ` WIP` from its subject; its message keeps ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   Amend after each part that passes, so a handoff loses nothing.

## Running beside you
- **M10a-2**, then **M10b** (the Prayer-mobile's aimed Suppress): `suppress.rs`, `sim/casts.rs`, `sim/cast_on.rs`, `orders/cast_toward.rs`, `defs/cults/`, and in the client `command_ui/resolution.rs` (its cast targeting), `command_ui/indicators/cast.rs`, `combat_effects/casts.rs`, `templates/parts.rs`. Keep out of those (your resolution tests file is yours).

## Don't
- **The design:** don't change its numbers.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.
- **No QA shots:** the Director takes them.

## Report
At most 8 lines: the failing test (the fix); the torpedo's look (done, or what it would take); the golden (its scenario, end tick); the client tests and the snapshot; the docs; the checks and what you fixed; anything left.
