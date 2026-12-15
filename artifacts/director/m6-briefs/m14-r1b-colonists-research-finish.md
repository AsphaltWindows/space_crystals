# Task M14-R1b: the Colonists' research: the build, Stasis Shield and Wideband Sensors, the tests, the goldens, the docs, the checks (finishing M14-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase's build was stopped by the system before it compiled anything: you have its map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is short of memory: one cargo command at a time, never two, and wait for a build without editing meanwhile.** Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from an idle one, format, and build, in the background:
`git cherry-pick 98b6cb611 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/director-dylib/target target && cargo fmt --all && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
The Colonists research at six buildings: the **Fusion Core** (Shield Generators, Energy Weapons, Plasma Drills, Power Cells, Stasis Shield), the **Exophysics Engine** (Antimatter Generators, Field Catalysts), the **Structural Analyzer** (Adaptive Suits, Adaptive Plating, Adaptive Spaceframes, Compact Storage), the **Navigation Spire** (Charge Accelerators, Hangar Fabricators), the **Relay Array** (Low-Latency Control, Wideband Sensors), the **Psionic Amplifier** (Psionic Resonance, Preservation). Six level lines of 3 levels each, every level needing only the one before it; eleven one-offs; **29 techs**. Weapons and armour follow the lines; Shield Generators and the eleven one-offs get their effects in later phases (M14-S, M14-E, M14-P): here they are techs without effects. Prices (placeholders, the other factions'): each line's Level 1 100 SC and 960 frames, Level 2 175 and 1200, Level 3 250 and 1440; each one-off 150 SC and 960 frames.

The earlier phase (M14-R1, commit `98b6cb611`, now yours) wrote all but Stasis Shield and Wideband Sensors; **none of it has been compiled**:
- **Lines and techs** (`crates/sim/src/defs/research.rs`): six `ResearchLine` variants (22 lines), with their `techs`, `name`, `improves` arms and `crates/sim/src/augmentation/levels.rs`'s; 27 `Tech` variants at **indices 67 to 93**: the 18 levels in line order (ShieldGenerators, EnergyWeapons, AntimatterGenerators, AdaptiveSuits, AdaptivePlating, AdaptiveSpaceframes, each L1 to L3), then PlasmaDrills, CompactStorage, FieldCatalysts, ChargeAccelerators, HangarFabricators, LowLatencyControl, PsionicResonance, Preservation, PowerCells. **A known fault: `Tech::ALL` and `Techs` are sized 88; the enum has 94 variants** (96 with Stasis Shield and Wideband Sensors). Check the pinning test's indices against the enum.
- **Tech defs:** `crates/sim/src/defs/colonists/research.rs` (new; the prices in one place; its def tests), `pub(crate) mod research;` in `defs/colonists.rs`.
- **Buildings:** a `ResearchDef` (techs in panel key order, queue 5) and an empty-recipe `ProductionDef` (`ExitRule::Network`) in each of `crates/sim/src/defs/colonists/structures/{fusion_core,exophysics_engine,structural_analyzer,navigation_spire,relay_array,psionic_amplifier}.rs`, each def test updated. Whether `Ruleset::check` accepts `ExitRule::Network` on a Colonists building is unchecked.
- **Bonuses**, inserted by script: Energy Weapons on the Sabre (+2), the Rifle (+1, `RIFLE_WEAPON`, the Slinger's too), the Psion (+3), the Lancer, the Demolisher, the Talon (+1 each), the Plasma Turret (+2); Antimatter Generators on the Slinger's and the Warden's missiles (+1), the Warden's torpedoes (+10, its area total), the Skysling (+1); the armour lines +1/+1 a level on each type they cover, +1/+2 on the Demolisher, the Shield Battery and the Carrier; Adaptive Plating covers the Drone. The Sabre's and Rifle's def tests (whole `AttackAttrs`) were edited to match; the `assert_legionnaire` helper in `defs/colonists/tests` may need it too. The bonuses' new comments cite design paths not yet checked by `design_citations`.
- **Client:** `tech_label`'s 27 arms (`crates/game/src/command_ui/interface/commands/table.rs`); the six `crates/game/src/kinds/colonists/*.rs` module docs.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/structures/README.md > Upgrade Layout`; `core/tech_and_research.md > Research`; the six buildings' `> Research` and Placeholder stats (their panel lines give the order); the units' upgrade lines (grep `Upgrades per level` in `factions/colonists/units/*.md`). Stasis Shield: `factions/colonists/structures/fusion_core.md > Research` (`Stasis Shield`), and the change entry `/home/iv/dev/space_crystals/artifacts/designer/changes/0667-stasis-shield-research.md` (its name, building and key only: its gate on the Shield Battery is a later phase's); Wideband Sensors: `factions/colonists/structures/relay_array.md > Research` and `0668-wideband-sensors.md` (its name, building and key only: the Observer's sight and detection are a later phase's). The lines' and bonuses' Verification: `0655-*`, `0659-*`, `0660-*` in the same folder (find the names with `ls`).

## Goal, in this order (amend the commit after each step)
1. **The build passes**, then `cargo test -p sc_sim --lib -- research colonists augmentation`.
2. **Stasis Shield and Wideband Sensors:** `Tech::StasisShield` after `PowerCells` (index 94), then `Tech::WidebandSensors` (95; the table 96); each its def (a one-off's price, no effect: its doc comment names its design location and the phase that gives it its effect, M14-E); Stasis Shield last in the Fusion Core's list (the panel's research part puts a fifth on A, as the design has it), Wideband Sensors after Low-Latency Control in the Relay Array's (W); `tech_label`.
3. **The client:** a client test that says one of the six buildings has no commands (`grep -rn -i -E 'fusion_core|exophysics|structural_analyzer|navigation_spire|relay_array|psionic_amplifier' crates/game/src --include=*.rs | grep -i test`) now meets one that researches: change it to what it shows. Regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); check with `git diff --stat` and a grep of the diff that only the six buildings' lines moved.
4. **Sim tests**, beside the other factions' research tests (`grep -rln -E 'ReinforcedBarrels|FieldArmor' crates/sim/tests`): a level queued at its building, paid and completed (Adaptive Suits 1 at a Structural Analyzer: 100 SC, 960 frames); Level 2 refused until Level 1 completes, with no building required; after Adaptive Plating 1 a Drone's armour +1/+1 and a Demolisher's +1/+2; a Demolisher with Energy Weapons 1 deals 7 a hit at first and 21 at full ramp; a Lancer's hit gains 1 at its nearest and farthest gaps; a Warden torpedo's total over its circle gains 10 a level; units made before and after a level alike. A def test of the coverage: each Colonists kind's lines and amounts, as one table.
5. **Goldens:** a game with one of the six buildings now holds its idle queue engine, which the state hash includes, so such a golden may move. Prove it before you re-bless: with a throwaway edit of `ProductionCapability::hash` (`crates/sim/src/production.rs`) hashing the six kinds' production as `None::<Production>`, every golden must pass (`cargo test -p sc_sim --test sim_golden`). Undo it, re-bless only those (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), and check with `git diff --stat` that only those files moved. One that fails with the throwaway too: report it, don't re-bless it. If the computer player now researches any of the new techs, say so (don't change it).
6. **Docs:** `docs/architecture/` where the research lines and buildings are listed (`grep -rln -E 'ResearchLine|research building' docs/architecture`). Cite design locations; never quote them.
7. **The commit:** amend it, its subject `M14-R1: the Colonists' research lines and techs, and their weapon and armour bonuses` (without `(WIP)` and without its line about the stopped build), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-RBb**, finishing one rule for every faction's research keys: `crates/game/src/command_ui/interface/` (`conditions.rs`, the templates, the panel tests), the `PanelCommand::Researching` row of `commands/table.rs`, the panels' snapshot and `docs/playtest/controls.md`. Generated files merge when each phase regenerates its own lines: regenerate yours, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The effects of Shield Generators and the eleven one-offs**, Stasis Shield's gate, the Observer's sight and detection, the Psion's energy (later phases), **the panels' own work** (M14-R2), **the computer player**, **refined-resource costs**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- what the build needed, and any fault the tests found in the code (with its fix);
- the techs (their indices), Stasis Shield's and Wideband Sensors' keys;
- the tests (names), each with what it shows; the client test changed, and how;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the checks (each, green or not).
