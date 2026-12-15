# Task M14-R1: the Colonists' research: six buildings research, the six level lines and their weapon and armour bonuses, all 27 techs (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad819a79c296df8af/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Colonists research at six buildings, which have no commands yet: the **Fusion Core** (Shield Generators, Energy Weapons, Plasma Drills, Power Cells), the **Exophysics Engine** (Antimatter Generators, Field Catalysts), the **Structural Analyzer** (Adaptive Suits, Adaptive Plating, Adaptive Spaceframes, Compact Storage), the **Navigation Spire** (Charge Accelerators, Hangar Fabricators: the Carrier's), the **Relay Array** (Low-Latency Control), the **Psionic Amplifier** (Psionic Resonance, Preservation: the Psion's). Six level lines of **3 levels** each, every level needing only the one before it (no building requirement), and nine one-offs (three economic, two the Carrier's, one the Observer's, Transporter's and Drone's speed, two the Psion's, one the Transporter's and Shield Battery's energy): **27 techs**, all added in this phase so that the later Colonists phases add none. Weapons and armour follow the lines with the mechanisms the other factions use; Shield Generators and the nine one-offs get their effects in later phases (M14-S, M14-E, and M14-P for the Psion's): here they are techs without effects.

**Costs and times** (the change entry 0661, placeholders until the design's numbers pass): the other factions' prices in Space Crystals, no Supplies: every line's Level 1 100 SC and 960 frames, Level 2 175 SC and 1200 frames, Level 3 250 SC and 1440 frames; every one-off 150 SC and 960 frames. Put them in one place each (as `defs/syndicate/research.rs` does), its doc saying they are the other factions' prices until the numbers pass (cite the buildings' `> Research`; no change-entry or question numbers in code).

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`:
- `factions/colonists/structures/README.md > Upgrade Layout`; `core/tech_and_research.md > Research` (its Shared Rules, and `> Upgrade stats`);
- `factions/colonists/structures/{fusion_core,exophysics_engine,structural_analyzer,navigation_spire,relay_array,psionic_amplifier}.md` (`> Research`; their Placeholder stats: the buttons' keys, which give each building's research order, and the queue of 5);
- each unit's and defense's own upgrade lines: `factions/colonists/units/*.md` and `factions/colonists/structures/{plasma_turret,skysling}.md` (grep `Upgrades per level`, `Adaptive`, `Energy Weapons`, `Antimatter`).

The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0655-colonists-research-three-levels.md` (find the exact names with `ls`), `0656-*`, `0659-colonists-line-names.md`, `0660-colonists-upgrade-stats.md`; `0658-colonists-economic-one-offs.md` for the one-offs' names and buildings only; `0661-q0264-colonists-research-placeholder-costs.md` (the prices); `0662-navigation-spire-carrier-one-offs.md` for its two one-offs' names, building and panel order only, `0663-relay-array-low-latency-control.md` likewise, `0664-psion-energy-psionic-amplifier.md` for its two techs and the Psionic Amplifier's panel only (the Psion's energy and the ability's rename are M14-P's), `0665-power-cells.md` for its name, building and key only.

## The map (on master)
- **The techs:** `crates/sim/src/defs/research.rs`: `ResearchLine` and `Tech` (fieldless enums hashed by declaration index: **your variants after each one's last**), the research table's size, `ResearchLine::techs`, the pinning test of saved names and hashes. A faction's research file: `crates/sim/src/defs/syndicate/research.rs` is the model (its level prices, its one-off price, its def tests); yours is a new `crates/sim/src/defs/colonists/research.rs`. The latest commit that added techs is the model of every place a new one goes (`git log --oneline -5 -- crates/sim/src/defs/research.rs`, then `git show --stat` of it).
- **A research building:** `crates/sim/src/defs/syndicate/structures/optics_lab.rs` (its `ResearchDef`: the techs in its panel's key order, a queue of 5, no unit; its def test); the six buildings: `crates/sim/src/defs/colonists/structures/{fusion_core,exophysics_engine,structural_analyzer,navigation_spire,relay_array,psionic_amplifier}.rs`.
- **The bonuses:** `AttackAttrs::upgrade` (`WeaponUpgrade { line, per_level }`, `crates/sim/src/defs/units/attack.rs`) and `ObjectDef::armor_upgrade` (`ArmorUpgrade { line, per_level: Armor { point, full } }`, `crates/sim/src/defs.rs`); how they apply, in `crates/sim/src/combat/upgrades.rs`'s module docs: an area attack's Damage is its total over the circle; damage by distance takes the bonus on MaxDamage and MinDamage, so it lands after the falloff; a damage ramp multiplies the raised Damage. The GDO's units are the model (`grep -rn -E 'WeaponUpgrade \{|ArmorUpgrade \{' crates/sim/src/defs/gdo`). The Colonists' units and defenses: `crates/sim/src/defs/colonists/{units,structures}/`.
- **The client** must keep compiling and passing: `tech_label` in `crates/game/src/command_ui/interface/commands/table.rs` matches every `Tech` (give each of yours a short label, as the others have); a client test that says a tech building has no commands (`grep -rn -i -E 'fusion_core|exophysics|structural_analyzer|navigation_spire|relay_array|psionic_amplifier' crates/game/src --include=*.rs | grep -i test`) now meets one that researches: change it so it holds (its panel is the next phase's, M14-R2), and say how. The panel's research part gives a building its keys from its research list (`research` in `crates/game/src/command_ui/interface/templates/parts.rs`), so the six buildings' panels gain them now: regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`), checking with `git diff --stat` and a grep of the diff that only those buildings' lines moved.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The lines and techs:** six `ResearchLine` variants (Shield Generators, Energy Weapons, Antimatter Generators, Adaptive Suits, Adaptive Plating, Adaptive Spaceframes) and 21 `Tech` variants: the 18 levels (each level after its previous; no building requirement; named as 0659 has them, with their level as the other lines have it) and Plasma Drills, Compact Storage, Field Catalysts, Charge Accelerators, Hangar Fabricators, Low-Latency Control, Psionic Resonance, Preservation, Power Cells (the design's name for the Psion's ability the code calls Preserve: its rename is M14-P's). Shield Generators' levels and the nine one-offs have no effect yet: each one's doc comment names its design location and the phase that gives it its effect (M14-S, M14-E).
2. **The six buildings research:** each its `ResearchDef`, its techs in its panel's key order, a queue of 5, no unit; their def tests.
3. **The bonuses** of 0660, on every weapon and type each design file lists: Energy Weapons on the Legionnaire's Sabre and Rifle, the Slinger's Rifle, the Psion, the Lancer, the Demolisher, the Talon and the Plasma Turret; Antimatter Generators on the Slinger's missiles, both the Warden's weapons (its torpedoes' +10 being the area's total) and the Skysling; the armour lines on the types each covers (Adaptive Plating covering the Drone), +1/+1 per level and +1/+2 for the Demolisher, the Shield Battery and the Carrier. A unit with two forms takes its line in both. Where a design file and 0660 differ, follow the design file and say so in your report.
4. **Sim tests**, beside the other factions' research tests (`grep -rln -E 'ReinforcedBarrels|FieldArmor' crates/sim/tests` to find their program): a level queued at its building, paid and completed (Adaptive Suits 1 at a Structural Analyzer: 100 SC, 960 frames); Level 2 refused until Level 1 completes, with no building required; after Adaptive Plating 1 a Drone's armour reads +1/+1 and a Demolisher's +1/+2; a Demolisher with Energy Weapons 1 deals 7 per hit at first and 21 at full ramp; a Lancer's hit gains 1 at its nearest and farthest gaps; a Warden's torpedo's total over its circle gains 10 per level; units made after a level and those before it alike. **A def test** of the coverage: each Colonists kind's lines and amounts, as one table, so that a later change of numbers is one place to read.
5. **Goldens:** a game with one of the six buildings now holds its idle queue engine, which the state hash includes, so such a golden may move. Prove it before you re-bless: with a throwaway edit of `ProductionCapability::hash` (`crates/sim/src/production.rs`) hashing the six kinds' production as `None::<Production>`, run `cargo test -p sc_sim --test sim_golden`: every golden must pass. Undo it, re-bless only those (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), and check with `git diff --stat` that only those files moved. One that fails with the throwaway too: report it, don't re-bless it. If the computer player now researches any of the new techs, say so (don't change it).
6. **Docs:** `docs/architecture/` where the research lines and buildings are listed (`grep -rln -E 'ResearchLine|research building' docs/architecture`): the Colonists'. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-RB** (the client's research buttons, one rule for every faction): `crates/game/src/command_ui/interface/conditions.rs` (`Conditions::key`), `commands.rs` and `commands/table.rs` (it may remove `PanelCommand::Researching` and its arms; your `tech_label` arms sit beside them), the research templates' docs, every faction's panel tests, the panels' snapshot, `docs/playtest/controls.md`. Generated files merge when each phase regenerates its own lines.
- **M12-O2**, being merged by the Director: `Effect::Insight` at `Effect`'s end (no techs), `network/services.rs`, `combat/damage.rs`, `buffs.rs`, `augmentation/stats.rs`.

## Commit
One commit, `M14-R1: the Colonists' research lines and techs, and their weapon and armour bonuses`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The effects of Shield Generators and the nine one-offs**, the Psion's energy and the rename of its Preserve (M14-P) (later phases), **the panels** (M14-R2), **the computer player**.
- **Refined-resource costs** (Essence, Flux, Alloys: the numbers pass).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the lines, the techs (their indices) and the buildings' lists;
- the bonuses placed (any where a design file and 0660 differ, and which you followed);
- the tests (names), each with what it shows; the client test changed, and how;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the checks (each, green or not).
