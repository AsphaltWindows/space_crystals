# Task M7b: Stasis, the interactions: orders, Transports and carriers, crushing, blocking, aircraft (design changes 0538, 0539, 0552)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is a mechanic** in the sim, the last on Stasis. Read the functions named below, not their whole files. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master. Bring in M7a-4 (the second half of "frozen in time", with 0561: stasis ends a channel), which the Director is gating now: `git merge --ff-only worktree-agent-a61db6e920f21535f`. If the gate finds something, the Director tells you. Read `crates/sim/src/stasis.rs`'s module docs first: Stasis as built (M7a-1 the cast and the freeze, M7a-3 and M7a-4 frozen in time).

## The design
- `factions/colonists/units/shield_battery.md > Stasis Shield` (read it all once, about 25 lines): its Orders, "Can't be moved by anything", "A unit already in stasis", "Stasis Shield on a unit being transported", "A Transporter put in stasis", "Not crushed", "An aircraft in stasis" lines.
- The change entries' Verification, for what is in your scope: `artifacts/designer/changes/0538-shield-battery.md` (its Stasis items), `0539-stasis-no-recast-units-only.md`, `0552-stasis-transport-edge-cases.md`.
- `systems/controls/interface.md > Pressing an unavailable command` (a refusal names its reason) and `systems/units.md > UnitCollision` (`> Crushing`, `> Ground Collision > Friendly yielding`).

## Goal
1. **Orders:** with no order given during stasis, its own orders resume when it ends; an order given during it is held and carried out after: given as usual (without Shift it replaces the queue, with Shift it goes behind), nothing running until stasis ends. M7a-1's handoff: `orders::run` runs none of its orders during stasis and a non-Shift order replaces the queue at once. Check that against the three cases (tests below); change it only where it falls short, and add `crate::stasis::holds` to `Object::holds_orders` (`crates/sim/src/orders.rs`) if the hold needs it.
2. **Can't be moved by anything:** a Transport aimed at a unit in stasis is refused (`transport::takes`, `crates/sim/src/transport.rs`); a carrier can't load it (`carry::loads`, `carry::takes` and any load order's gate, `crates/sim/src/carry.rs`); no collision response, separation, push or sidestep moves it (`movement/yielding.rs`, `movement/separate.rs`, `movement/collide*`): it is an obstacle to other units as an idle vehicle that doesn't yield.
3. **Not crushed:** Light Infantry in stasis takes no damage, so a crushing vehicle doesn't kill it, and it blocks the crusher like an idle vehicle (`movement/crush.rs`: `drives`, `space::blocks`).
4. **An aircraft in stasis** (a glider included) stays where it is in the air (`movement/air.rs`, `movement/glider.rs`; M7a-1's skip in `movement::step` may cover it: check, including air separation). Its services pause too, as M7a-4 paused the ground's (it left the aircraft's to you): a docked or landed aircraft's service and rearming, a supply chopper's work.
5. **A Shift-queued Stasis** whose target is in stasis when its turn comes is dropped (M7a-1: `stasis::takes` refuses it at its turn): a test.
6. **A Transporter put in stasis during a Transport's delay:** the unit being transported still arrives at the end of its delay, at the frozen Transporter's position (0552); the Transporter casts nothing while in stasis.
7. **The refusals name their reason** (interface.md: the same feedback as a refused order, naming it). Today `stasis::takes` refuses with `Reject::InvalidCastTarget`, which the client shows as the generic invalid-target feedback. Give the stasis refusals their own `Reject`s in `crates/sim/src/sim/gate/reject.rs` (e.g. `TargetInStasis` for a Stasis or a Transport on a unit in stasis, a carrier loading it; `TargetBeingTransported` for a Stasis on a unit in a Transport's delay), each with its `Display` line. The client's `Clicked::Refused` path (E8a-2) already turns any `Reject` but `InvalidCastTarget` into a `CommandRefused` naming it. The client's texts for them come with the Shield Battery (E11): only the least the client needs to compile.
8. **A Prism in stasis** (an open question, Q0243: `artifacts/director/questions/Q0243-a-prism-in-stasis-in-a-relay.md`; build its option 1, the working assumption): no part of a Laser Battery relay while in stasis: a frozen link breaks the chain and a frozen armed Prism doesn't fire; the relay is paused, not ended, and goes on by itself when stasis ends (`crate::relay`: its step and its chain search; M7a-4 skipped only the relaying Battery).
9. **The docs:** `crate::stasis`'s module docs, `docs/architecture/combat.md`'s Stasis entry, and the movement doc's crushing and yielding sections (`grep -rln 'Friendly yielding' docs/`).

## Tests (`crates/sim/src/sim/stasis/tests/`, a file of your own beside `frozen.rs`)
- Orders: a unit moving to A, in stasis, no order given: it goes on to A after. Given a Move to B (no Shift) during stasis: it goes to B after, not A. Given a Shift-Move to B: A, then B.
- A Transport on a unit in stasis refused, the Transporter's energy unchanged; a carrier's load of it refused.
- A unit in stasis blocking a friendly unit's path: not pushed, not sidestepping; the other goes round. An enemy crusher driving into Light Infantry in stasis: it doesn't die and the crusher is blocked.
- An aircraft and a glider in stasis: position unchanged over the 128 frames.
- A Shift-queued Stasis on a target already in stasis at its turn: dropped, no energy spent.
- A Transporter in stasis during a Transport's delay: the unit arrives at the end of its delay beside the frozen Transporter.
- Each new `Reject` returned where item 7 says.
- A relay through a Prism put in stasis: no surge reaches the armed Prism's target during; the relay fires again after, its order kept.

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no unit in stasis costs what it does now (one cheap check where a unit is moved or collided). The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- stasis transport carry crush yielding orders` and your own tests.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote).
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E5** (the Plasma Turret), then **E7** (the Star Portal and the Talon): new defs, `kind_registry!`, the Beacon's and the portals' recipes, the client's kinds and panels, new goldens. Keep out of those.

## Commits
- **One commit:** `M7b: Stasis, the interactions (0538, 0539, 0552)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first interaction works. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Not yours:** the stasis shell's look and the client's refusal texts (E11, the Shield Battery); the Shield Battery itself.
- **The design:** don't change its rules or numbers.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 9 lines: the orders (what you found, what you changed); the moves refused (Transport, carriers, collisions); crushing and blocking; aircraft and their services; the relay; the queued Stasis and the Transporter; the new `Reject`s; the tests; the checks and anything left; what E11's client needs (the `Reject`s to name).
