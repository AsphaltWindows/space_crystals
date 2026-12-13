# Task M10-J2: Shield Training gates the Riot Shield; the research panels' X reads "Cancel Upgrade"

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4b090042b176dadd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
- **Tech gates on mode toggles exist** (M10-F): `ModeToggleDef::gate: Option<Tech>` (`crates/sim/src/defs/units.rs`). `toggle::gate` gates only a press toward the toggle's second form (Raise). `check_tech_gate` in `sim/gate/orders.rs` refuses a press with `Reject::RequiresTech(tech)` when the presser lacks the tech. The client greys the key through its refusal probe, reading "Requires <tech>", with no client code of its own. Every def's gate is `None` today.
- **The Career Campus researches Shield Training** (M10-J1), with no effect yet.
- **`DebugCommand::CompleteResearch { player, tech }`** completes a technology for a player, and the `TestSim` helper `grant_at(tick, player, tech)` sends it.

This phase turns the gate on: a Peacekeeper raises its Riot Shield only once its owner has Shield Training. That changes behaviour, so every test, golden and replay that raises a shield on the built-in rules must first grant the tech.

## The design (cite locations, never quote)
- `factions/gdo/units/peacekeeper.md > Riot Shield` (its Tech gate);
- `factions/gdo/structures/career_campus.md > Research > Shield Training` and `> Panel`;
- `factions/gdo/structures/arsenal.md > Panel`;
- `core/tech_and_research.md > Tech Gates`, and its Shared Rules 6 (the standard X: Cancel Upgrade slot);
- change entry 0595 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0595-shield-training.md`): its Verification.

## Goal, in this order (amend after each)
1. **The gate.**
   - `gate: Some(Tech::ShieldTraining)` on `PEACEKEEPER_RIOT_SHIELD` (`defs/gdo/units/peacekeeper.rs`).
   - Make sure the Shielded form's def has the same toggle, inherited through `..PEACEKEEPER_DEF`.
   - Build.
2. **Fix what it breaks.**
   - Run `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .*FAILED|panicked at|test result: FAILED' | head -60` once, in the background.
   - Fix each failing test that presses Raise on the built-in rules by granting Shield Training to the pressing player before the press:
     - sim tests: `grant_at`;
     - client tests: the debug command, sent through that test binary's own `debug(...)` helper (`crates/game/tests/hud.rs`, `client/main.rs` and `fog_memory/main.rs` have one each);
     - goldens and replays: the debug command in their command list, at or before the first press.
   - Keep every test's press and asserts. Never remove the gate or a press, or change what a test asserts, to make it pass.
   - Goldens expected to move: `golden_riot_shield` (`tests/golden/main.rs`) and the Bunker's (`tests/golden/bunker.rs`). Re-bless each alone, once its own asserts hold (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`), and name each in the commit's body. Any other golden that moves: stop and report its name and the first tick it differs.
   - **Commit.**
3. **Tests with the real data**, in a new `crates/sim/tests/riot_shield/shield_training.rs` (one `mod` line in its `main.rs`). Each shows one thing:
   - in a new game, a Peacekeeper's Raise is refused with `RequiresTech(ShieldTraining)` and changes nothing;
   - once Shield Training is researched at a Career Campus (the real research, not the debug grant; give the GDO side power and resources), a Peacekeeper made before it raises its shield, and one made after it too;
   - a Peacekeeper made Shielded, without the tech, lowers its shield: the press back is free.
4. **The client.**
   - A client test with the real data: in a new game, a Peacekeeper's R is greyed, reading "Requires Shield Training", and a press shows the unavailable feedback; after the grant, R works.
   - The research panels' X reads **Cancel Upgrade**, as its full name: the Temple's, the Arsenal's and the Career Campus's. It stays the same command (`PanelCommand::CancelProduction`), renamed in each template the way `templates/gdo/defense_system.rs` names its own (`names: &[...]`), with the short label unchanged. Cite `core/tech_and_research.md`'s Shared Rules 6.
   - Re-bless the panel snapshot (`SC_BLESS=1 cargo test --workspace --lib -- snapshot::`), with only those three blocks changed.
   - Extend a client test to check the name.
5. **Docs:** in `docs/architecture/`, where the Riot Shield's toggle and the research structures are described: the gate, and Shield Training's effect. Regenerate any generated doc that a test says is stale (`docs/playtest/`), as the failing test says (`UPDATE_DOCS=1 …`). Cite design locations; never quote them.
6. **The checks**, below.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-J1t** may start beside you (tests only: `crates/sim/tests/campus_research/` and its line in `tests/sim_gdo_colonists.rs`), and **M10-H1t** is being merged (`crates/sim/tests/arsenal_research/weapon_lines.rs`). Keep out of their files.

## Commit
One commit, `M10-J2: Shield Training gates the Riot Shield; the research panels' X reads Cancel Upgrade`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope:**
  - no other gate;
  - no change to the gate's mechanism (M10-F's), beyond a bug you show with a test (report it);
  - no AI work: the computer players never press the shield, so just keep `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the gate;
- the tests fixed, by file, and how each grants the tech;
- goldens re-blessed and why;
- the new tests (names), each with what it shows;
- the client;
- the checks (each, green or not).
