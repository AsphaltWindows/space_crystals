# Task M10-H2: Field Armor (content): the GDO's infantry follow the Field Armor line

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aabc4ff7c593e0ba6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research. Already built:
- **Armour by line** (M10-C): `ObjectDef::armor_upgrade: Option<ArmorUpgrade { line, per_level: Armor }>` (`crates/sim/src/defs.rs`). Every hit meets `Object::armor_with(research)` (`popup.rs`; helpers in `combat/upgrades.rs`). `economy::defeat::keeps_research` keeps a defeated player's research on a neutral unit whose armour it raises.
- **The Arsenal** (M10-H1): its three lines, `ResearchLine::FieldArmor` among them (techs Field Armor 1 to 3, `crates/sim/src/defs/gdo/research.rs`); its panel's E key; the real-data tests in `crates/sim/tests/arsenal_research/` (helpers in its `main.rs`: `research()`, `queue()`, `cancel()`, `completed()`, `cancelled()`, `spawn()`).

Field Armor's levels have no effect yet: this phase adds the **data** and its end-to-end tests.

## The design (cite locations, never quote)
- `factions/gdo/structures/arsenal.md > Research > Field Armor` (which units: every GDO infantry unit, both Peacekeeper forms) and its `> Costs` table (+1 PointArmor and +1 FullArmor per level).
- Each GDO infantry unit's Research upgrades section (`grep -rln 'Field Armor' /home/iv/dev/space_crystals/artifacts/designer/design/factions/gdo/units`).
- `systems/combat.md` (PointArmor against single-target hits, FullArmor against area damage); `core/game_rules.md > On Defeat` (a defeated player's research keeps applying to their former units).
- Change entry 0594 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0594-gdo-arsenal-research.md`): its Verification.

## Goal, in this order
1. **The data:** `armor_upgrade: Some(ArmorUpgrade { line: ResearchLine::FieldArmor, per_level: Armor { point: 1.0, full: 1.0 } })` on every GDO infantry unit the design lists (the plan expects the Peacekeeper, the Rocketman, the Drone Operator and the Field Engineer: check the design). The Shielded Peacekeeper's def is built from the Peacekeeper's: make sure it has the upgrade too, inherited, not copied.
   **Build, run `cargo test --workspace --test sim_golden`, and commit at once** (no golden may move: nothing researches Field Armor in them; if one moves, stop and report its name and the first tick it differs).
2. **Tests with the real data**, in a new `crates/sim/tests/arsenal_research/armour.rs` (one `mod` line in its `main.rs`). Give the GDO side power, as the other tests there do. Each shows one thing:
   - Field Armor 1 completes, and an **existing** Peacekeeper takes 1 less from a single-target hit (`SimEvent::Hit`'s damage), and one made after it too;
   - an area hit on an infantry unit meets its FullArmor + 1;
   - a Shielded Peacekeeper has the bonus too;
   - a GDO unit that isn't infantry (a Raptor) is unchanged;
   - a defeated GDO player's neutral infantry keep the bonus, and still do after a save and load.

   Amend after each test that passes.
3. **The checks**, below.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. A generated doc that a test says is stale (e.g. under `docs/playtest/`): regenerate it as the failing test says (`UPDATE_DOCS=1 …`), and name it in your report.

## Running beside you
**M10-F** (tech gates on toggles): `ToggleDef`, `sim/gate/orders.rs`, `toggle.rs`, the client's `conditions.rs`, `commands.rs`, `feedback.rs`, `crates/sim/tests/rules.rs`. Keep out of those.

## Commit
One commit, `M10-H2: Field Armor: the GDO's infantry follow the Field Armor line`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No weapon data or tests (a later phase), no Career Campus, no client work, no AI work.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the units given the upgrade, and how the Shielded form gets it;
- the tests (names), each with what it shows;
- generated docs regenerated, if any;
- the checks (each, green or not).
