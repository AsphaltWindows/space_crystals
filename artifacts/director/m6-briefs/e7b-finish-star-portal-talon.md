# Task E7-2: finish E7, the Star Portal and the Talon: compile, the idle circle, the tests, the golden, the docs, the checks (design changes 0543, 0549)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then E7's brief, for what was to be built and tested: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e7-star-portal-talon.md` (its Design, Goal, Tests, Checks and Don't apply to you, but its "Running beside you"). Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need. **Budget your context:** your predecessor used it all in 49 calls by reading whole files; read the functions you need, not files.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a6c24431fb5e463d0`, one commit, `E7: ... WIP` (`b63b35b6`), whose author ran out of context. **Nothing in it has been compiled but `sc_sim`'s library.** Its author's notes:
- **Built:** `crates/sim/src/defs/colonists/structures/star_portal.rs` (`StarPortal` in `kind_registry!`; the energy doorway exits; the Talon its one recipe; no upgrade); `heavy_portal.rs`' `upgrade: Some(..)` (200 Space Crystals, 640 frames); `crates/sim/src/defs/colonists/units/talon.rs` (`Talon`; the glider, turret and attack numbers). The client: `crates/game/src/kinds/colonists/star_portal.rs` (`SP`, a production panel) and `talon.rs` (`TA`, `ShotStyle::Streak`, the basic combat unit's panel), both registered in `kinds.rs`; `Planned::StarPortal` removed, the Heavy Portal's V the live Upgrade button (`tests/commands/portals.rs` updated). `robustness.rs`' two new `ObjectKind` arms.
- **Written, never compiled or run:** `crates/sim/tests/talon.rs` (registered in `sim_gdo_colonists.rs`): it imports `sc_sim::Domain`, which isn't at the crate root (use the path the other tests use, or drop that assertion); its "a bolt every 10 frames", "the aircraft dead by tick 1200" and turn-radius tolerances are guesses: check them against the design (talon.md's numbers: Aim 2 + Firing 1 + Cooldown 2 + Reload 5 = 10 frames; MaxSpeed² / MaxCentripetalAcceleration = 121 / 0.4 ≈ 300 su). The golden `star_portal()` at the end of `crates/sim/tests/golden/colonists.rs`, `golden_colonists_star_portal` in `golden/main.rs`, the counts bumped (56, the Colonists' eleven), `crates/game/tests/replay.rs` expecting 56: not blessed; its end tick (1760) may need to move so the Dragonfly dies in it. Docs edited: `docs/playtest/m3.md`, `replays-and-golden-hashes.md`, `sim-scenarios-and-tests-factions.md`.
- **Left out by its author:** the Talon's idle circle (Goal item 2). The Fusion Core's energy-weapon upgrade: not built, rightly (its research isn't in the game).

## Goal
1. **Make it compile and pass:** fix the import; `cargo test -p sc_sim --test sim_gdo_colonists -- talon`; then `cargo build --workspace --all-targets` and fix what breaks (`crates/ai`, `crates/game`): only what no longer compiles.
2. **The Talon's idle circle, 1.5 grid units** (`factions/colonists/units/talon.md`, its placeholder stats' GliderMovement line): today every Glider circles on one shared radius, `Air::idle_circle_gu` (1.0, `crates/sim/src/tuning/air.rs`), read by `Glider::idle_radius()` (`crates/sim/src/movement/glider.rs`, about line 114; used about lines 214 and 283). Give a Glider type its own: an optional idle circle on `MovementAttrs::Glider` (`crates/sim/src/defs/units.rs`), the tuning's value when a type gives none, kept on `Glider` (built from the def in the same file) so `idle_radius` reads it. Every other Glider keeps 1.0 and no golden but yours may move. The Talon's def gives 1.5. Update `glider.rs`' module docs (its Circling bullet). **Don't edit** `docs/architecture/movement-and-collision.md` (M7b-2 is editing it): name in your report the line there that should say a type may give its own circle. A test: an idle Talon circles at about 96 su from its orbit.
3. **The client tests** (`crates/game/src/command_ui/interface/tests/colonists.rs`): the Star Portal's panel (Q Talon, X Cancel Production, C Set Rally Point), the Talon's (as the Sparrow's), the Heavy Portal's live Upgrade button; `the_colonists_commands`' list if it needs the two kinds.
4. **Bless** the panel snapshot (`SC_BLESS=1`, its test) and your golden alone (`SC_BLESS=1`, its test by name), once its scenario shows what E7's brief says (a Heavy Portal upgraded to a Star Portal trains a Talon that shoots down an enemy aircraft): move its end tick if the kill comes later. **No other golden may move**: one that does is a bug, stop and report it.
5. **The docs:** regenerate the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`); check `grep -rln 'Star Portal' docs/playtest` and the two architecture docs E7 edited.
6. **The checks**, once each, at the end:
   - `cargo test --workspace --no-fail-fast` to the end (lists that name every kind, e.g. the building armours or the transform recipes, may need the two new kinds: E5 added its turret to them);
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote) and `cargo test -p space_crystals --test game playtest_docs`.
   **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.
7. **The commit:** amend E7's one commit and drop ` WIP` from its subject; its message keeps ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   Amend as you go, once it compiles, so a handoff loses nothing.

## Running beside you
- **M7b-2** (Stasis's interactions): `crates/sim/src/stasis.rs`, `crates/sim/src/sim/stasis/`, `buffs.rs`, `movement/scratch.rs`, `movement/yielding.rs`, `movement/air.rs`, `docs/architecture/combat.md`, `docs/architecture/movement-and-collision.md`. Keep out of those (`movement/glider.rs` is yours to touch, narrowly, for item 2).
- Later **M7c** (the relay: `relay.rs`). Keep out of it.

## Don't
- **The design:** don't change its numbers.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.
- **No QA shots:** the Director takes them.

## Report
At most 8 lines: what didn't compile and the fixes; the idle circle (the field, its default); the sim tests (which guesses were wrong); the client tests; the golden (its end tick) and the snapshot; the docs (and the movement doc's line to update); the checks and anything left.
