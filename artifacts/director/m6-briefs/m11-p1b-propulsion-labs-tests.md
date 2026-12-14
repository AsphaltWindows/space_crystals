# Task M11-P1b: the Propulsion Labs' research, finished: it compiles, its tests, its docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**The phase before you ran out of context.** Its map is below: trust it, start from it, and read only the lines each edit needs.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache, and build, in the background:
`git cherry-pick c8ced659 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8f286f43744171d5/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
(Two errors in `crates/game` are expected: your first step.)

## Why
The Propulsion Labs researches (queue 5):
- **Reinforced Airframes**, three levels (level 2 needs a Supply Tower, level 3 an Industrial Powerplant; costs as the Arsenal's lines): per level Hornet +1 / +2, Dragonfly +1 / +1, Supply Chopper +1 / +1; drones excluded.
- **Automated Rearming** (one-off): the Hornet's and the Dragonfly's RearmTimePerAmmo halved (32 → 16, 64 → 32 frames); a round under way speeds up at once.
- **Expanded Cargo Bay** (one-off): the Supply Chopper carries 8 infantry instead of 4, at once for every chopper; a vehicle still fills the whole chopper; Supplies unchanged.

## The design (cite locations, never quote)
`factions/gdo/structures/propulsion_labs.md > Research` (`> Reinforced Airframes`, `> Automated Rearming`, `> Expanded Cargo Bay`, `> Level requirements`, `> Costs`); `core/tech_and_research.md > Research > Shared Rules`; `factions/gdo/units/supply_chopper.md > Cargo`. The change entries: `/home/iv/dev/space_crystals/artifacts/designer/changes/0603-reinforced-airframes.md` and `0604-automated-rearming-expanded-cargo-bay.md` beside it (their Verification).

## What the earlier commit holds (the sim library compiles; nothing has run)
- `defs/research.rs`: five techs at the end of `Tech` (`ReinforcedAirframesL1..L3`, `AutomatedRearming`, `ExpandedCargoBay`; `ALL` and `Techs` 29 long; `TECHS` adds `labs::*`); `ResearchLine::ReinforcedAirframes` at the end (`ALL` 8, `techs`, `improves` false, `name`); `Job::Rearm` (`done_by`: the unit has ammo); `Effect::Places { kinds, places: u32 }`.
- `defs/gdo/labs_research.rs` (new): `REINFORCED_AIRFRAMES_L1..L3` (`level(...)` with `TOWER`, `POWERPLANT`), `AUTOMATED_REARMING` (`Effect::Work`, Hornet and Dragonfly, `Job::Rearm`, 1/2), `EXPANDED_CARGO_BAY` (`Effect::Places`, SupplyChopper, +4); unit tests `the_one_offs_follow_the_design`, `reinforced_airframes_follows_the_design` (never run).
- `defs/gdo/units.rs`: `airframes(point, full)`; Hornet (1, 2), Dragonfly and Supply Chopper (1, 1). `structures/propulsion_labs.rs`: a production queue with no recipes and `research: Some(ResearchDef { techs: [5], queue: 5 })`.
- `augmentation/levels.rs` (`Levels::line`), `ruleset/check.rs` (`Effect::Places`: carrier kinds), `tech_effects.rs` (`TechEffects::places(owner, kind)`).
- Cargo: `carry.rs` (`capacity(def, extra)`, `places_in(def, kind, extra)`: a unit that fills the base hold fills the larger one), `sim/holding/carriers.rs` (`Sim::extra_places(&Object)`, `places_taken`), `sim/holding.rs` (`Sim::room`), `sim/network/entries.rs` (2 sites), `sim/producers/release.rs`, `orders/resolution.rs` (`Chopper::extra`, `Rule::Load`), `sim/gate/targets.rs` (`default_order_of`).
- Rearming: `landing.rs` `rearm(objects, power, research: &TechEffects)`, each frame's step the Power speed × `research.time(owner, kind, Job::Rearm)`; `economy.rs` passes `TechEffects::of(players)`; `landing/tests.rs` calls get `&TechEffects::NONE`.
- Client: `conditions/modes.rs` line 122 sets `extra: sim.extra_places(o)`.

## Goal, in this order (commit when it first compiles, then amend after each)
1. **Compile:** `crates/game/src/command_ui/interface/conditions/modes.rs` line 274 (a second `Chopper { .. }` literal: `extra` as fits there); `crates/game/src/command_ui/interface/commands/table.rs` line 409 (an exhaustive `match tech`: the five techs, as Advanced Mechanics' entries are). Then the test pinning each tech's index and JSON name in `research.rs` (grep `saved_names_and_hashes_stay`): indices 24-28; any other exhaustive list the compiler or the ruleset tests turn up.
2. `cargo test --workspace --lib -- labs_research:: landing:: tech_effects:: ruleset::`.
3. **Tests**, a new `crates/sim/tests/labs_research/` (`main.rs` and files), declared in `sim_gdo_colonists.rs` beside `mechanics_research` (copy its helpers from `mechanics_research/main.rs`):
   - levels: as `mechanics_research/levels.rs`, with the Labs researching: level 2 refused without a Supply Tower, level 3 without an Industrial Powerplant (`Reject::Requires`);
   - armour: level 1 granted (`grant_at`): a Hornet reads 2 / 3 (was 1 / 1), a Dragonfly 2 / 2, a Supply Chopper +1 / +1 (`armor_with(research())`);
   - rearm: an emptied Hornet on its Airfield is full in 80 frames, not 160 (the `emptied()` pattern in `crates/sim/tests/airfield/ammo.rs`); a Dragonfly's halves too, and a round under way finishes sooner when the grant comes mid-round (cheaper as unit tests in `landing/tests.rs` with `TechEffects::from_effects`);
   - cargo: 8 Peacekeepers board and the 9th stays outside, idle (`EnterFailed { full }`); a chopper carrying 4 takes 4 more; a Raptor fills the chopper alone before and after; Supplies unchanged (the `chopper_and`, `board` and `aboard` helpers of `crates/sim/tests/chopper_transport/main.rs`).
4. **Generated files:** if the client's panels change, `SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot` (the panels' snapshot) and `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (`controls.md`).
5. **Docs:** `docs/architecture/production.md` (research), `combat.md`'s armour-upgrade paragraph, and where rearming and the chopper's cargo are described (grep `rearm_ticks_per_ammo` and `CarrierDef` in `docs/architecture/`). Cite design locations; never quote them.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_gdo_colonists labs_research::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M11-S2** (the Sonic Grenade's rearm at a Vault) may start beside you: `crates/sim/src/sim/network/services.rs` and the Vault's service, `crates/sim/src/sonic_grenade.rs`, `crates/sim/tests/sonic_grenade/`. Keep out of their files.

## Commit
Amend the cherry-picked commit as you go; its subject becomes `M11-P1: the Propulsion Labs' research: Reinforced Airframes, Automated Rearming, Expanded Cargo Bay` once every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The client** beyond compiling and the generated files: the Labs' panel and the chopper's pips (`crates/game/src/combat_effects.rs` line 445 still reads `def.capacity`) are a later phase.
- **The design.** A gap goes in your report.
- **Goldens:** none may move (the computer players don't research). One that moves means a change reached unresearched units: find why.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- what compiled and what you fixed;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
