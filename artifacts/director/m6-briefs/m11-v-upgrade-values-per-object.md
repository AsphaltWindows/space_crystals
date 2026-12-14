# Task M11-V: each GDO unit's and building's upgrades per level, as its design says

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afc12bff0e3ce1715/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
A research line's bonus is no longer one number per line: each unit and building states its own upgrades per level, its Damage per level of each weapon line and its PointArmor / FullArmor per level of its armour line. The data already has this shape (`WeaponUpgrade { line, per_level }` on each weapon's `AttackAttrs::upgrade`; `ArmorUpgrade { line, per_level }` on `ObjectDef::armor_upgrade`), but every GDO vehicle shares one `VEHICLE_PLATING` (+1 / +1), and the design now gives each vehicle its own: Raptor +1 / +1, Twister +1 / +2, Prospector +1 / +2, Artillery Rig +2 / +2.

## The design (cite locations, never quote)
- `core/tech_and_research.md > Research > Upgrade stats (every unit)`; `factions/gdo/structures/advanced_mechanics.md > Costs and values`; `core/entities.md > Building armor rule`.
- Each object's **Upgrades per level** line in its design file: `grep -rn 'Upgrades per level' /home/iv/dev/space_crystals/artifacts/designer/design/factions/gdo/` lists all 44 (units in `units/*.md`, buildings in `structures/*.md`, and the Generator, Extraction Facility, Extraction Plate and Supply Tower in `economy.md`, under each one's heading).
- The change entry: `/home/iv/dev/space_crystals/artifacts/designer/changes/0600-upgrade-stats-per-unit.md` (its Verification).

## The map (line numbers on master, approximate)
- `crates/sim/src/defs/gdo/units.rs` line 19-25: `VEHICLE_PLATING`, used by `units/{raptor,twister,prospector,artillery_rig}.rs` (`armor_upgrade: super::VEHICLE_PLATING`).
- Infantry armour (Field Armor): `units/peacekeeper.rs` line 78 (and its Shielded form), `rocketman.rs` 29, `field_engineer.rs` 24, `drone_operator.rs` 30.
- Weapon lines: `WeaponUpgrade` in `units/{hornet,dragonfly,raptor,peacekeeper,rocketman,artillery_rig,twister}.rs` and `structures/missile_turret.rs`.
- Buildings: `armor_upgrade: super::reinforced(w, h)` in each `defs/gdo/structures/*.rs`; the helper at `defs/gdo/structures.rs` line 33 (+1 PointArmor, +w×h FullArmor a level).
- The end-to-end tests of Advanced Mechanics' lines: `crates/sim/tests/mechanics_research/` (`plating.rs`, `reinforced.rs`, `levels.rs`; a module of the `sim_gdo_colonists` test program). Unit tests of the data are beside each def (grep `armor_upgrade\|per_level` under `crates/sim/src/defs/gdo/`).
- `docs/architecture/combat.md` line 59-73 describes the upgrade data.

## Goal, in this order (commit after the first passing step, amend after each)
1. **Vehicle Plating per vehicle**: replace the shared constant by each vehicle's own value (a `const fn plating(point, full)` beside `reinforced` is one way). Test each vehicle's value.
2. **Check every other object's upgrades per level against its design line**: each weapon line's Damage per level (per weapon, for the units with two), each armour line's per level, and which line. Fix the data where it differs, and list each fix in your report.
   - **Leave the aircraft's armour to the next phase:** Reinforced Airframes (the Hornet's, the Dragonfly's and the Supply Chopper's armour line) doesn't exist in the code yet. Don't add it; check only their weapon lines.
   - A design line that the code can't express (a bonus on something no line reaches yet): report it, don't build it.
3. **0600's Verification, as tests** in `mechanics_research/` (Vehicle Plating 1 and Reinforced Structures 2 granted with `TestSim::grant_at(tick, player, tech)`):
   - Vehicle Plating 1: a Twister's armour reads 3 / 4 (2 / 2 base), a Raptor's 2 / 2;
   - Reinforced Structures 2: the Deployment Center's reads 3 / 48 (1 / 16 base).
   Existing tests that expected +1 / +1 on every vehicle: update their numbers to the design's, keeping what each shows.
4. **Docs:** `docs/architecture/combat.md` (line 59-73), if it says the vehicles share one value. Cite design locations; never quote them.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_gdo_colonists mechanics_research::`;
- `cargo test --workspace --no-fail-fast` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M11-G** (a glider's Attack-move leash): `crates/sim/src/orders/`, `crates/sim/tests/talon.rs`, the goldens, `docs/architecture/behaviours.md`. Keep out of their files. Yours are `crates/sim/src/defs/gdo/`, `crates/sim/tests/mechanics_research/`, and `docs/architecture/combat.md`.

## Commit
One commit, `M11-V: each GDO unit's and building's upgrades per level, as its design says: Vehicle Plating per vehicle`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap or a contradiction goes in your report.
- **Code outside the GDO's defs and the tests:** a rule that seems wrong is reported, not changed.
- **Goldens:** none may move (the computer players don't research).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the vehicles' values, and how they're written;
- each data fix the check found (object, line, was, now), or none;
- the tests (names), each with what it shows;
- the checks (each, green or not).
