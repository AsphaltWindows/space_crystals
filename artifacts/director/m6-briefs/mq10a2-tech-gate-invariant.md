# Task MQ10a2: an invariant for tech-gated forms (T2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Invariant phases fill their context fast.** The map below is what an earlier phase found: start from it, and read only the lines each edit needs.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a73b83e695bb251d4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
- **The gate:** the Peacekeeper's Riot Shield needs Shield Training. `ModeToggleDef::gate` is `Some(Tech::ShieldTraining)` on `PEACEKEEPER_RIOT_SHIELD`, and the gate refuses a raise without it (`sim/gate/orders.rs`' `check_tech_gate`, `Reject::RequiresTech`).
- **The invariants:** `TestSim` checks them (`crates/sim/src/testing/invariants/`) after every tick in every test. None checks the tech gate, so a unit entering its gated form by some path other than a checked press would go unseen.

## The design (cite locations, never quote)
`core/tech_and_research.md > Tech Gates`; `factions/gdo/units/peacekeeper.md > Riot Shield`.

## The map (line numbers on master, approximate)
- `testing/invariants/research.rs` (T1) checks research generically, over `Tech::def` and `ResearchDef::offers`. It covers the GDO's lines and one-offs already: leave it.
- An invariant that compares two ticks is a struct with `of(sim)` and `check(sim)`, as `testing/invariants/disables.rs`' `Disables` is. `Invariants` holds them (`testing/invariants.rs` lines 168-196; `new` at 234; the chain in `rules` at 315). The lists at lines 120 and 290, and the module doc, name every invariant.
- A kind's toggle is `toggle::def_of_kind(kind)`, a `ModeToggleDef` with its `forms` and its `gate`. A raise changes the unit's kind at the press (`Ability::RiotShield`'s doc, `command.rs` line 154). Read `check_tech_gate` to see which change of form the gate guards.
- Negative tests are in `crates/sim/tests/invariants_state.rs`. Copy `research_out_of_its_rules_breaks_t1` (line 289): it uses `broken_alone`, `edited` and a player's techs in the JSON (`player(json)["techs"]`). The technology's JSON name is `"ShieldTraining"`.

## Goal, in this order (amend after each)
1. **T2**, in its own module (`testing/invariants/gates.rs`), generic over `ModeToggleDef::gate` and never naming the shield. An object present at both ticks whose kind changed into the form a gate guards belongs, at the second tick, to a player who has the gate's technology.
   - An object new at the second tick makes no transition: a Shielded Peacekeeper spawned without the technology stays valid.
   - A neutral object fails it, since it takes no presses.
2. **Its negative tests** in `invariants_state.rs`, built on a small game of their own:
   - a GDO player and a Peacekeeper, the technology granted (`DebugCommand::CompleteResearch`), then a Raise: unedited, nothing breaks;
   - the player's techs emptied, or the unit made neutral: "T2";
   - a Shielded Peacekeeper spawned without the technology: nothing breaks.
3. **The whole suite**, since every test runs the invariants. If one fails T2, find why:
   - a test pressing R without the technology would show a gap in the gate: report it;
   - a debug path that sets the form directly is a legitimate path: report it, naming it, rather than weakening the rule.
4. **Docs:** in `docs/architecture/sim-scenarios-and-tests-setup.md`, where the invariants are listed (grep `invariant`). Cite design locations; never quote them.

## Checks, once each at the end
- the negative tests by name;
- `cargo test --workspace --no-fail-fast` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**MQ10a1** (research in the soak): `crates/sim/tests/pairings/`, `crates/sim/src/testing/build_order.rs`, and `docs/architecture/sim-scenarios-and-tests-systems.md`. **M10-Kt** (tests of Advanced Mechanics' research, `crates/sim/tests/mechanics_research/`) is being merged. Keep out of their files.

## Commit
One commit, `MQ10a2: T2, an invariant for tech-gated forms, and its negative tests`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Code outside the invariants and their tests:** a bug T2 finds is reported (the test, the tick), not fixed.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- T2: its rule, and what it skips;
- the negative tests (names), each with what it shows;
- anything T2 found;
- the checks (each, green or not).
