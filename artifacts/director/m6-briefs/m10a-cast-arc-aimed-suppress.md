# Task M10a: every caster's CastArc; Suppress becomes a targeted direction cast (design change 0560), the sim

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is a mechanic** in the sim. Read the functions named below, not their whole files. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master (Stasis's interactions, M7b, merged): nothing to bring in.

## The design
- `systems/mechanics/energy_and_effects.md`: `> Cast source (like a turret)` (new), `> Cast archetypes > Instant cast`, `> Targeted direction cast` (new), `> Targeted unit cast > Casting and the caster's orders`, `> Queueing`, `> Used by`.
- `factions/cults/units/prayer_mobile.md`: its Energy, Suppress and placeholder stats (its CastArc 90° in all).
- The change entry `artifacts/designer/changes/0560-cast-source-and-aimed-suppress.md`: its Verification is your acceptance.

## As built
- **Suppress today** (`crates/sim/src/suppress.rs`, its module docs first): an instant cast, no target: F sends `Command::Cast` with the caster's position, and the screech arc ([`in_arc`]) runs from the vehicle's centre along its **facing**, 45° each side, out to 5 grid units. The area abilities' casts: `crates/sim/src/sim/casts.rs` (`check_cast`, `can_cast`, `cast`; `AbilityArea`, `defs/cults/abilities.rs`). Inspire (R, round the vehicle) is unchanged.
- **0559's rule for the targeted unit casts**: `Sim::casts_at_once` (`crates/sim/src/sim/cast_on.rs`): a cast in range is made at once, the caster's orders kept; otherwise it becomes its order (`OrderKind::CastOn`, `orders::cast_on`'s approach, `Sim::step_casts` casting at its turn and ending the order, leaving it standing).
- **The Prayer-mobile** (`defs/cults/units/prayer_mobile.rs`): a wheeled vehicle with a fixed turn radius (it turns only while driving).

## Goal
1. **Every caster has a cast source with a CastArc** (`> Cast source (like a turret)`): a def attribute, 360° unless a type gives another (the Shield Battery, the Transporter, the Shrine: 360°; the Prayer-mobile: 90° in all). The targeted unit casts keep their behaviour (360°: `casts_at_once` unchanged in effect); put the arc test where 0559's rule is, so one place decides "at once or an order" for both archetypes.
2. **Suppress, a targeted direction cast** (`> Targeted direction cast`): the cast carries a point; its screech arc (90°, 5 grid units) is centred on the direction from the vehicle to that point instead of its facing. The point sets the **direction only**: no approach, no range on the point (a point 20 GU away within the arc: at once, the arc still 5 GU). A point at the vehicle's own position (no direction) screeches along its facing, as today (the computer players send that: they keep their behaviour; say so).
3. **Within the CastArc** (the direction within 45° of its facing): it screeches at once and keeps its orders (driving on). **Outside**: the cast becomes its order (as `CastOn` is: without Shift it replaces its orders): it drives round its turning circle toward the point until the direction is within its arc, screeches, then stands. Energy is spent at the screech, not at the order; if it can no longer cast at its turn (no energy, stunned, in stasis...), the order is dropped with `SimEvent::OrderDropped`, as `step_casts` does. Queueing (Shift): as `> Queueing` says for this archetype.
4. **The gate** (`check_cast`): the point must be finite (`Reject::OffMap`); as the doc says on the point's sight or the map (direction only: likely neither). Whatever the client needs to aim (e.g. the event the screech's look is drawn from) carries the direction: name it in your report for the client phase (M10b).
5. **The docs:** `crate::suppress`'s and `sim/casts.rs`' module docs, `sim/cast_on.rs`' (the one rule), `docs/architecture/combat.md` (or wherever the casts are listed: `grep -rln 'casts_at_once\|Suppress' docs/architecture`).

## Tests (beside `suppress.rs`' tests, or `sim/cast_on/tests`)
- 0560's Verification: a Prayer-mobile driving north; a Suppress at a point north-east within 45°: it screeches toward the point at once and keeps driving north; units in the 90° arc toward the point, up to 5 GU, can't attack for 4 s, and one ahead but outside that arc can.
- A point behind it: it curves round until the direction is within 45° of its facing, screeches, then stands (its order over, no move left).
- A point 20 GU away within the arc: at once; a unit 6 GU away in that direction isn't suppressed.
- The order dropped when its energy is gone before its turn; the energy spent once, at the screech.
- A targeted unit cast (e.g. the Transporter's Transport) unchanged: in range at once, otherwise an order.

## Behaviour, goldens, perf
- **Goldens:** a Cults golden with a Suppress (sent at the caster's position) must not move. Any golden that moves is a bug: stop and report it.
- **Perf:** nothing per tick but the new order's step for a unit carrying it.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- suppress cast casts` and your own tests.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote).
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E9** (the Demolisher): a new unit def, `kind_registry!`, the Heavy Portal's recipes, the client's kinds and panels, a new golden. Keep out of those.
- The Director is gating **M7c** (the Laser Battery relay: `relay.rs`, the relay's lines in `docs/architecture/combat.md` and in `crate::stasis`' docs): if you edit `combat.md`, keep to the casts' lines.

## Commits
- **One commit:** `M10a: every caster's CastArc; Suppress aimed at a point (0560)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the aimed screech works within the arc. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Not yours:** the client (M10b: F awaiting a point, cancelling, the arc's look); only the least it needs to compile (e.g. F sending the caster's position, as today).
- **The design:** don't change its rules or numbers. Where it leaves a case open, mark a placeholder as the module docs do and name it in your report.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the CastArc (where, the defaults); the aimed Suppress (the command, the arc); at once or an order (the one rule; the turning order); the gate; what the client needs (M10b: the command's point, the event with the direction); the tests; the docs; the checks and anything left.
