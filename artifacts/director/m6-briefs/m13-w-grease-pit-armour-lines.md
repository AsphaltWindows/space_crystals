# Task M13-W: the Grease Pit's research: Recruits staff it; Welded Armor and Aircraft Plating (three levels each)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1a2034dfa7e5eca4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Gunworks just got its research (the commit `aabd7dbe`, `M13-G: the Gunworks' research ...`: read it with `git show --stat aabd7dbe` and the parts you need): Recruits enter it and staff it as the Temple's, and it researches a weapon line and a one-off. **The Grease Pit is next, the same way:** Recruits enter it, and it researches two armour lines of three levels each: **Welded Armor** for the Cults' vehicles (the Seeker, the Hand of Heaven and the Prayer-mobile +1 / +1 a level, the Bastion +1 / +2) and **Aircraft Plating** for their aircraft (the Sparrow +1 / +1, the Pilgrim +1 / +2), the numbers PointArmor / FullArmor. Welded Armor needs nothing beyond its previous level; Aircraft Plating's levels 2 and 3 need a finished Scrap Hangar. Follow M13-G's commit: this phase is that one's pattern with armour lines.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/structures/grease_pit.md` (`> Research`: Welded Armor, Aircraft Plating, Level requirements, Costs, Panel; its Placeholder stats: staffing, queue, sides); `factions/cults/units/recruit.md` (Enter Grease Pit); each unit's **Upgrades per level** line: `factions/cults/units/{seeker,hand_of_heaven,bastion,prayer_mobile,sparrow,pilgrim}.md`; `core/tech_and_research.md > Research`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0642-grease-pit-armour-lines.md`, `0643-grease-pit-armour-requirements.md`. Its panel will later gain E and R (two one-offs designed since, other phases): leave them out.

## The map (on master)
- **M13-G's commit** is the model for every step: the techs in `crates/sim/src/defs/research.rs` (**new variants at each enum's end**, the table's size, the pinning test of saved names and hashes) and `crates/sim/src/defs/cults/research.rs`; the building's def `crates/sim/src/defs/cults/structures/gunworks.rs` (yours: `grease_pit.rs`); `augmentation/levels.rs`' `Levels::line`; the client's `tech_label` arms (`crates/game/src/command_ui/interface/commands/table.rs`), its kind (`crates/game/src/kinds/cults/gunworks.rs`, yours `grease_pit.rs`) with the Temple's panel template; its tests (`crates/sim/tests/cults_research/`, `crates/game/src/command_ui/interface/tests/cults.rs`'s `the_gunworks_researches_gun_tuning_and_long_barrels`), the existing tests it updated (`cults_construction/tech.rs`, `crates/game/src/door_arrows/tests.rs`, which now uses the Grease Pit as a building without doorways: give it another).
- **Armour upgrades:** `ArmorUpgrade { line, per_level }` on `ObjectDef::armor_upgrade` (models: the Syndicate's in `crates/sim/src/defs/syndicate/units/*.rs`, the GDO's `plating(point, full)` in `defs/gdo/units.rs`); its tests in `crates/sim/tests/syndicate_research/amounts.rs` (armour read after a level).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The techs:** `ResearchLine::WeldedArmor`, `ResearchLine::AircraftPlating`; `Tech::WeldedArmorL1` to `L3`, `Tech::AircraftPlatingL1` to `L3`, their `TechDef`s with the design's names, costs and BaseResearchTimes; Aircraft Plating 2 and 3 require a Scrap Hangar (`requires_structures`), each level its previous one.
2. **The Grease Pit** as the Gunworks: its queue engine, its research (Welded Armor 1 to 3, then Aircraft Plating 1 to 3, queue as its Placeholder stats), its doors (as its Placeholder stats: entrance, exit, capacity, Recruits only), evacuating its footprint when destroyed; its def test as the design says; a Recruit's right-click on its own player's Grease Pit is Enter.
3. **The amounts** on the six units, each form a unit has.
4. **Sim tests** in `crates/sim/tests/cults_research/` (a new `armour.rs`, beside M13-G's), per the two entries' Verification: Recruits enter an own Grease Pit, Q queues Welded Armor 1; after Welded Armor 1 a Bastion reads PointArmor 4, FullArmor 5, after Aircraft Plating 1 a Sparrow reads 1 / 1 (check them against the docs' base armour), the other four by their amounts; with a Grease Pit and no Scrap Hangar, Welded Armor reaches level 3 and Aircraft Plating stops at level 1 (`Reject::Requires(ScrapHangar)`) until a Scrap Hangar is finished; a def test of the six techs and the six units' amounts.
5. **The client:** `tech_label`'s six arms; the Grease Pit's kind with the Temple's template, its doc; a client test of its keys (Q Welded Armor's next level, W Aircraft Plating's, A/S/D/F, V Eject All, X Cancel Upgrade; W greyed "Requires a Scrap Hangar" at level 2 without one); the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) regenerated: check that only the Grease Pit's lines moved.
6. **Docs:** where M13-G's commit put the Gunworks beside the Temple in `docs/architecture/`: the Grease Pit. Cite design locations; never quote them.

**Goldens:** a game with a Grease Pit now holds its idle queue engine, which the state hash includes, so such a golden's hashes may move with nothing else. **Don't re-bless any:** list each one that fails; the Director proves the move and re-blesses it.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it; list the goldens failing);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-F1b** (Refract for the Assault Bike and the Shadebringer): `crates/sim/src/{refract.rs,defs/spells.rs,combat/phases.rs,combat/step.rs,vision/hidden.rs,sim/modes.rs,sim/cast_self.rs,ability_cooldown.rs}`, the network's entry, the spell defs (the Disciple's included), the client's `commands/table.rs` (near your `tech_label` arms), the panels' snapshot and `docs/playtest/controls.md`. Regenerate the generated files for your own changes all the same: the Director merges them.
- **M12-R3**, being merged by the Director (the Laser Battery's base damage): `crates/sim/src/{surge.rs,relay.rs,sim/phase.rs,combat/phases.rs,ruleset/check.rs}`, `defs/syndicate/units/laser_battery.rs`, `crates/sim/tests/{relay,syndicate_research}/`, `docs/architecture/combat.md`.

## Commit
One commit, `M13-W: the Grease Pit's research: Welded Armor and Aircraft Plating, staffed by Recruits`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Grease Pit's one-offs** (Blight Payload, Last Resort: later phases), **the augmentation lines** (another phase), the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the techs and the amounts placed (any that differed from its doc);
- the tests (names), each with what it shows; the existing tests changed, and why;
- the goldens failing;
- the checks (each, green or not).
