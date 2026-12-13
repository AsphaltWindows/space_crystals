# Task MQ10a: research in the soak: the GDO side researches; counters; a tech-gate invariant

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aeb73ceefc6e9bdd4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 built the GDO's research:
- the **Arsenal**: three lines of three levels (Missile Weapons, Barrel Weapons, Field Armor), in `crates/sim/src/defs/gdo/research.rs`;
- the **Career Campus**: three one-offs (Shield Training, Mechanical Expertise, Improved Communications), in `defs/gdo/campus_research.rs`;
- **Advanced Mechanics**: two armour lines of three levels (Vehicle Plating on vehicles, Reinforced Structures on buildings), in `defs/gdo/mechanics_research.rs`;
- a **tech gate**: the Peacekeeper's Riot Shield needs Shield Training (`ModeToggleDef::gate`, checked in `sim/gate/orders.rs`'s `check_tech_gate`, refused with `Reject::RequiresTech`).

The soak (`crates/sim/tests/pairings/soak/`: `fight.rs` issues each side's random commands, `watch.rs` and the `Tally` count what happened) plays every faction pair. Its GDO side doesn't research yet. `TestSim` checks the invariants (`crates/sim/src/testing/invariants/`) after every tick in every test.

## The design (cite locations, never quote)
`core/tech_and_research.md` (Research > Shared Rules; Tech Gates); `factions/gdo/structures/arsenal.md > Research`; `factions/gdo/structures/career_campus.md > Research`; `factions/gdo/structures/advanced_mechanics.md > Research`; `factions/gdo/units/peacekeeper.md > Riot Shield`.

## Goal, in this order (amend after each)
1. **The soak's GDO side researches.**
   - Give it an Arsenal, a Career Campus and an Advanced Mechanics, powered, the way `fight.rs` gives it its other structures (a Supply Tower and an Industrial Powerplant too, for the higher levels).
   - Queue their technologies at random through the real commands (paid, Supplies included), and cancel some.
   - Its Peacekeepers press Raise and Lower at random, before and after Shield Training.
2. **Counters**, in the `Tally` as the others are:
   - technologies completed;
   - hits raised by a weapon line: a hit whose attacker's weapon follows a line its owner has a level in (`combat/upgrades.rs`);
   - hits on armour raised by a line (Field Armor, Vehicle Plating, Reinforced Structures);
   - presses refused by a tech gate (`Reject::RequiresTech`);
   - Raises accepted.

   The soak asserts each is above 0 over its run, as it does its other counters. Commit after this step.
3. **Invariants.**
   - `testing/invariants/research.rs` already checks the research invariant generically. Check that it covers the GDO's lines and one-offs; extend it only if it doesn't.
   - Add a **transition** invariant: a unit that enters a toggle's gated form between two ticks belongs to a player with the gate's technology (`ModeToggleDef::gate`, generic, not the shield by name; a neutral unit takes no presses).
   - A unit made in that form is not a transition. Tests that spawn a Shielded Peacekeeper without the tech must stay valid: run the whole suite to show they do.
   - A negative test for it in `crates/sim/tests/invariants_state.rs`, as the others there are.
4. **Docs:** in `docs/architecture/`, where the soak's counters and the invariants are listed. Cite design locations; never quote them.
5. **The checks**, below.

## Checks, once each at the end
The soak's own test by name; `cargo test --workspace --no-fail-fast` to the end (the seed sweep, `robustness::seed_sweep`, is in it); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-Kt** (tests only: `crates/sim/tests/mechanics_research/` and its lines in `tests/sim_gdo_colonists.rs`); **M10-J2t** (client tests) is being merged. Keep out of their files.

## Commit
One commit, `MQ10a: research in the soak: the GDO side researches, its counters, and a tech-gate invariant`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Code outside the soak and the invariants:** a bug the soak finds is reported, with its seed and the first tick, not fixed.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- how the GDO side researches and presses;
- the counters, with their values in one run;
- the invariants: what was covered already, what you added, and the negative test;
- anything the soak found (seed, tick);
- the checks (each, green or not).
