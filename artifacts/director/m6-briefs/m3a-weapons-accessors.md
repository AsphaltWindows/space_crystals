# Task M3a: the weapons in hand behind accessors that know the target (a refactor, no behaviour change)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a refactor** in the sim, the first half of Multiple Weapons; M3b, the next phase, gives a unit its second weapon. **Your budget is 75 tool calls, a hard limit.**

## The design (what M3b will need; you build nothing of it)
- `systems/mechanics/multiple_weapons.md` (16 lines, all of it): a unit has one or two weapons whose TargetDomains don't overlap; the target picks the weapon; each weapon keeps its own cycle and reload; Attack Ground uses the weapon that can target the ground; choosing targets by itself takes the enemies any weapon can hit, each at its own weapon's reach.

## As built
- **One weapon per form:** `UnitDef::attack`; in `crates/sim/src/combat.rs`, `weapon` (the weapon in hand with research), `weapon_ref`, `weapon_of(form)`, `threat` (one `TargetDomain`). The weapon in hand is the form's (`toggle::form_of`).
- **Their readers** (about 36 outside `combat.rs`; `grep -rn 'combat::weapon\|weapon_ref(\|weapon_in_hand(\|weapon_of(\|combat::threat(' crates/sim/src`): `orders/{world,engage,attack_ground,turret,target_lock,run,resolution}.rs`, `combat/{step,targeting,turret,answer,occupants}.rs`, `relay.rs`, `augmentation/stats.rs`, `movement/yielding.rs`, `sim/gate/orders.rs`, `ruleset/check.rs`, and the client's and `crates/ai`'s, if any.

## Goal
1. **A `Weapons` view** of the weapons in hand (one today; room for two), built from the form as `weapon` is today, with research applied.
2. **Accessors that know what they are asked about**, each one's question in its name, for example:
   - the weapon for a given target (`weapon_for(o, target)`: the one whose TargetDomain takes it, if any);
   - the weapon that can target the ground, for Attack Ground (`ground_weapon(o)`);
   - the reach for a candidate (`reach_for(o, candidate)`: its weapon's Range and MinRange);
   - `threat` as the union of the weapons' domains.
   With one weapon, each returns what the code reads today, so nothing changes.
3. **Every reader goes through them:** a reader that asks about a target uses the accessor for that target; one that asks "has it a weapon at all" or "its weapon's cycle" says so by name. After you, no reader outside `combat.rs` (and `combat/`'s own modules) reads `UnitDef::attack` or calls `weapon`/`weapon_ref` directly; leave a short list in your report of any you had to leave, and why.
4. **No behaviour change:** every test and every golden passes unchanged, byte for byte; no golden is re-blessed.
5. **Cost:** the accessors are as cheap as today's reads on the hot paths (targeting scans, `orders::world`): no allocation per call, no `Vec`; a `Weapons` view is a small `Copy` value or borrows.
6. **The docs:** `docs/architecture/combat.md` (where the weapon in hand is described) and your modules' docs.

## Tests
- Unit tests for each accessor on a one-weapon unit (they give today's answers) and on a no-weapon unit.
- Everything else is the existing suite: it must pass unchanged.

## Checks
- **While you work:** `cargo test -p sc_sim --lib` and the combat and orders programs (find them in `crates/sim/Cargo.toml`).
- **At the end, once each** (start them by about 55 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end (the goldens are in it);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs (the Director runs them: this phase must cost nothing).
- One cargo command at a time.

## Running beside you
- **E1b** (the Skysling) adds a Colonists structure: `crates/sim/src/defs/colonists/`, `kind_registry!`, the Beacon, the client kinds and panels. Keep out of those; a def you must touch for an accessor (none should be needed) is a sign to stop and report.

## Commits
- **One commit:** `M3a: the weapons in hand behind accessors (no behaviour change)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the accessors exist and the first readers use them with the suite green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list the readers left.

## Don't
- **The design:** build no second weapon, no `alt_attack`, no weapon switch (M3b's).
- **Behaviour:** change none; re-bless no golden.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the `Weapons` view; the accessors; the readers moved and any left; the tests; the checks; anything left; the handoff for M3b (where a second weapon plugs in).
