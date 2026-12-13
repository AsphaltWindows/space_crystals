# Task M10-F: tech gates on abilities (a mechanic): a toggle that works only once its owner has a technology

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` beyond its core sections, the Director's `plan.md` or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a745a2406fe4d0883/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research (design changes 0594 to 0598). Technologies are general (`crates/sim/src/defs/research.rs`: `Tech`, `TechDef`, `Player::techs`), and the Arsenal researches its lines. Change entry 0595 adds **Shield Training** at the Career Campus: until a player has it, the Peacekeeper's **Raise Shield** is greyed "Requires Shield Training" and a press does nothing but the unavailable feedback.

This phase builds the **mechanism**: a tech gate on a toggle, checked at each press, shown greyed on the panel. The data (the Career Campus, Shield Training, the gate on the Peacekeeper's shield, and every shield test and golden that then needs the tech) comes in M10-J1. Here no def gets a gate, so nothing changes in play. The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head (the Director's amendments override the body), then section 2.3.6 and decisions T9 and T13.

## The design (cite locations, never quote)
- `core/tech_and_research.md > Tech Gates`: what a gate is; a gated ability greyed, naming the tech, as unmet prerequisites are.
- `factions/gdo/units/peacekeeper.md > Riot Shield` (its Tech gate mark) and `factions/gdo/structures/career_campus.md > Research > Shield Training`. The only gate in the design today.
- Change entry 0595 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0595-shield-training.md`): Implementation impact (checked at each press; research is permanent) and Verification.

## The code today
- The Riot Shield is a toggle: `ToggleDef` (`crates/sim/src/defs/units/tanks.rs`, about line 161), `ToggleCommand::PerForm` (`defs/units.rs`, about line 80), `crate::toggle` and `crate::riot_shield`.
- A press goes through `Sim::check_ability` (`crates/sim/src/sim/gate/orders.rs`, about line 583), with `Ability::RiotShield { .. }`. Find every other path that raises a shield (grep `RiotShield`, `toggle::`): each must meet the gate.
- `Reject::RequiresTech(Tech)` exists (`sim/gate/reject.rs`, about line 219). The client shows it with `feedback::requires_tech_text(tech)` ("Requires <name>", `crates/game/src/command_ui/feedback.rs`, about line 536), today for a research's previous level.
- The client's panel conditions: `crates/game/src/command_ui/interface/conditions.rs` (how a key is greyed with its reason, as an unmet prerequisite is).
- The ruleset is the process's: tests don't install rulesets except in `crates/sim/tests/rules.rs` (serialized by its `one_at_a_time`). Don't add test-only `Tech` variants: they would shift the saved discriminants.

## Goal, in this order (amend after each)
1. **The data:** `ToggleDef` gains `gate: Option<Tech>` (name yours), `None` on every def. A gate covers the press toward the toggle's gated form (for the shield: Raise); the press back (Lower) stays free, so a unit that holds the form without its owner having the tech (a hand-edited save, a unit changing hands) can always leave it.
2. **The check:** at each press, `Reject::RequiresTech(tech)` when the pressing player doesn't have the gate's tech. It holds no state, so a tech completed later lets the next press through, and existing units follow at once. A neutral unit takes no presses.
3. **The client:** the gated key is greyed with `requires_tech_text(tech)` while the player lacks the tech, and a press shows the unavailable feedback with that text. Reuse the prerequisite's path; no new strings.
4. **Checks** (`ruleset/check.rs`): refuse a gate naming a tech that no structure offers.
5. **Tests** with a test gate (an existing tech as the gate): install a ruleset with a gate on the Peacekeeper's toggle in `crates/sim/tests/rules.rs`, or unit-test the gate on a def literal, whichever reaches the press path. Each shows one thing:
   - a gated press is refused with `RequiresTech`, and changes nothing;
   - the same press goes through once the player has the tech, for a unit made before the tech;
   - the press back is free without the tech;
   - an ungated toggle is unchanged;
   - the check refuses a gate no structure offers;
   - the client: the gated key greyed with "Requires …", if a client test can reach a gate without installing a ruleset in the client's test binary (else say so; M10-J3 tests it with the real data).
6. **Docs:** `docs/architecture/` where toggles and the command gate are described, and the Tech Gates part of the research docs if any. Cite design locations; never quote them.

## Behaviour: none changes
No def has a gate, so no golden moves: `cargo test --workspace --test sim_golden`, all passing **without re-blessing**. If one moves, stop and report its name and the first tick it differs.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-D2** (finishing sight and leash): `defs/research.rs` (`Effect`), the effects lookup (renamed from `work_speed.rs` to `tech_effects.rs`) and its callers (`sim/sites.rs`, `sim/repairs.rs`, `sim/drones.rs`, `stock.rs`), `vision/`, `vision.rs`, `sim/load.rs`, `tether.rs`, `testing/invariants/tethers.rs`, the client's `command_ui/indicators/leash.rs`, `ruleset/check.rs`' `tech_bounds`. Keep out of those.

## Commit
One commit, `M10-F: tech gates on abilities: a toggle that works only once its owner has a technology`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No Career Campus, no Shield Training, no gate on any real def (M10-J1); no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the shape: the data, where the press is checked, every path that raises a gated form;
- the client;
- the tests (names);
- what M10-J1 and J3 must test with real data;
- the checks (each, green or not).
