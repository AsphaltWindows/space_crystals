# Task M11-S1: the Grenadier's Sonic Grenade: the throw and the slow (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**A new mechanic fills a context fast.** Start your first build at once; read only the lines each edit needs; don't read whole functions you won't change.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afc12bff0e3ce1715/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Syndicate's Grenadier gets a **Sonic Grenade** (R): a targeted throw at a spot within its normal grenade Range (4 GU). Out of range, it walks into range, then throws (an order, Shift-queueable as every unit ability). The grenade is the same slow projectile as its normal grenade (8 su a frame) and bursts where it was aimed. The burst slows every infantry unit (LightInfantry or HeavyInfantry UnitBase) in a 64 su circle, whoever owns it, the Grenadier's side included: movement speed ×0.6 and attack speed ×0.67 (its attack cycle ×1.5) for 80 frames, as a timed debuff (another grenade restarts it; it doesn't stack with itself; it combines with other speed effects as a buff or debuff multiplies). No damage. Not vehicles or aircraft, not units inside a building, a carrier or the Tunnel Network, not units in stasis.

It **carries one**: a new Grenadier starts with it, a throw spends it, and without it R is refused ("No sonic grenade"). A Vault rearms it (the next phase, not this one). It may later need a technology: build it with a tech gate that can be switched on, off for now.

## The design (cite locations, never quote)
`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)` and its placeholders (under `> Cost - 150 Space Crystals; Build Time - 160 frames (10 seconds)`); `systems/mechanics/energy_and_effects.md > Targeted area cast`, `> Timed effects (buffs and debuffs)`; `systems/combat.md > AttackSpeed`; `systems/combat.md > AoEDamage` (friendly fire); `systems/mechanics/stasis.md`; `systems/controls/selection.md > No smart-casting`; `core/tech_and_research.md > Tech Gates`. The change entry: `/home/iv/dev/space_crystals/artifacts/designer/changes/0610-sonic-grenade.md`.

## The map (line numbers on master, approximate)
- **The Grenadier:** `defs/syndicate/units/grenadier.rs` (its grenade: `projectile_speed: Some(8.0)` line 50; the area attack through `crate::combat::projectiles` and `crate::combat::area`).
- **Area abilities:** `AreaAbility` (`defs/cults/abilities.rs` line 26: the Shrine's two, Inspire, Suppress, and the Radar Station's Scan, a targeted ability on a cooldown with no energy). New variants go at the end: it is hashed by its place in the list. `Command::Cast` (`command.rs` line 76); `OrderKind::CastToward` (`orders/registry.rs` line 458, tag 52) and `orders/cast_toward.rs`; `Sim::casts_at_once` (`sim/cast_on.rs`). A unit that walks into range to cast is `OrderKind::CastOn` (`orders/cast_on.rs`), on an object rather than a spot.
- **Buffs:** `crate::buffs` (`buffs.rs`): `Object::buffs`, `BuffKind`, `BuffEffect`, `give`, and the factors read by the top speed (`movement_speed`, line 314) and the weapon (`attack_speed`, line 328), as Inspire's are. `combat/attack_speed.rs`' `SpeedFactor`.
- **The gate:** `sim/gate/orders.rs` (`check_tech_gate`, `Reject::RequiresTech`), `sim/gate/reject.rs`.
- **Hash tags:** a new order kind or a new hashed field takes the next tag above the highest (the registry's and the object hash's rules say how).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The ability and its charge:** R on the Grenadier, aimed at a spot; the charge, held from the unit's creation, spent by the throw, and a refusal when it has none (its own `Reject`, for the client's "No sonic grenade"); a tech gate field on the ability, `None`. A unit test of the data (placeholders as the design gives them).
2. **The throw:** in range, the Grenadier throws at once (its grenade flying at 8 su a frame to the spot); out of range, it walks into range first. Shift queues it. Groupable: each selected Grenadier with a grenade throws its own.
3. **The burst and the slow:** at the spot, after the flight, every infantry unit whose centre is in the 64 su circle gets the slow for 80 frames, restarting one it has; movement ×0.6 and attack cycle ×1.5, combined with other factors as the AttackSpeed rule says.
4. **Tests** (`crates/sim/tests/`, in the Syndicate's test program, `sim_syndicate`, which has a `grenadier` module already; a new module beside it, e.g. `sonic_grenade/`):
   - a throw at a clump of enemy infantry 4 GU away: on the burst they move at 60% speed and fire 1.5× slower for 80 frames, then recover;
   - vehicles in the circle are unaffected; own infantry in it are slowed too; a unit that walked out before the burst isn't;
   - a second burst restarts the slow and doesn't deepen it;
   - out of range, the Grenadier walks into range, then throws;
   - after the throw, R is refused with its own reason; two selected Grenadiers each throw theirs;
   - a unit in stasis, or inside a building or the Tunnel Network, is unaffected;
   - with the gate switched on in a test ruleset (a technology the player lacks), R is refused with `Reject::RequiresTech`.
5. **The whole suite**, then **docs**: `docs/architecture/` where the area abilities and the buffs are described (grep `AreaAbility` and `BuffKind` in `docs/architecture/`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep, `robustness::seed_sweep`, is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M11-G** (a glider's Attack-move leash), finishing: `crates/sim/src/orders/reach.rs`, `travel.rs`, `aim.rs`, `engage.rs`, `crates/sim/tests/talon.rs`, the goldens, `docs/architecture/behaviours.md`.
- **M11-M1** (Advanced Mechanics' one-offs) may start beside you: `crates/sim/src/defs/research.rs`, `crates/sim/src/defs/gdo/`, `crates/sim/src/tech_effects.rs`, weapon Range in `crates/sim/src/combat.rs`, `crates/sim/src/orders/lay_mine.rs`, `crates/sim/tests/mechanics_research/`, `docs/architecture/combat.md` (its upgrade paragraphs) and `production.md`.

Keep out of their files. A new order kind goes in a new file under `orders/` with its line in `orders/registry.rs`.

## Commit
One commit, `M11-S1: the Grenadier's Sonic Grenade: the throw, the burst's slow on infantry, its one charge`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Vault's rearm** (the next phase) and **the client** (a later one). If a client test fails for want of a key for the new ability, report it rather than building the client.
- **The design.** A gap goes in your report.
- **Goldens:** none may move, unless a golden's Grenadier is given the ability's state from its creation and that alone changes the hash: then say so, and re-bless only those (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), with the reason.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- how the ability, the charge, the throw and the slow are built (the new types and where);
- the tests (names), each with what it shows;
- the goldens: none moved, or which and why;
- anything found (design gaps, readings);
- the checks (each, green or not).
