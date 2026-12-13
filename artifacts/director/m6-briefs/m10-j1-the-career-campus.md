# Task M10-J1: the Career Campus's research (content): its three one-offs, their effects, its panel, and a debug command to grant a technology

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a447a93def8061996/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research. The mechanisms all exist:
- **Technologies** for any faction: `crates/sim/src/defs/research.rs` (`Tech`, append-only, its places pinned by `saved_names_and_hashes_stay`; `TechDef`; the table `Ruleset::techs`).
- **Effects** (`TechDef::effects`), read through `crate::tech_effects::TechEffects`:
  - `Effect::Work { kinds, job: Job, time: Ratio }` and `Effect::RepairPrice { kinds, price: Ratio }`;
  - `Effect::Sight { kinds, gu }` and `Effect::Leash { kinds, gu }`;
  - `Ruleset::check` refuses an effect on a kind that can't do it.
- **A research structure:** the Arsenal is the model. Its def (`defs/gdo/structures/arsenal.rs`) has a `ResearchDef` (queue 5) and a `ProductionDef` that makes no unit. Its techs are in `defs/gdo/research.rs`. Its client panel is `crates/game/src/command_ui/interface/templates/gdo/arsenal.rs`, wired in `kinds/gdo/arsenal.rs`. Its real-data tests are in `crates/sim/tests/arsenal_research/`.
- **Tech gates on toggles** (`ModeToggleDef::gate`).

This phase is the Career Campus's **content**: it researches its three one-offs, and two of them change work, sight and leash. **Shield Training gets no effect here.** Gating the Riot Shield on it changes behaviour across many tests and goldens, and is the next phase (M10-J2). After this phase the Campus researches all three, and only Shield Training does nothing yet.

The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head only (the Director's amendments), and decision T11.

## The design (cite locations, never quote)
- `factions/gdo/structures/career_campus.md > Research`:
  - `> Shield Training`, `> Mechanical Expertise`, `> Improved Communications`: each with its placeholder price, time and amounts;
  - `> Panel`;
  - the Campus's own header (built by the Deployment Center, its TechPrerequisite).
- `factions/gdo/units/field_engineer.md`, `twister.md` (Mines), `drone_operator.md` (Drone Stock, the leash), `raptor.md`: their Research upgrades sections.
- `systems/mechanics/hp_restoration.md` (the Repair archetype); `core/tech_and_research.md > Research`.
- Change entries 0595 to 0598 (`/home/iv/dev/space_crystals/artifacts/designer/changes/`): their Verification, except 0595's gate (M10-J2).

## Goal, in this order
1. **The techs and the Campus.** Build and commit right after this step.
   - Append three `Tech` variants after the Arsenal's nine, in the panel's order: Shield Training, Mechanical Expertise, Improved Communications. Put their `TechDef`s (one-offs: no line, level 0) in `defs/gdo/research.rs` or a new `defs/gdo/campus_research.rs`, with the design's prices and times. Extend the pinning test to them.
   - The effects:
     - **Mechanical Expertise:** the Field Engineer's Build and Repair work at time × 2/3; its repair price × 2/3; the Twister's and the Drone Operator's Purchase at time × 2/3. Check each kind does that job (`Job::done_by`).
     - **Improved Communications:** Sight + 2 GU on the Raptor, the Twister and the drone; Leash + 2 GU on the drone. The Drone Operator's own sight stays.
     - **Shield Training:** no effects.
   - The Career Campus's def gets the `ResearchDef` (the three, queue 5) and a `ProductionDef` that makes no unit, as the Arsenal's. The ruleset's checks must pass.
   - `cargo test --workspace --test sim_golden`: a golden with a Career Campus may move only because the Campus now carries a research queue in its state. Check its asserts still hold, re-bless it alone, and name it in your commit's body. Any other move: stop and report its name and the first tick it differs.
2. **A debug command to grant a technology** (decision T11), for tests, goldens and QA: `DebugCommand::CompleteResearch { player, tech }` (name yours). It completes the tech for that player as a finished research does, with no building (reuse `complete_research`'s effect on the player, or split it). It is refused for a tech the player already has. Add a `testing` helper that sends it. One test.
3. **The client:** the Campus's panel, a template like the Arsenal's (Q, W, E and X Cancel, `> Panel`), with `tech_label`s for the three; the panel snapshot re-blessed, its Campus block alone changed; a client test of the Campus's keys and labels, and of a key gone once its tech is researched.
4. **Tests with the real data** in a new `crates/sim/tests/campus_research/` (wired like `arsenal_research/`; copy its helpers; give the GDO side power). Each shows one thing:
   - Shield Training queues for 150 Space Crystals + 4 Supplies, completes after 960 frames, and X refunds both while it is queued;
   - after Mechanical Expertise:
     - a Field Engineer's Bunker site completes in its frames × 2/3, rounded to the nearest;
     - Buy Mine takes 53 frames and Build Drone 107;
     - a purchase under way when the tech completes speeds up at once;
     - a Field Engineer's repair restores HP 1.5 times as fast, at the same spend per second, so a full repair costs a third of the target's price;
     - a Recruit's or another worker's work is unchanged;
   - after Improved Communications:
     - a Raptor reveals 9 GU, a Twister 8, a drone 7 (the Drone Operator unchanged);
     - a drone falls past 10 GU from its operator, edge to edge, not 8;
     - a drone in flight when the tech completes sees farther at once.
5. **Docs:** the Research bullet in `docs/architecture/production.md` (the Campus and its three; the debug command where debug commands are listed). Generated docs a test says are stale (`docs/playtest/`): regenerate them as the failing test says (`UPDATE_DOCS=1 …`). Cite design locations; never quote them.
6. **The checks**, below.

Amend after each step that works.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-H2** (Field Armor): the GDO infantry's defs (`defs/gdo/units/{peacekeeper,rocketman,drone_operator,field_engineer}.rs`: `armor_upgrade` only) and `crates/sim/tests/arsenal_research/armour.rs`. Keep out of those (no edits to those unit defs).

## Commit
One commit, `M10-J1: the Career Campus's research: its three one-offs, their effects, its panel, and a debug command to grant a technology`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No gate on the Riot Shield, and no change to any test that raises a shield (M10-J2). No new effect kinds. No AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the techs and their effects; the Campus;
- the debug command;
- the client;
- the tests (names), each with what it shows;
- goldens re-blessed and why;
- the checks (each, green or not).
