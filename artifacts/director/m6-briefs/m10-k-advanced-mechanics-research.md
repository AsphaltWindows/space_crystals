# Task M10-K: Advanced Mechanics' research (content): Vehicle Plating and Reinforced Structures

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a15d5263f68375477/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
Design change 0599: Advanced Mechanics researches two armour lines of three levels. Every mechanism exists; this phase is **content**:
- **Lines and levels:** `ResearchLine` and `Tech` (append-only, places pinned by `saved_names_and_hashes_stay`) and `TechDef`, in `crates/sim/src/defs/research.rs`. The GDO's techs are in `defs/gdo/research.rs` (the Arsenal's lines, with `requires_structures` per level) and `defs/gdo/campus_research.rs`.
- **Armour by line:** `ObjectDef::armor_upgrade: Option<ArmorUpgrade { line, per_level: Armor }>`, applied by `Object::armor_with` (`popup.rs`; helpers in `combat/upgrades.rs`). The GDO's infantry follow Field Armor this way (`defs/gdo/units/peacekeeper.rs`).
- **Construction sites:** a site is its building's own object with a `construction` state, so it reads its building's def and armour.
- **A research structure:**
  - sim: the Arsenal (`defs/gdo/structures/arsenal.rs`: a `ResearchDef`, queue 5, and a `ProductionDef` that makes no unit);
  - client: its panel template (`crates/game/src/command_ui/interface/templates/gdo/arsenal.rs`, wired in `kinds/gdo/arsenal.rs`), whose X is named Cancel Upgrade;
  - `tech_label` in `commands/table.rs`;
  - real-data tests: `crates/sim/tests/arsenal_research/`.
- **A debug grant**, for tests that don't test the research itself: `TestSim::grant_at(tick, player, tech)`.

## The design (cite locations, never quote)
- `factions/gdo/structures/advanced_mechanics.md > Research`: `> Vehicle Plating`, `> Reinforced Structures`, `> Level requirements`, `> Costs and values` (the placeholders), `> Panel`;
- `core/entities.md > Building armor rule` (n, and FullArmor per grid square);
- each covered unit's and building's Research upgrades section (`grep -rln 'Vehicle Plating\|Reinforced Structures' /home/iv/dev/space_crystals/artifacts/designer/design/factions/gdo`);
- `factions/gdo/structures/arsenal.md > Level requirements` (counted and checked the same way);
- change entry 0599 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0599-advanced-mechanics-armour.md`): its Implementation impact and Verification.

## Goal, in this order (amend after each)
1. **The techs, the structure and the armour data.**
   - Two `ResearchLine`s and six `Tech`s, appended after the Campus's.
   - Their `TechDef`s: the placeholder prices and times; level 2 needs a Supply Tower and level 3 an Industrial Powerplant, as the Arsenal's lines need theirs.
   - The pinning test extended.
   - Advanced Mechanics' `ResearchDef` (the six, queue 5) and a `ProductionDef` that makes no unit, as the Arsenal's.
   - `armor_upgrade`:
     - Vehicle Plating: +1 PointArmor and +1 FullArmor a level, on the Raptor, the Twister, the Artillery Rig and the Prospector;
     - Reinforced Structures: on every GDO building the design lists, each with its own `per_level` (+1 PointArmor, and +1 FullArmor per grid square of its footprint: a 2x2 +1 / +4). Derive it from the footprint if that keeps the defs simple.
     - Mines and drones get neither.
     - A building whose armour changes while it is lowered or in another form: say so in your report; don't invent a rule.
   - **Build, run `cargo test --workspace --test sim_golden`, and commit at once.** A golden with an Advanced Mechanics may move only because it now carries a research queue in its state: check its own asserts still hold, re-bless it alone, and name it in the commit's body. Any other move: stop and report its name and the first tick it differs.
2. **The client:**
   - the Advanced Mechanics panel as the Arsenal's (Q Vehicle Plating, W Reinforced Structures, X Cancel Upgrade), and `tech_label`s for the six;
   - the panel snapshot re-blessed, its Advanced Mechanics block alone changed;
   - a client test of its keys, a key greyed with its requirement's reason, and a key gone after level 3;
   - the playtest controls doc regenerated (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).
3. **Tests with the real data**, in a new `crates/sim/tests/mechanics_research/` (wired in `tests/sim_gdo_colonists.rs` as `arsenal_research` is; helpers copied from its `main.rs`; give the GDO side power). Each shows one thing (0599's Verification):
   - Reinforced Structures 1: a 2x2 Arsenal's armour reads 2 / 8 (was 1 / 4), and a Peacekeeper's 10-damage hit on it does 8, not 9;
   - an Extraction Plate goes from 2 / 2 to 3 / 3, and a building under construction gets the bonus too;
   - Vehicle Plating 1: a Raptor's armour reads 2 / 2, and a Peacekeeper's armour is unchanged;
   - level 2 is refused without a Supply Tower, and level 3 without an Industrial Powerplant (`Reject::Requires`);
   - a defeated player's neutral vehicle keeps its plating.
4. **Docs:** `docs/architecture/production.md`'s Research bullet (Advanced Mechanics and its lines, the armour). Regenerate any other generated doc that a test says is stale. Cite design locations; never quote them.
5. **The checks**, below.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**MQ10b** (the golden `gdo_research`): one test in `tests/golden/main.rs`, a new `tests/golden/research.rs` and `golden/gdo_research.json`, and the goldens' list in `docs/architecture/replays-and-golden-hashes.md`. Keep out of their files.

## Commit
One commit, `M10-K: Advanced Mechanics' research: Vehicle Plating and Reinforced Structures`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No new mechanism, no aircraft armour, no one-offs at Advanced Mechanics (not designed), no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the techs and the structure; the units and buildings given armour, and how each building's `per_level` is set;
- goldens re-blessed and why;
- the client;
- the tests (names), each with what it shows;
- design gaps;
- the checks (each, green or not).
