# Task M10-H1b: finish M10-H1 (the Arsenal's research): compile, the panel, the core tests, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M10-H1's work in progress (one commit, `bb4900fc`, **never compiled**), seed your build cache from its worktree (idle), format and build, in the background:
`git cherry-pick bb4900fc && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad1f66b2092e31549/target target && cargo fmt --all && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
M10 builds the GDO's research (design changes 0594 to 0598). The mechanisms exist:
- technologies for any faction (`crates/sim/src/defs/research.rs`);
- weapon lines (`AttackAttrs::upgrade: Option<WeaponUpgrade { line, per_level }>`, `crates/sim/src/combat/upgrades.rs`: the bonus on the weapon copy's damage and a falloff's floor, an area weapon's damage its total, a projectile keeping its launch damage);
- a player's line levels (`augmentation::LineLevels`, the `Research` view).

M10-H1 is the **content**: the Arsenal researches its three lines, and the GDO's missile and barrel weapons follow theirs. When it is done, a player can build an Arsenal, research Missile Weapons 1, and see every Raptor hit for 16 instead of 14.

## Where M10-H1 stopped (written, never compiled)
- **Techs:** nine `Tech` variants appended after the Cults' four, three `ResearchLine`s, their `TechDef`s in `crates/sim/src/defs/gdo/research.rs`; the pinning test extended to the nine.
- **The Arsenal:** a `ProductionDef` with no recipes and a `ResearchDef` (the nine, queue 5).
- **The weapons:** `upgrade` on the Rocketman, Raptor, Hornet, Dragonfly, Missile Turret, Peacekeeper, the Twister's gun and the Artillery Rig; none on drones or mines.
- **The client:** `tech_label` for the nine (`commands/table.rs`); `BuildPrice::crystals_and_supplies` shown by `price_text` (`crates/game/src/hud/info_panel/hint.rs`) and set for research keys (`conditions.rs`).
- **Docs:** the Research bullet in `docs/architecture/production.md`.

Its own notes on what may break:
- `crates/game/src/command_ui/interface/tests/temple.rs` (about line 145) loops over `Tech::ALL` asserting the Temple offers each: loop over the Temple's own techs (its `ResearchDef`) instead.
- `ruleset/check.rs` with the Arsenal (its exit rule on its footprint).
- `Tech::ALL` maps in `production/queue.rs` (about line 156) and `feedback.rs` (`requires_tech_text`).

## The design (cite locations, never quote)
- `factions/gdo/structures/arsenal.md > Research`: the lines and their weapons, `> Level requirements`, `> Costs` (prices, times, the per-level table), `> Panel`.
- `core/tech_and_research.md > Research` (Shared Rules, Research Prerequisites).
- Change entry 0594 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0594-gdo-arsenal-research.md`): its Verification.
- `factions/gdo/overview.md` (Power: the speed ratio).

Check M10-H1's numbers against `> Costs` and `> Level requirements` as you go: a wrong price or bonus is yours to fix.

## Goal, in this order (amend after each)
1. **Compile** and fix what fails, keeping M10-H1's design. `cargo fmt --all`.
2. **The existing tests:** `cargo test --workspace --no-fail-fast`. Fix the ones M10-H1's data breaks (the notes above), keeping what each test means.
3. **The panel snapshot** (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`): re-bless it and check that only the Arsenal's block changed.
4. **Client tests**, beside `interface/tests/temple.rs`:
   - the Arsenal's keys and labels;
   - the next level after a completion;
   - level 2 greyed "Requires …" while its required structure is missing;
   - the price with its Supplies (175 crystals + 4 Supplies, if `> Costs` says so).
5. **Sim tests with the real data**, in a new `crates/sim/tests/arsenal_research/` wired into a GDO test binary. Copy the helpers from `crates/sim/tests/research/main.rs`. Give the GDO side power (a Deployment Center and Generators), or its research stands still. Each shows one thing:
   - Missile Weapons 1 completes after its frames, and an **existing** Raptor's hit goes 14 → 16 (`SimEvent::Hit`'s damage on a target with no armour), and a Raptor made after it too;
   - level 2 refused without its required structure (`Reject::Requires…`) and for Supplies while short; with both it queues; X refunds crystals and Supplies; the Arsenal's destruction refunds them;
   - under low Power the research runs at the speed ratio (compute the ratio from the code's `PowerSummary`, not from a guess).
6. **Goldens:** `cargo test --workspace --test sim_golden`. A golden with an Arsenal may move only because the Arsenal now carries a research queue in its state. For such a golden:
   - check its asserts still hold;
   - re-bless it alone (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`);
   - name it in your commit's body and your report.

   Any other move: stop and report its name and the first tick it differs.
7. **The checks**, below.

The other tests with real data (the Rocketman's area total and Target Lock, the Artillery Rig, the Twister's gun but not its mines or the drones, a projectile in flight, a Bunker's occupant, a neutral Raptor through a save) come in a later test phase: don't write them.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-C** (armour by line): `ObjectDef` (`defs.rs`), `popup.rs`, `combat/targeting.rs`, `combat/step.rs`, `economy/defeat.rs`, `testing/invariants/augmentations.rs`.
**M10-D** (sight and leash), soon: `defs/research.rs`' `Effect` (keep to `Tech` and `ResearchLine`), `work_speed.rs` and its callers, `vision/`, `tether.rs`, the client's `command_ui/indicators/leash.rs`.
Keep out of those. Put no armour data on any unit (M10-H2).

## Commit
Amend M10-H1's commit. Its subject at the end: `M10-H1: the Arsenal's research: its three lines, its panel, and the GDO's weapons following Missile and Barrel Weapons`, with ` WIP` dropped only when every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No armour data (M10-H2), no Career Campus (M10-J), no effect kinds of your own, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only M10-H1's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the compile fixes, and any number you corrected against the design;
- the existing tests you changed and why;
- the snapshot;
- the new tests (names), each with what it shows;
- goldens re-blessed and why;
- the checks (each, green or not).
