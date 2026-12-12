# Task M8-5a2: finish M8-5a (Anchored Teleport's first stage): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work": its rules on reading, tests, comments, context and handoff apply. Then M8-5a's brief, for its goal, design and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-5a-phase-anchor.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`); **don't read the whole diff**: read what an error or a failing test points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-4b2 merged). Bring in M8-5a's work-in-progress (one commit, made on the same master), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 44d04894 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac5ab47b45832d2be/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M8-5a wrote (its report; `sc_sim` builds, **the workspace's last build failed, no test has run**)
- **Data:** `SpellDef::Anchor(AnchorDef { speed, max_distance (GU), cost, cooldown })`, every arm of `needs`, `key`, `cooldown`, `is_free` and the accessors, an `anchor()` accessor; `SpellKey::Anchor` (hash sub-tag 2); `Ruleset::check` refuses a speed or max distance not above 0 (NaN too); a free anchor with cooldown 0 is refused by the existing rule. A check test and a structure test (`ruleset/check/tests.rs`, `ruleset/tests.rs`), unrun.
- **State:** `crate::anchor::Anchor { from, to, launched, lands_at }` on `Object::anchor`, capability tag 46, saved and hashed only while set. `Anchor::launch`: the flight `ceil(reach / speed)`, reach `min(length, max)` (so a clamped flight is exactly 32 ticks); `Anchor::at(tick)` an f32 lerp by elapsed ticks.
- **Launch:** `Ability::PhaseAnchor { at: Vec2 }` (`Eq` dropped from `Ability`'s derive: `Vec2` isn't `Eq`; the sim built). The gate (`sim/gate/orders.rs`) refuses a non-finite point (`OffMap`), clamps the point onto the map, then `Sim::check_anchor`: no illusion, `CoolingDown` first, then a new `Reject::AnchorInFlight`, then energy. `use_ability` calls `Sim::launch_anchor` (`sim/anchor.rs`): the cost paid, the cooldown started, the anchor set, `SimEvent::AnchorLaunched { unit, from, to, lands_at }`, the orders kept.
- **Fizzle:** `Sim::step_anchors` (the economy phase, right after `step_disables`) clears anchors with `lands_at <= tick`, with `AnchorFizzled { unit, at: to }`. A removed caster takes its anchor with it, no event. A Transport doesn't touch it (the position is derived). Reader: `Sim::anchor_of(id) -> Option<(Vec2, Anchor)>`.
- **The client:** after that build it added the two events' arms in `crates/game/src/viewer_events.rs` (`AnchorLaunched` → `self.object(unit)`; `AnchorFizzled` → `Audience::Seen(Sighting::at(at))`), uncompiled.
- **Tests:** all the brief's cases in `crates/sim/src/anchor/tests.rs`, unrun; the docs written (the module docs, `docs/architecture/combat.md`' "Anchored Teleport").
- **A gap it found:** a caster that goes into a carrier, a building or a Tunnel network leaves the map with its anchor; if it comes out after `lands_at`, the anchor fizzles at the exit, late.

## Goal, in this order
1. **Build the workspace:** fix what's left (the viewer's arms, any other exhaustive match in the client or the AI, the tests' compile errors in `anchor/tests.rs`: check `SimConfig::DEBUG`, `transport_of`, `ability_cooldown` and the import paths). The client's viewer-event table (`crates/game/src/viewer_events/tests/table.rs`) needs a row per new event, beside `Disabled`'s (`AnchorLaunched`: happening to its caster, `[W, W, N, W]` as `Disabled`'s if it matches; `AnchorFizzled`: seen where it was, as other place-only events in that table). Amend.
2. **The tests green:** `cargo test -p sc_sim --lib -- anchor:: ruleset::` and `capabilities` (`tags_are_unique`); fix each (a wrong scene: fix the test; a wrong rule: fix the code, as the design and M8-5a's brief say). The likeliest to fail: the tick boundaries in the fizzle and cooldown tests. Amend after each.
3. **The gap:** the flight ends at `lands_at` wherever its caster is (`systems/mechanics/anchored_teleport.md > Stage 2: teleport`, "Not used before the flight ends"): an anchor whose caster is inside a carrier, a garrison or a Tunnel network fizzles at `lands_at` as on the map (its event at `to`). A test with an existing carrier and a test caster def that can board it. (A caster inside can't cast: `systems/mechanics/carrying.md`, "Can't fire or cast"; nothing to build for that here.)
4. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (no design change numbers in comments: cite `path/file.md > Section`); `cargo test -p space_crystals data::` and the client's tuning test program.

## Running beside you
- **M9-R1b** (replay saving: `crates/sim/src/replay.rs`, the client's `replay*`, `front_end*`). Keep out of those.

## Commit
Amend M8-5a's commit as you go; at the end its subject is `M8-5a: Anchored Teleport's first stage: a launched anchor in flight (0567, 0573)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Phase Shift** (the teleport, the arrival, invariants): M8-5b's. **The Psion's def:** nothing yet (M8-7).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit (never a cherry-picked one other than M8-5a's, which is yours to finish).
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed (each test: green, or fixed how); the gap's fix; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M8-5b (the anchor's reader, the boundary tick, how a shift clears it) and M8-6 (what the client reads).
