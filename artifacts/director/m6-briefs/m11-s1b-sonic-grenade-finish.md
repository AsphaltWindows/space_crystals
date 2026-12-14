# Task M11-S1b: the Sonic Grenade, finished: it compiles, throws and slows (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**The phase before you ran out of context reading.** Its map is below: trust it, start from it, and read only the lines each edit needs. Let the compiler find the rest: build early and often.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's work-in-progress commit, seed your build cache, and build, in the background:
`git cherry-pick 8c312c72 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acaf15ca474cd6b62/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`
(It won't compile yet: the errors are your first worklist.)

## Why
The Syndicate's Grenadier gets a **Sonic Grenade** (R): a throw at a spot within its grenade Range (4 GU), walking into range first if needed (an order; Shift-queueable). The grenade flies as its normal grenade does (8 su a frame) and bursts where aimed: every infantry unit (LightInfantry or HeavyInfantry) whose centre is in a 64 su circle, whoever owns it, is slowed for 80 frames: movement ×0.6, attack cycle ×1.5; another burst restarts it, never deepens it. No damage; not vehicles or aircraft; not units inside a building, a carrier or the Tunnel Network, or in stasis. It **carries one**: held from creation, spent by the throw; without it, R is refused ("No sonic grenade"). A Vault rearms it (the next phase). It has a tech gate field, off.

## The design (cite locations, never quote)
`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)` and its placeholders (under `> Cost - 150 Space Crystals; Build Time - 160 frames (10 seconds)`); `systems/mechanics/energy_and_effects.md > Targeted area cast`, `> Timed effects (buffs and debuffs)`; `systems/combat.md > AttackSpeed`, `> AoEDamage`; `systems/mechanics/stasis.md`; `systems/controls/selection.md > No smart-casting`; `core/tech_and_research.md > Tech Gates`. The change entry: `/home/iv/dev/space_crystals/artifacts/designer/changes/0610-sonic-grenade.md`.

## What the WIP commit holds (the earlier phase's report)
- `defs/cults/abilities.rs`: `AreaAbility::SonicGrenade` (last; `ALL` is 6 long; `def()` reads `rules.factions.syndicate.sonic_grenade`); new `AbilityArea::Thrown`, `Affects::Infantry` (`UnitBase::is_infantry`), `BuffEffect::Slow { movement_percent: i32, attack_cycle_percent: i32 }`; new field `AbilityDef::gate: Option<Tech>` (`#[serde(default)]`), `gate: None` in the five existing literals (the Shrine's two, `prayer_mobile.rs`, `radar_station.rs`).
- `defs/syndicate.rs`: the tunable `sonic_grenade: AbilityDef = units::grenadier::SONIC_GRENADE`.
- `defs/syndicate/units/grenadier.rs`: `SONIC_GRENADE` (radius 1 GU, Thrown, Infantry, Slow { -40, 150 }, 5 s, cost 0, cooldown 0, gate None); `spells: &[SpellDef::Cast(AreaAbility::SonicGrenade)]`; the unit test `the_sonic_grenade_follows_the_design`.
- `combat/attack_speed.rs`: `SpeedFactor::cycle_percent(p)` (100/p: a 150% cycle is exactly 2/3).
- `buffs.rs`: `movement_speed` and `attack_speed` multiply Slow in; `energy_bonus` gives it 0; `in_area` takes Thrown as a circle; `reaches` lets the thrower be hit by its own Thrown burst.
- `orders/throw_grenade.rs` (new; `pub(crate) mod` in `orders.rs`): `Steps for kinds::ThrowGrenade`; `check` calls `gate.sim.check_throw(gate.player, &units, at)` (not written yet); `start` gives Approach, walks until `combat::reaches_point` with the ground weapon holds, then goes Plain; `throwing(o) -> Option<Vec2>` reports a throw that phase 5a brought to Plain.
- `orders/registry.rs`: `ThrowGrenade { at: Vec2 } => tag 57 { moves: true }`, in `one_of_each`, `variant` (40), `VARIANTS = 41`.
- `sonic_grenade.rs` (new, crate root, **not declared in `lib.rs` yet**): `carries(o)`, `throws(o)`; `burst(store, tick, objects, events)` takes the due projectiles whose `burst` is Some out of the store, calls `buffs::give` and pushes `SimEvent::Cast`; `GrenadeCapability`, tag 47, hashed only while `grenade_thrown` is true (so no golden moves).

## Goal, in this order (commit when it first compiles, then amend after each step)
1. `lib.rs`: `pub mod sonic_grenade;` (beside `shroud` and `stasis`).
2. `object.rs`: `#[serde(default, skip_serializing_if = "std::ops::Not::not")] pub grenade_thrown: bool`, false in `Object::new` (around line 347).
3. `sim/capabilities.rs`: append `&crate::sonic_grenade::GrenadeCapability` to `CAPABILITIES`.
4. `combat/projectiles.rs`: `#[serde(default, skip_serializing_if = "Option::is_none")] pub burst: Option<AreaAbility>` (None in `launch`), hashed only while Some (`h.tag(2)`, then the ability); `pub(crate) fn thrown(shooter, owner, attrs, from, to, ability, tick)` (a launch with damage 0, radius `gu(ability.def().radius)`, `burst: Some`); `launched()` made `pub(crate)`.
5. `combat/step.rs` (line 228): call `crate::sonic_grenade::burst(projectiles, tick, objects, events)` just before `projectiles::land`.
6. `sim/gate/reject.rs`: `Reject::NoSonicGrenade` at the end of the enum (line 379), with its Display arm ("no sonic grenade").
7. New `sim/throws.rs` (`mod throws;` in `sim.rs`), `impl Sim`:
   - `pub(crate) fn check_throw(&self, player, units: &[ObjectId], at) -> Result<Vec<ObjectId>, Reject>`, in this order: `own_units(player, units, sonic_grenade::throws)`, empty → `LacksAbility`; the gate (`def.gate` Some and the player lacks it) → `RequiresTech(tech)`; drop units in stasis (`crate::stasis::holds`), none left → `InStasis`; keep those that `carries`, none → `NoSonicGrenade`; `at` finite and `self.map.contains_point(at)`, else `OffMap`. No vision check.
   - `step_throws(first_new)`, modelled on `step_casts` (`sim/cast_on.rs` line 235): for each object with `orders::throw_grenade::throwing(o)`, clear `orders.current`; if it still carries a grenade and `reaches_point(weapons_in_hand(o).ground(), &o.shape(), Elevation::of_object(&map, o), at, Elevation::ground(&map, at))`, set `grenade_thrown`, push `Projectile::thrown(..)` onto `self.projectiles` and its `launched()` event; else push `SimEvent::OrderDropped`. Called in `sim/phase.rs` right after `self.step_casts(first_new);` (line 181).
8. `sim/casts.rs`: at the top of `check_cast`, a Thrown ability returns `Checked::Order { units: self.check_throw(..)?, kind: OrderKind::ThrowGrenade { at }, queue: false }` (Shift-queueing must still work as it does for other orders: check how `queue` is set for them); at the top of `can_cast`, a Thrown ability answers through a version of `check_throw` without the point check; Thrown in `cast()`'s match arms.
9. The exhaustive matches the compiler finds: `sim/cast_on.rs` line 285, `testing/invariants/casts.rs`, `testing/commands.rs` line 355, `casts.rs`' effect match, the client's `crates/game/src/command_ui/interface/templates/parts.rs` line 126 (`AreaAbility::SonicGrenade => R`, a minimal arm only), and the Disciple test in `defs/cults/units/disciple.rs` line 156 (its list of caster kinds gains the Grenadier).
10. **Tests**, in a new `crates/sim/tests/sonic_grenade/` module of the `sim_syndicate` program (which has a `grenadier` module to copy setups from):
    - a throw at a clump of enemy infantry 4 GU away: on the burst they move at 60% speed and fire 1.5× slower for 80 frames, then recover;
    - vehicles in the circle are unaffected; own infantry in it are slowed too; a unit that walked out before the burst isn't;
    - a second burst restarts the slow and doesn't deepen it;
    - out of range, the Grenadier walks into range, then throws;
    - after the throw, R is refused with `Reject::NoSonicGrenade`; two selected Grenadiers each throw theirs;
    - a unit in stasis, or inside a building or the Tunnel Network, is unaffected;
    - with the gate switched on in a test ruleset (a technology the player lacks), R is refused with `Reject::RequiresTech`.
11. **Docs:** `docs/architecture/` where `AreaAbility` and `BuffKind` are described (grep them). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M11-M1** (Advanced Mechanics' one-offs): `crates/sim/src/defs/research.rs`, `crates/sim/src/defs/gdo/`, `crates/sim/src/tech_effects.rs`, weapon Range in `crates/sim/src/combat.rs`, `crates/sim/src/orders/lay_mine.rs`, `crates/sim/tests/mechanics_research/`, `docs/architecture/combat.md`'s upgrade paragraphs and `production.md`.
- **M11-G** (a glider's leash, `orders/travel.rs`) is being merged.

Keep out of their files.

## Commit
Amend the cherry-picked commit as you go; its subject becomes `M11-S1: the Grenadier's Sonic Grenade: the throw, the burst's slow on infantry, its one charge` (no WIP once every check is green). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Vault's rearm** (the next phase) and **the client** beyond the one match arm.
- **The design.** A gap goes in your report.
- **Goldens:** none may move. One that moves means new state is hashed while unused: find why.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- what you added to the map's state (the steps done);
- the tests (names), each with what it shows;
- the goldens: none moved, or which and why;
- anything found (design gaps, readings);
- the checks (each, green or not).
