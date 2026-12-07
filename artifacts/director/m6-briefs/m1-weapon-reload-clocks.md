# Task M1: each weapon keeps its own reload across a form switch (design change 0541)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a mechanic.** **Your budget is 55 tool calls, a hard limit.**

## The design
- `factions/colonists/units/weapon_conversion.md`: `> Orders are kept` (the Legionnaire's "new weapon starts ready", which stays as it is) and `> Slinger (Missile ↔ Rifle)` ("each weapon keeps its own reload", the Slinger's one difference);
- `systems/mechanics/multiple_weapons.md`, its rule that each weapon keeps its own cycle and reload: a later phase builds units with two weapons in one form (the Warden), and it will reuse what you build. Shape it for both.
- **The change entry** `artifacts/designer/changes/0541-slinger-two-forms.md`: its Implementation impact and its third Verification item (fire a salvo, press R twice quickly: back in its first form, it doesn't fire again until that weapon's reload since the salvo has run out).

## As built
- **The switch:** one `ModeToggle` for Weapon Conversion and the Riot Shield (`crates/sim/src/toggle.rs`; its def `ModeToggleDef` in `crates/sim/src/defs/units.rs`, about line 45). `toggle::start` (about line 337) ends an aim or a reload under way and the new weapon starts ready; a Firing or a Cooldown is never cut short (the switch waits for its end). Its docs are in `conversion.rs` and `sim/modes.rs`.
- **The attack's clock:** `AttackState { target, phase, elapsed }` in `crates/sim/src/combat.rs` (about line 237), one weapon's cycle; the phases run in `combat/phases.rs`.
- **Hashing new state:** grep `docs/architecture/replays-and-golden-hashes.md` and `docs/architecture/object-model-state.md` for "hash" and for how a field is written only while set, so that no existing hash changes.

## Goal
1. **The def:** `ModeToggleDef::keeps_reloads: bool`, at the end of the struct: false for the Legionnaire and the Riot Shield (as now), true for a toggle whose weapons keep their reloads. Its doc cites the Slinger's section.
2. **The state:** when a weapon leaves the hand while Reloading, the tick its reload would end is kept with the unit (an absolute tick, so it keeps running while the weapon is away), keyed by which weapon it is (its form's kind, and a weapon slot, 0 today, so that a unit with two weapons in one form can use the same store later). When that weapon is in hand again, it resumes Reloading for what is left, or is ready if the tick has passed. Store it only while set, saved and hashed so that an object without it hashes the same bytes as today.
3. **Where:** at the switch's start (`toggle::start`, for a toggle that keeps reloads) and wherever the arriving weapon's clock is set at the switch's end, the deferred path included. A toggle that doesn't keep reloads behaves exactly as now.
4. **Tests,** with `TestDef` (the Slinger isn't a kind yet: a later phase adds it), on the Legionnaire's pair with `keeps_reloads` true and a Reload long enough to see:
   - 0541's third Verification item: the first form's weapon in its Reload, a switch and a switch back before the reload's end: it fires only once the reload's end tick has passed;
   - a switch back after that tick: it is ready at once;
   - the arriving weapon's own stashed reload resumes on arrival;
   - with `keeps_reloads` false, the existing conversion tests pass unchanged (the new weapon starts ready);
   - save and load mid-stash: same state, same hash.
5. **The docs:** `conversion.rs`'s and `toggle.rs`'s module docs, and the conversion paragraph of `docs/architecture/combat.md` or wherever the switch is described (grep "starts ready").

## Behaviour, goldens, perf
- **Goldens:** none may move (no toggle of a kind in the game keeps reloads). A golden that moves is a bug: stop and report it.
- **Perf:** an attack's step costs what it does now when nothing is stashed.

## Checks
- **While you work:** `cargo test --workspace --lib -- toggle:: conversion:: combat::` and `cargo test --workspace --test sim_gdo_colonists` (it holds the conversion programs: check `crates/sim/Cargo.toml`).
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**M8a** builds stealth and detection in `crates/sim/src/vision/` (and def fields on `ObjectDef` or `UnitDef`). Keep out of `vision/`. If you both add a def field, the Director merges them.

## Commits
- **One commit:** `M1: each weapon keeps its own reload across a form switch (0541)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first test is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't add the Slinger's kinds (a later phase).
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: the def field; the state, its key and where it is stashed and restored; the tests; the hash, the saves and the goldens; the checks; anything left.
