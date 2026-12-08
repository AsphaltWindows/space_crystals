# Task M7a-3: Stasis, frozen in time (1 of 2): no regeneration, paused drains, paused clocks (design changes 0538, 0552)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is a mechanic** in the sim, the first half of Stasis's "frozen in time". Every site is named below: read those functions, not their whole files. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master (Stasis's cast and freeze merged: M7a-1). Bring in M7a-2a and M7a-2b, which the Director is gating now: `git merge --ff-only worktree-agent-a3f7a421990cda6b8`. If the gate finds something, the Director tells you. Read `crates/sim/src/stasis.rs`'s module docs first: Stasis as built (`stasis::holds(o)`, the end tick, what is skipped).

## The design
- `factions/colonists/units/shield_battery.md > Stasis Shield`: its "Frozen in time" and "Energy in stasis" lines.
- `artifacts/designer/changes/0552-stasis-transport-edge-cases.md`: its energy and drain toggle items.

## Goal: while a unit is in stasis (`stasis::holds(o)`)
1. **No HP or Shield regeneration, whatever the source:** `shields::step` (per object), `hp_restoration::healing::step`. A Regeneration Field's caster in stasis gives no aura: `regeneration_field::Fields::on` skips it but keeps it in `Casters` (M7a-2b), so its aura is back when stasis ends.
2. **No energy regeneration, and the drain toggles paused:** `energy::step` (its regeneration and `regeneration_field::drain`); the tank toggles, `patches::lay` (no drain, nothing laid) and `patches::slow` (otherwise a Sludge would restart a paused slow buff). A toggle that is on stays on, and drains and works again when stasis ends.
3. **The timed effects and absolute clocks paused** (M7a-2's design): a unit in stasis goes in `buffs::step` to a new `stasis::pause(o)` instead of `step_object`. Once a tick in stasis it adds one tick to each absolute clock: each buff's `until`, each `kept_reloads[].ready_at`, the damage ramp's `attack.ramp.since`. Over the stasis that is its duration, so each resumes with the time it had left. Check for other absolute clocks on a unit (`grep -n 'Tick' crates/sim/src/object.rs` and the attack state) and pause them the same way, or say why not. The counter clocks (`AttackState::elapsed`, a transformation's or toggle's progress) are M7a-4's, or already paused by M7a-1's skips.
4. **The docs:** `crate::stasis`'s module docs (what pauses, where, and how the absolute clocks keep their time), and `docs/architecture/combat.md`'s Stasis entry.

## Tests (`crates/sim/src/sim/stasis/tests.rs`, beside M7a-1's; `TestDef` units; each checks the value before, unchanged during the 128 frames, and going on from where it stopped after)
- 0538's "its Shields and HP don't regenerate": a damaged unit with natural Shield regeneration; one under a Regeneration Field; one healing by `hp_restoration`.
- Energy: a caster's energy doesn't regenerate.
- A Battery-like caster in stasis with its field on: no drain and no aura during, both back after.
- A Shadebringer-like unit with Sludge on: no drain and no trail laid during, both after.
- A buff (e.g. an Overcharge) with time left: it keeps that time and ends that many ticks after the stasis.
- A kept reload and a damage ramp: each resumes with the time it had left.
- Save and load mid-stasis with a paused buff: the same state and hash.

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no unit in stasis costs what it does now: one cheap check where a unit is stepped (an `Option` read). The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- stasis buffs shields energy regeneration_field patches hp_restoration`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E8b-2** (finishing the Transport's minimap pick, shimmer and golden): the client (`crates/game`) and a new golden in `crates/sim/tests/golden/`. Keep out of those.

## Commits
- **One commit:** `M7a-3: Stasis, frozen in time: no regeneration, paused drains and clocks (0538, 0552)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first pause works. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Not yours (M7a-4, next):** transformations (`sim/transform.rs`, `vehicle_deploy`), toggles under way (`toggle::step_one`: the Riot Shield, a Weapon Conversion), a unit's production (`stock::step`), a Disciple's Shroud channel (an open question, Q0241). **Not yours (M7b):** orders held and resumed, Transports and carriers refusing a unit in stasis, aircraft, crushing and blocking, the look, the refusals' named feedback.
- **The design:** don't change its rules or numbers.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each pause (where); `stasis::pause` and the clocks it shifts (any found beyond the three); the tests; the docs; the checks and anything left; the handoff for M7a-4.
