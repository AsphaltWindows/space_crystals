# Task M13-G: the Gunworks' research: Recruits staff it; Gun Tuning (three levels) and Long Barrels

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad41ee3f6de60c021/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Cults' research so far is the Temple's (two Augmentation lines). The design now gives the Gunworks research: Recruits enter it and staff it as they staff the Temple, and it researches **Gun Tuning**, a weapon line of three levels (the Militant, the Gunner, the Seeker and the Sparrow; the Recruits firing the Militant's attack from a Garrison or a Bastion with it; never the Hand of Heaven), and **Long Barrels**, a one-off giving the Gunner +1 Range. The Syndicate's and the GDO's research buildings are the models: everything below exists already for them, so this phase is data and tests, with little new code.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`.
- `factions/cults/structures/gunworks.md`: `> Research` (Gun Tuning, Long Barrels, Level requirements, Costs, Panel) and its Placeholder stats (staffing capacity 4, research queue 5, EntranceSide B, ExitSide C);
- `factions/cults/units/recruit.md` (Enter Gunworks, the right-click), `systems/controls/commands.md` (Enter targets);
- each unit's **Upgrades per level** line: `factions/cults/units/militant.md` (+1), `gunner.md` (+2, and its AttackAttributes' Range for Long Barrels), `seeker.md` (+1), `sparrow.md` (+1); `hand_of_heaven.md` (none);
- `factions/cults/structures/garrison.md` and `factions/cults/units/bastion.md` (the occupants' fire and their range bonus);
- `core/tech_and_research.md > Research` (Prerequisites, the Counting Rule, Faction Exceptions > Cults: research staffed by Recruits).
The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0637-cults-gun-tuning.md`, `0640-gun-tuning-requirements.md`, `0641-long-barrels.md`.

## The map (on master)
- **The Temple, the model:** `crates/sim/src/defs/cults/structures/temple.rs`: its `ProductionDef` (a queue engine with no recipes, exits by side C), `ResearchDef { techs, queue: 5 }`, and `HoldDef { doors: HoldsDef { entrance B, exit C, capacity, accepts: [Recruit] }, fire: None, on_destroyed: EvacuateFootprint }`; its staffing in `crates/sim/src/sim/producers/research.rs`.
- **The Gunworks:** `crates/sim/src/defs/cults/structures/gunworks.rs` (no production, no research, `hold: None`, its def test saying Recruits can't enter it).
- **The techs:** `crates/sim/src/defs/cults/research.rs` (the Cults' four `TechDef`s, Space Crystals only, `supplies: 0`); the shared table, `Tech` and `ResearchLine`, in `crates/sim/src/defs/research.rs`: **new variants go at each enum's end** (they hash by declaration index); the pinning test of saved names and hashes there. The Syndicate's lines, just added, are the newest model: `crates/sim/src/defs/syndicate/research.rs` and its tests in `crates/sim/tests/syndicate_research/`.
- **A weapon's upgrade:** `upgrade: Some(WeaponUpgrade { line, per_level })` in a unit's `AttackAttrs` (model: `crates/sim/src/defs/gdo/units/rocketman.rs`), applied in `crates/sim/src/combat/upgrades.rs` by the shooter's owner's levels.
- **The occupants' fire:** `OccupantFire { stand_in: [(Recruit, Militant)], range_bonus_gu, bonus_for }` in `defs/cults/structures/garrison.rs` and `defs/cults/units/bastion.rs`.
- **Range from research:** `Effect::Range { kinds, gu }` (`crates/sim/src/tech_effects.rs`; model: Reinforced Barrels in `defs/gdo/mechanics_research.rs`).
- **The client:** the Temple's panel `crates/game/src/command_ui/interface/templates/cults/temple.rs` (its keys come from the def's parts; X renamed Cancel Upgrade); the Gunworks' kind `crates/game/src/kinds/cults/gunworks.rs` (`PanelTemplate::NONE`, its doc saying no panel); the research keys' labels (grep `tech_label`); the client tests `crates/game/src/command_ui/interface/tests/{cults,recruit}.rs`.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The techs:** `ResearchLine::GunTuning`; `Tech::GunTuningL1`, `L2`, `L3` and `Tech::LongBarrels`; their `TechDef`s with the design's names, costs and BaseResearchTimes (`> Costs`): level 2 requires a Junkyard, level 3 a Grease Pit (`requires_structures`), each its previous level; Long Barrels requires nothing beyond the Gunworks, its effect the Gunner's Range +1.
2. **The Gunworks** as the Temple: its queue engine, its research (Gun Tuning 1 to 3, then Long Barrels, queue 5), its doors (entrance B, exit C, capacity 4, Recruits only), evacuating its footprint when destroyed; its def test as the design says. A Recruit's right-click on its own player's Gunworks is now Enter.
3. **The amounts:** the Militant +1, the Gunner +2, the Seeker +1, the Sparrow +1 Damage a level on the Gun Tuning line; nothing on the Hand of Heaven or the Recruit's own attack. A Recruit firing from a Garrison or a Bastion fires the Militant's attack with the Militant's bonus: check that it comes through `stand_in`, and make it if not.
4. **Sim tests** in a new `crates/sim/tests/cults_research/` (wired into the Cults' test program beside the Temple's research tests: find them with `grep -rln Temple crates/sim/tests`), per the three entries' Verification:
   - Recruits ordered into an own Gunworks enter it; Gun Tuning 1 queued there progresses faster with more Recruits inside and pauses with none;
   - after level 1, a Militant hits a 0-armour target for 5 (4 before), a Recruit firing from a Garrison for 5 too, a Gunner, a Seeker and a Sparrow by their amounts, a Hand of Heaven unchanged;
   - level 2 refused (`Reject::Requires(Junkyard)`) until a Junkyard is finished, level 3 likewise with a Grease Pit; checked when queued only;
   - after Long Barrels, a Gunner fires at an enemy 6 grid units off (edge to edge) that another unit spots, where before it had to close to 5; 7 from inside a Garrison;
   - a def test of the four techs and the four units' amounts.
5. **The client:** the Gunworks' panel as the Temple's (Q Gun Tuning's next level, W Long Barrels, A/S/D/F, V Eject All, X Cancel Upgrade), its kind's doc, the research keys' labels and greyed reasons ("Requires a Junkyard", "Requires a Grease Pit"); a client test of its keys; the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and `docs/playtest/controls.md` and `placeholders.md` (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) regenerated.
6. **Goldens:** a game with a Gunworks now holds its queue engine's idle state, which the state hash includes, so such a golden's hashes may move with nothing else. Prove it before re-blessing: with the Gunworks' new state hashed as before (a throwaway edit, undone by editing), the golden passes unchanged; then re-bless it (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`) and report it with that reason. A golden that moves otherwise is a fault (the computer player's Recruits entering the Gunworks, say): find why, and report it without re-blessing.
7. **Docs:** where `docs/architecture/` describes the Cults' research (grep `Temple` and `Recruit staffing`): the Gunworks beside the Temple. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-R2** (the Syndicate units' upgrade amounts): `crates/sim/src/defs/syndicate/units/*.rs`, `defs/syndicate/structures/laser_turret.rs`, `crates/sim/tests/syndicate_research/`, the upgrade paragraph of `docs/architecture/combat.md`.
- **M12-E**, being merged by the Director (the Guard's EMP Grenade; a disabled vehicle's Attack resumed at its release): `crates/sim/src/{grenades.rs,sim/throws.rs,sim/disabled.rs,orders/engage.rs,orders/state.rs}`, `defs/syndicate/units/guard.rs`, one line in `defs/cults/units/disciple.rs`, the client's panel tests, the panels' snapshot and `docs/playtest/controls.md`. Regenerate the snapshot and the playtest docs for your own changes all the same: the Director merges the generated files.

## Commit
One commit, `M13-G: the Gunworks' research: Gun Tuning and Long Barrels, staffed by Recruits`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Grease Pit** (its research is the next phase's): it stays unenterable.
- **The computer player:** don't teach it to research or to staff the Gunworks.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the techs and the amounts placed (any that differed from its doc);
- how the Garrison's and the Bastion's Recruits get the bonus;
- the tests (names), each with what it shows;
- any golden re-blessed, and the proof it moved by its hash only;
- the checks (each, green or not).
