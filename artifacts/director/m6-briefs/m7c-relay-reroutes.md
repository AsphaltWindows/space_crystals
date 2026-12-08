# Task M7c: the Laser Battery relay with Prisms in stasis, its locks kept and rerouted (design changes 0563, 0564)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is a mechanic** in the sim, small: one module (`crates/sim/src/relay.rs`, about 390 lines) and its tests. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master. Bring in M7b (Stasis's interactions, with 0562: nothing can affect a unit in stasis), which the Director is gating now: `git merge --ff-only worktree-agent-a5fcd5781200c38df`. If the gate finds something, the Director tells you. Read `crates/sim/src/stasis.rs`'s module docs once (Stasis as built, its parts on what a unit in stasis takes no part in) before `crate::relay`'s.

## The design
- `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`: read it all once (about 50 lines), above all its **Chain breaks** and **A Prism in stasis** paragraphs, and **The relay**'s first bullet (each Battery locks onto its nearest Prism that leads to the target).
- The change entries `artifacts/designer/changes/0563-prism-in-stasis-relay.md` and `0564-relay-reroutes-on-chain-break.md`: their Verification is your acceptance.

## As built (read `crate::relay`'s module docs first)
- `relay::step` finds every relaying unit's chain again **each tick**: a breadth-first search from the target through the owner's Prisms (`prisms`, `search`), the unit locking onto its nearest Prism within reach that leads there (`Relay::Lock(chain)`). No chain left ends the order. So a destroyed link or one out of range already reroutes when another path exists (0564 is mostly built: check it), but the lock isn't kept: the beam may switch to a shorter path at any tick.
- `prisms` takes every Prism of the owner's, one in stasis included: a frozen Prism still passes a beam on and can be armed. M7a-4 made only a relaying **Battery** in stasis relay nothing, its order kept (`stasis::holds` in `step`): leave that as is.
- `reachable` (what the client highlights for Relay) and `check` (the gate, `Reject::RelayUnreachable`) use the same `prisms` and `search`.
- Tests: `crates/sim/tests/relay/main.rs` (its `field()`: two Batteries and a chain of three Prisms; `a_broken_chain_ends_the_relay`) and `crates/sim/src/relay/tests.rs`. The golden `syndicate_relay` (two Batteries, a chain of three Prisms, the chain broken by a Prism destroyed).
- **Putting a Prism in stasis in a test:** the Shield Battery isn't built yet. M7a's tests use a test caster (`crates/sim/src/sim/stasis/tests.rs`: `caster`, `cast_now`); a crate-internal test may instead set the Prism's `Object::stasis` to the tick it ends. Use whichever fits; say which.

## Goal
1. **A Prism in stasis is no part of a relay** (0563): `prisms` leaves it out, so it is never a link, never the target, never highlighted (`reachable`), and a Relay to it, or one only reachable through it, is refused (`check`, `Reject::RelayUnreachable`). The target Prism put in stasis: every relay to it is cancelled (the order ends, as at a chain break; nothing resumes when the stasis ends).
2. **A lock is kept while it holds; only a break re-locks** (0563's "no switch back", the design's "locks onto"): each tick, a relaying unit's lock from the tick before stands while it still holds: its first Prism within the unit's reach, each next Prism linked to the one before (`linked`), every Prism of it still there, its owner's and not in stasis, and its last the order's target. Only when it doesn't hold does the unit re-lock onto its nearest Prism leading to the target (the search, as now); none left ends its order (each unit on its own: one left with no path stops relaying while the others carry on). A new Relay to another target re-locks (the lock no longer ends at the target).
3. **Cost:** a tick with no relay costs what it does now. Run a group's search only when one of its units has no lock that holds (a tick where every lock holds needs no search).
4. **The docs:** `crate::relay`'s module docs (the chain bullet: kept, rerouted, stasis; its "A reading" sentence goes), `docs/architecture/combat.md`'s Relay entry (the "- **The Relay**" bullet) and its Stasis entry's mention of a relay, and `crate::stasis`'s module docs where they list what a unit in stasis takes no part in (one line, citing the relay).

## Tests (in `crates/sim/tests/relay/` or `crates/sim/src/relay/tests.rs`, as item "Putting a Prism in stasis" allows)
- 0563: a relay A → B → T with a second chain A → C → T. B put in stasis: the next tick the lock goes A → C → T and the surges keep landing; when B's stasis ends the lock stays on C.
- 0563: no second chain, B put in stasis: the Batteries stop relaying (the order ended, their deployed behaviour back); after the stasis ends nothing restarts.
- 0563: T put in stasis: the relay cancelled; nothing restarts after.
- 0563: while B is in stasis, `reachable` leaves B out, and a Relay to B is refused.
- 0564: with a second chain, B destroyed, or B moved out of link range: the lock goes A → C → T and the surges keep landing. No second chain: they stop (the existing test). T destroyed: they stop.
- Two Batteries, one left with no path (its only Prism within reach frozen or gone): it stops relaying, the other carries on.
- A lock kept: a Prism moved in so that a shorter path exists while the lock holds: the lock doesn't change.

## Behaviour, goldens, perf
- **Goldens:** none should move. If `syndicate_relay` moves, find out why: if it's this design change (a kept lock where the old build switched, or a reroute), say so in your report and in the commit message and re-bless it alone (`SC_BLESS=1`); any other golden moving is a bug: stop and report it.
- **Perf:** see Goal item 3. The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --test relay` and `cargo test -p sc_sim --lib -- relay stasis`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote).
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E7-2** (the Star Portal and the Talon): new defs, `kind_registry!`, the portals' recipes, `movement/glider.rs`' idle circle, the client's kinds and panels, a new golden. Keep out of those: the relay needs none of them.

## Commits
- **One commit:** `M7c: the relay with Prisms in stasis, its locks kept and rerouted (0563, 0564)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once item 1 works. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Not yours:** the client (its Relay highlight comes from `reachable`: nothing to change there; check its relay tests still pass), the stasis shell's look, the Shield Battery.
- **The design:** don't change its rules or numbers.
- **Goldens:** see above.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: a Prism in stasis (where); the kept lock and the reroute (what was already built for 0564, what you changed); the cost; the tests (and how a Prism was put in stasis); the docs; the golden; the checks and anything left.
