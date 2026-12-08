# Task M10b: the aimed Suppress in the client: F awaits a point, its wedge, its cancel (design change 0560)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is client UI**, small. Keep tool output short (head, grep, cut, `-q`), and read the functions named here, not whole files.

## Your starting point
Your worktree starts at origin/master. Bring in M10a (the sim's CastArc and the aimed Suppress), which the Director is gating now: `git merge --ff-only worktree-agent-ae2351c4bb16abdf5`. If the gate finds something, the Director tells you. M10a also left you: the `CastToward` order's row in the client's order table (`crates/game/src/command_ui/orders.rs`, `untargeted`, a placeholder): show its point as the other targeted orders show theirs, if that is a small change.

## The design
- `systems/mechanics/energy_and_effects.md > Targeted direction cast` (and `> Cast source (like a turret)`), `factions/cults/units/prayer_mobile.md` (Suppress: press F, left-click a point; the 90°, 5 grid-unit screech arc centred on that direction).
- `systems/controls/interface.md`: how a command awaiting a target behaves (left-click gives it, right-click and Escape cancel it), as for the other targeted commands.
- The change entry `artifacts/designer/changes/0560-cast-source-and-aimed-suppress.md` (Implementation impact: "Suppress: now an AwaitingTarget (point) command on F; right-click/Escape cancels targeting").

## As built
- **The sim (M10a):** F's command is `Command::Cast { casters, ability: AreaAbility::Suppress, at }`, `at` now the clicked point (its direction aims the arc; the caster's own position aims along its facing); `AbilityArea::Toward { arc }` (was `Ahead`); a point outside the caster's CastArc makes the cast an order (it turns, screeches, stands): the gate's answer, nothing for the client to decide. `SimEvent::Cast { facing }` carries the aim direction.
- **The client today:** F sends Suppress at once with the caster's position (`crates/game/src/command_ui/interface/templates/parts.rs`, the Prayer-mobile's R and F). Casts that await a point: the Shrine's Q and W and the Radar Station's Scan: their targeting (`crates/game/src/command_ui/resolution.rs`, about line 470: which point a cast takes, `AbilityArea::AnyPoint => target.on_map`), their indicator while awaiting (`crates/game/src/command_ui/indicators/cast.rs`: a ring of the ability's radius under the pointer), the feedback (`command_ui/feedback.rs`) and the names and hints (`interface/commands/names.rs`). The screech's look after the cast: `crates/game/src/combat_effects/casts.rs` (from `SimEvent::Cast`'s `facing`).

## Goal
1. **F awaits a point:** pressing F with a Prayer-mobile selected awaits a point, as the Shrine's casts do; a left-click on the map (or the minimap, if the other point casts take it there) sends Suppress at that point; right-click and Escape cancel, nothing sent. Any point on the map is a target (direction only: no sight needed). Inspire (R) stays instant.
2. **Its indicator while awaiting:** the screech's wedge from the vehicle toward the pointer: 90°, 5 grid units, centred on the direction to the pointer, in the Cast pointer's colour (a placeholder look, as the ring is). Mark the look a placeholder.
3. **After the cast:** the screech's look already follows `SimEvent::Cast`'s `facing`; check it is drawn along the aim (a test or the panel's QA by the Director).
4. **The texts:** F's hint names it a click on a direction; the regenerated controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`); the player's guide where it describes Suppress (`grep -rln Suppress docs/playtest`).

## Tests
- The client's command UI tests (the Prayer-mobile's, beside the Shrine's point-cast tests): F awaits a point and sends nothing; a left-click sends `Command::Cast` of Suppress at the clicked point; right-click and Escape cancel; R still sends Inspire at once.
- The indicator: the wedge's direction and size for a pointer ahead and behind (a unit test of its geometry).
- No golden may move (the client's goldens and the panel snapshot: re-bless the snapshot only if F's entry changes, and say why).

## Checks
- **While you work:** `cargo test -p space_crystals --test game` and the client's lib tests you touch.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (cite, don't quote) and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs. **One cargo command at a time, each with run_in_background**, waiting for its notification before the next (a foreground command that times out keeps running, and a retry queues another behind it).

## Running beside you
- **E10-2** (the Warden): its def, the Heavy Portal's panel, the client's kinds, its projectile look (`combat_effects`' projectile drawing), a new golden, `command_ui/resolution/tests.rs`. Keep out of those: if you need a test in `resolution/tests.rs`, put it in a file of your own.

## Commits
- **One commit:** `M10b: the aimed Suppress in the client (0560)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once F awaits a point and a click sends it. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Not yours:** the sim (M10a is merged: change nothing there).
- **The design:** don't change its rules or numbers.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.
- **No QA shots:** the Director takes them.

## Report
At most 8 lines: F awaiting a point (where); the click and the cancels; the wedge; the screech's look after; the texts and docs; the tests; the checks and anything left.
