# Task M11-P1: the Propulsion Labs' research: Reinforced Airframes, Automated Rearming, Expanded Cargo Bay (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Phases that read before they build run out of context.** Start your first build at once; read only the lines each edit needs, from the map below; let the compiler find the rest.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0bcc364adf697c36/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The GDO's research so far: the Arsenal's three lines, the Career Campus's three one-offs, and Advanced Mechanics' two lines and two one-offs. The Propulsion Labs now researches too:
- **Reinforced Airframes**, the aircraft armour line, three levels: per level Hornet +1 / +2, Dragonfly +1 / +1, Supply Chopper +1 / +1 (drones excluded). Level 2 needs a Supply Tower, level 3 an Industrial Powerplant. Costs and frames as the Arsenal's lines.
- **Automated Rearming**, a one-off: the Hornet's and the Dragonfly's RearmTimePerAmmo halved (32 → 16 frames, 64 → 32); a rearming under way speeds up at once.
- **Expanded Cargo Bay**, a one-off: the Supply Chopper carries 8 infantry instead of 4, at once for every chopper; a vehicle still takes the whole chopper; Supplies unchanged.

The one-offs cost 150 Space Crystals and 4 Supplies and take 960 frames, with no requirement beyond the Labs. The research queue holds 5. Research applies at once to every unit on the map. This phase is the sim; the client's panel comes later.

## The design (cite locations, never quote)
`factions/gdo/structures/propulsion_labs.md > Research` (`> Reinforced Airframes`, `> Automated Rearming`, `> Expanded Cargo Bay`, `> Level requirements`, `> Costs`, `> Panel`); `core/tech_and_research.md > Research > Shared Rules`, `> Upgrade stats (every unit)`; the Upgrades per level lines and `> Research upgrades` of `factions/gdo/units/{hornet,dragonfly,supply_chopper}.md`; `factions/gdo/units/supply_chopper.md > Cargo`. The change entries: `/home/iv/dev/space_crystals/artifacts/designer/changes/0603-reinforced-airframes.md` and `0604-automated-rearming-expanded-cargo-bay.md` beside it (their Verification).

## The map (line numbers on master, approximate)
- **Lines and techs:** `pub enum ResearchLine` (`defs/research.rs` line 145; `ALL` at 157) and `pub enum Tech` (line 22, its `ALL`, and the test pinning each tech's index and JSON name). **New variants go at the end of each enum:** the state hash hashes a fieldless enum by its declaration index.
- **Models to copy:** Advanced Mechanics' lines and one-offs (`defs/gdo/mechanics_research.rs`: levels with their requirements; its one-offs since M11-M1), the Career Campus's one-offs (`defs/gdo/campus_research.rs`), the Arsenal's research def (`defs/gdo/structures/arsenal.rs` line 31-41: `research: Some(ResearchDef { techs, queue: 5 })`, tested at line 83). The Labs: `defs/gdo/structures/propulsion_labs.rs` (no research yet).
- **Armour per object:** `ArmorUpgrade { line, per_level }` on `ObjectDef::armor_upgrade`; Vehicle Plating's helper `plating(point, full)` in `defs/gdo/units.rs` is the pattern. The aircraft: `defs/gdo/units/{hornet,dragonfly,supply_chopper}.rs`.
- **Effects:** `pub enum Effect` (`defs/research.rs` line 252 on) and its queries in `crates/sim/src/tech_effects.rs` (as `sight` and `leash`; M11-M1 added more).
- **Rearming:** `crate::landing` (`landing.rs` line 37 explains it; line 243; line 477 makes each round's `Progress::new(def.rearm_ticks_per_ammo)`). A round under way must speed up when the research completes.
- **Cargo:** the chopper's `CarrierDef { capacity: 4, places: [...] }` (`supply_chopper.rs` line 47-72: infantry 1 place each, every vehicle base 4). With 8 places, a vehicle must still fill the whole hold.

## Goal, in this order (commit after the first passing step, amend after each)
1. **Reinforced Airframes**: the line, its three level techs with their requirements, offered by the Labs (queue 5), and each aircraft's own amount. Tests: level 1 granted (`TestSim::grant_at(tick, player, tech)`): a Hornet reads 2 / 3 (was 1 / 1), a Dragonfly 2 / 2, a Supply Chopper +1 / +1 on its own; level 2 refused without a Supply Tower and level 3 without an Industrial Powerplant (`Reject::Requires`), as `mechanics_research/levels.rs` tests Advanced Mechanics'.
2. **Automated Rearming**: tests: after it, an empty Hornet landed on its Airfield is full again in 5 s (80 frames) instead of 10; a Dragonfly's rearm halves too; a round under way when the research completes finishes sooner.
3. **Expanded Cargo Bay**: tests: after it, a Supply Chopper takes 8 Peacekeepers and the 9th stays outside, idle; a chopper already carrying 4 takes 4 more at once; a vehicle still fills a chopper alone, before and after; Supplies carried unchanged.
4. **The whole suite.** The soak's GDO side researches at random (`crates/sim/tests/pairings/soak/labs.rs`) over the labs it is given: leave it; if a soak or invariant test fails because of the new techs, report it.
5. **Docs:** `docs/architecture/production.md` (research; grep `Improved Communications`), `combat.md`'s armour-upgrade paragraph, and where the chopper's cargo and rearming are described (grep `rearm_ticks_per_ammo` and `CarrierDef` in `docs/architecture/`). Cite design locations; never quote them.

Tests go in a new `crates/sim/tests/labs_research/` module of the `sim_gdo_colonists` test program, beside `mechanics_research/`.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_gdo_colonists labs_research::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M11-S1** (the Grenadier's Sonic Grenade), finishing its tests: `crates/sim/src/buffs.rs`, `defs/cults/abilities.rs`, `defs/syndicate/`, `orders/throw_grenade.rs`, `orders/registry.rs`, `sim/gate/`, `sim/casts.rs`, `sim/throws.rs`, `combat/projectiles.rs`, `combat/step.rs`, a field in `object.rs`, `crates/sim/tests/sonic_grenade/`, and `docs/architecture/combat.md`'s buffs section. Keep out of their files.

The earlier phase (Advanced Mechanics' one-offs, merged) gave the client's panels their one-off keys automatically (the next free key) and regenerated `crates/game/src/command_ui/interface/tests/panels.snapshot.txt` and `docs/playtest/controls.md`: if your new techs change them, regenerate both as their tests say (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` for the docs).

## Commit
One commit, `M11-P1: the Propulsion Labs' research: Reinforced Airframes, Automated Rearming, Expanded Cargo Bay`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The client** beyond the generated files above: its Propulsion Labs panel and the chopper's pips are a later phase.
- **The design.** A gap goes in your report.
- **Goldens:** none may move (the computer players don't research). One that moves means a change reached unresearched units: find why.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the line, the techs and effects, and where rearming and cargo now read the research;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
