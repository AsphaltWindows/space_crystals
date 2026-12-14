# Task M11-S1c: the Sonic Grenade's tests run green, its docs, its checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Two phases before you ran out of context.** The code is written; your job is the tests, the docs and the checks. Read only what a failing test points at.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache, and build the Syndicate's tests, in the background:
`git cherry-pick 6c190cd5 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a281214d0f82f918c/target target && cargo build -p sc_sim --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What it is
The Syndicate's Grenadier throws a **Sonic Grenade** (R) at a spot within its grenade Range (4 GU), walking into range first if needed; the grenade flies at 8 su a frame and bursts where aimed. Every infantry unit (LightInfantry or HeavyInfantry) whose centre is in a 64 su circle at the burst, whoever owns it (the thrower too), is slowed for 80 frames: movement ×0.6, attack cycle ×1.5; another burst restarts it, never deepens it. No damage; not vehicles or aircraft; not units inside a building, a carrier or the Tunnel Network, or in stasis. It carries one, spent by the throw; without it R is refused (`Reject::NoSonicGrenade`). A tech gate field, off (`AbilityDef::gate`).

## The design (cite locations, never quote)
`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)` and its placeholders (under `> Cost - 150 Space Crystals; Build Time - 160 frames (10 seconds)`); `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`; `systems/combat.md > AttackSpeed`; `core/tech_and_research.md > Tech Gates`. The change entry: `/home/iv/dev/space_crystals/artifacts/designer/changes/0610-sonic-grenade.md`.

## What the commit holds
- The sim: `AreaAbility::SonicGrenade` (`defs/cults/abilities.rs`: `AbilityArea::Thrown`, `Affects::Infantry`, `BuffEffect::Slow`, `AbilityDef::gate`); `SONIC_GRENADE` in `defs/syndicate/units/grenadier.rs`; `crate::sonic_grenade` (`carries`, `throws`, `burst`, `GrenadeCapability` tag 47 hashed only while `Object::grenade_thrown`); `Projectile::burst` and `Projectile::thrown` (`combat/projectiles.rs`), the burst run before `projectiles::land` (`combat/step.rs`); `OrderKind::ThrowGrenade` (`orders/throw_grenade.rs`, registry tag 57); `sim/throws.rs` (`check_throw`, `can_throw`, `step_throws`, called after `step_casts` in `sim/phase.rs`); `sim/casts.rs` routes a Thrown ability there; the buffs' `movement_speed` and `attack_speed` multiply Slow in (`buffs.rs`, `SpeedFactor::cycle_percent`); `("AbilityDef", "gate")` in `FREE` (`ruleset/structure.rs`).
- Minimal client arms only (`parts.rs` R, `combat_effects/buffs.rs`, `combat_effects/casts.rs`, `commands/table.rs`).
- **Tests, written but never run:**
  - `crates/sim/tests/sonic_grenade/main.rs` (in `sim_syndicate`): `a_burst_slows_a_clump_of_enemy_infantry_for_80_frames` (expects the launch at tick 2, the burst at tick 32, no Blast or Hit, recovery at burst + 80, speed ×0.6, cycle 40 → 60), `vehicles_are_spared_own_infantry_slowed_and_a_walker_out_escapes`, `a_second_burst_restarts_the_slow_and_never_deepens_it`, `out_of_range_the_grenadier_walks_into_range_then_throws`;
  - `refusals.rs`: `after_its_throw_r_is_refused_and_two_grenadiers_each_throw_theirs`, `a_queued_throw_follows_its_move`;
  - `spared.rs`: `a_unit_in_stasis_is_spared` (a Shield Battery casts Stasis at tick 1101), `a_unit_inside_the_tunnel_network_is_spared`;
  - `crates/sim/tests/rules/sonic_grenade.rs` (in `tests/rules.rs`, since rulesets are global to the process): `a_gated_sonic_grenade_is_refused_until_its_owner_has_the_technology`.
- **Known error:** `crates/sim/tests/sonic_grenade/spared.rs` line 6 imports `sc_sim::OnUnitEffect`, which doesn't resolve: import it as `crates/sim/tests/carrier.rs` does (`grep -n OnUnitEffect crates/sim/tests/carrier.rs | head -3`).

## Goal, in this order (amend after each)
1. Fix the import; run `cargo test -p sc_sim --test sim_syndicate sonic_grenade::` and `cargo test -p sc_sim --test rules sonic_grenade::`.
2. **Make each test pass while it still shows what its name says.** The ticks and off-by-ones in them are the earlier phase's predictions: correct a prediction from what the sim does when the sim follows the design and the buffs' existing conventions (a buff's frames counted as Inspire's are). If the sim contradicts the design (a slow that isn't ×0.6 or ×1.5, a vehicle slowed, a burst that damages), fix the sim, not the test, and say so.
3. Run the lib tests it touched: `cargo test -p sc_sim --lib -- sim::tests::hash disciple sonic grenadier`.
4. **Docs:** a Sonic Grenade paragraph after "Scan and cooldowns" in `docs/architecture/combat.md` (the buffs section, about line 245; another phase edits that file's upgrade paragraphs near line 59-73, so keep to your section): `AbilityArea::Thrown`, `BuffEffect::Slow`, `Projectile::burst`, `GrenadeCapability` (tag 47), the throw order. Touch up `docs/architecture/adding-a-faction.md` (line 87-95) if it lists the area abilities. Cite design locations; never quote them.
5. The checks, below; then the commit's subject without WIP.

## Checks, once each at the end
- the tests by name (step 1);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M11-M1b** (Advanced Mechanics' one-offs): `crates/sim/src/defs/research.rs`, `defs/gdo/`, `tech_effects.rs`, `combat.rs`' `weapons`, `popup.rs`, `economy/defeat.rs`, `crates/sim/tests/mechanics_research/`, `docs/architecture/combat.md`'s upgrade paragraphs and `production.md`, the client's `templates/gdo/advanced_mechanics.rs` and the panels' snapshot. Keep out of their files.

## Commit
Amend the cherry-picked commit as you go; its subject becomes `M11-S1: the Grenadier's Sonic Grenade: the throw, the burst's slow on infantry, its one charge` once every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Vault's rearm** and **the client** (later phases).
- **The design.** A gap goes in your report.
- **Goldens:** none may move. One that moves means new state is hashed while unused: find why.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- each test: passing, and any prediction corrected (was, now, why);
- any sim fix;
- the goldens: none moved, or which and why;
- the checks (each, green or not).
