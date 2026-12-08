# Task M10a-2: finish M10a, the CastArc and the aimed Suppress: the tests, the goldens, the docs, the checks (design change 0560)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M10a's brief, for what was to be built and tested: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m10a-cast-arc-aimed-suppress.md` (its Design, Goal, Tests, Checks and Don't apply to you, but its "Running beside you"). Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short (head, grep, cut, `-q`), and read the functions named here, not whole files.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a00b6a7244e142c35`, one commit, `M10a: ... (0560) WIP` (`459623d9`), whose author ran out of context. It builds with no warnings; **no test has been run**. Its notes:
- **The CastArc:** `ObjectDef::cast_arc` (radians in all), `math::TAU` by default (`ObjectDef::NONE`, `defs/defaults.rs`); the Prayer-mobile's `PI/2`.
- **The one rule** (`crates/sim/src/sim/cast_on.rs`): `within_cast_arc(kind, pos, facing, at)` (a point at the caster's own position is within); `Sim::casts_at_once(caster, at, in_range)` decides at once or an order for both archetypes: within the arc, in range, and not already on a `CastOn` or `CastToward` order. The unit casts call it with the target's position and `in_cast_range`.
- **The aimed Suppress:** `AbilityArea::Ahead` renamed `Toward { arc }` (sim and client); `Sim::cast` (`sim/casts.rs`) centres the arc on the direction to `at`, or on the facing when `at` is the caster's position; `check_cast` gives `Checked::Cast` when the rule says at once, else `Checked::Order { OrderKind::CastToward { ability, at }, queue: false }`; the point only has to be finite (`Reject::OffMap`).
- **The turning order:** `OrderKind::CastToward` (`orders/registry.rs`, hash tag 52, `moves: true`; `crates/sim/src/orders/cast_toward.rs`): a fixed-turn-radius vehicle drives leg after leg to `round_point` (twice its turn radius to the side of the point, the other side when the point is inside that circle: a placeholder), other movers turn in place (`turn_to`); once the point is within its arc, or a leg fails, it halts, and the step after 5a (`Sim::step_casts`, now a `Casting` enum, and `Sim::cast_toward`) casts if it can (`can_cast`, the arc) or drops the order with `SimEvent::OrderDropped`. Energy is spent at the screech.
- **Queueing:** a `Command::Order` of `CastToward` is refused (`Reject::LacksAbility`): Suppress isn't Shift-queueable by its doc.
- **For the client (M10b):** F sends `Command::Cast { casters, ability: Suppress, at: the clicked point }`; `SimEvent::Cast { facing }` carries the aim direction.
- **Placeholders marked:** the CastArc's value, the side of the turning circle, and that a unit-cast caster with a narrower arc doesn't turn (none exists).

## Goal
1. **The tests** (beside `suppress.rs`' tests, or a `sim/cast_on/tests` file of your own): every item of M10a's Tests list. Item 2 (a point behind it) must show the curve: its facing turning while it drives, the screech when the direction comes within 45° of its facing, then standing still with no order. Also: a `CastToward` sent as an Order refused; a non-finite point `Reject::OffMap`; the Prayer-mobile def test asserting its `cast_arc`. Where a test shows a real bug, fix the code and say so.
2. **The goldens:** run `cargo test -p sc_sim --test sim_golden`. The Prayer-mobile golden (`crates/sim/tests/golden/prayer_mobile.rs`) sends its Suppress at a fixed point (`point(6,12)`), which now aims it. If it moves: first make its command keep the old meaning (the vehicle's own position at that tick, or a point straight ahead of it, so the screech goes along its facing as before); if it still differs only through this design change, re-bless it alone (`SC_BLESS=1`) and explain in the commit message and report. Any other golden moving is a bug: stop and report it. The soak (`tests/pairings/soak/fight.rs`) sends the caster's position: check it still passes.
3. **The docs:** `crate::suppress`'s and `sim/casts.rs`' module docs (the facing arc becomes the aimed one; the turning order), `sim/cast_on.rs`' (the one rule), `orders/cast_toward.rs`', and the casts' lines in `docs/architecture/combat.md` (`grep -n 'Suppress\|casts_at_once' docs/architecture/*.md`).
4. **The checks**, once each, at the end:
   - `cargo test --workspace --no-fail-fast` to the end;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - `cargo test --workspace --test sim_game design_citations` (cite, don't quote).
   **Not run by you:** the seed sweep and the perf A/Bs. **One cargo command at a time, each with run_in_background**, waiting for its notification before the next (a foreground command that times out keeps running, and a retry queues another behind it).
5. **The commit:** amend M10a's one commit and drop ` WIP` from its subject; its message keeps ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   Amend after each part that passes, so a handoff loses nothing.

## Running beside you
- **E9-2** (the Demolisher: its def, `kind_registry!`, the Heavy Portal's recipes, the client's kinds and panels, a new golden `colonists_demolisher` and the goldens' counts, `docs/architecture/movement-and-collision.md` and `sim-scenarios-and-tests-factions.md`). Keep out of those.

## Don't
- **Not yours:** the client (M10b), but what it needs to compile; `artifacts/director/hash-tags.md` (the Director adds tag 52).
- **The design:** don't change its rules or numbers.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: the tests (and any real bug found, with its fix); the curve round (what the test shows); the goldens (the Prayer-mobile's: moved or not, and why); the docs; the checks and what you fixed; anything left for M10b.
