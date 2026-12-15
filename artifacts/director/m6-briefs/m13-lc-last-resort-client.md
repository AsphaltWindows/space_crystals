# Task M13-Lc: Last Resort: the client, the docs, the checks (finishing M13-L)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Two earlier phases ran out of context by reading too much: don't. You have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit (already rebased on master), seed your build cache from theirs (idle, built at nearly this code), and build, in the background:
`git cherry-pick 8102b1a6e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a66232fa7bca2f502/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
The Grease Pit researches **Last Resort** (a one-off), which gives the Seeker and the Sparrow a **suicide charge**: **F** on their panels, greyed "Requires Last Resort" until researched, then a **left-click on an object** (never a location) sends every selected Seeker (or Sparrow) to charge it; on touching it each explodes in an area hit (the Seeker's Ground, the Sparrow's Air). The sim side is **done and tested** (commit `8102b1a6e`, now yours; `cargo test -p sc_sim --test sim_construction cults_research::last_resort`: nine tests passing; the goldens unmoved):
- **The order:** `OrderKind::SuicideCharge(ObjectId)` (`crates/sim/src/orders/registry.rs`; the approach in `crates/sim/src/orders/suicide_charge.rs`; the detonation in `crates/sim/src/sim/suicide_charge.rs`, `step_charges`; the rules in `crates/sim/src/suicide_charge.rs`).
- **The data:** `UnitDef::suicide_charge: Option<SuicideChargeDef>` on the Seeker and the Sparrow (`crates/sim/src/defs/units.rs`).
- **The tech:** `Tech::LastResort` (index 98), last in the Grease Pit's list, `tech_label` "LastR.".
- **Refusals** a button and a click must show: `RequiresTech(Tech::LastResort)`, `LacksAbility`, `CannotHit(target)` (a Seeker on an air unit, a Sparrow on a ground object), `NotAttackable(target)`, and the unknown-target ones.
- **Events:** the charger's `SimEvent::Died`, then `SimEvent::Blast { at, radius, attacker: Some(charger) }` in the same tick, then `Hit`s with the charger as attacker. No new event: the views that draw a mine's blast should draw it; check that they do.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/units/seeker.md > Last Resort (ability)` and `factions/cults/units/sparrow.md > Last Resort (ability)` (each with its panel line); `factions/cults/structures/grease_pit.md > Research` and its panel line (grep `Panel`); `systems/controls/hud.md > Indicator assignments` (grep `Last Resort` or `Suicide`). Nothing else.

## The map (in the client, `crates/game/src/command_ui/`)
- **The order's row:** `orders::ROWS` (`orders.rs`): every order kind needs one (`row` panics without; `tests::every_kind_has_one_row`), so the game crate's tests fail until it exists. Add it as the Attack order's: its indicator as `hud.md`'s Indicator assignments give Last Resort, or, if they don't name it, the Attack's (and say so in your report: a gap for the Designer); its pointer as the Attack's.
- **The button:** a unit panel's buttons come from its def's parts (`interface/templates/parts.rs`): add F from `UnitDef::suicide_charge`, a targeted order on an object (no location), as a targeted cast on a unit is (the Psion's Disable: `interface/tests/psion.rs`; the Shield Battery's Stasis Shield, greyed "Requires Stasis Shield" until researched: `interface/tests/shield_battery.rs`). Its greying comes from the sim's refusal and the reason texts in `feedback.rs` ("Requires {}" from a tech's name). A click on a location or an invalid object refuses with the reason; a valid click gives every selected unit of the kind the order (Shift queues it).
- **The Grease Pit's key:** the research part (`research` in `interface/templates/parts.rs`) gives each first level or one-off the next of Q, W, E, R in the list's order, so Last Resort shows on **E**: check it against the Grease Pit's panel line.
- **Tests** beside the Cults' panel tests (`interface/tests/cults.rs`, or a new `interface/tests/seeker.rs`): F greyed "Requires Last Resort" without the research and ready after it, on both units; a click on an enemy building gives three selected Seekers the order; a Sparrow's click on a ground object refused (`CannotHit`), on an enemy aircraft accepted; the Grease Pit's E. A game test beside the Cults' (`crates/game/tests/commands/`, grep `grease_pit\|GreasePit`) if one exists for its research.
- **Generated files:** regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); check with `git diff --stat` and a grep of the diff that only the Seeker's, the Sparrow's and the Grease Pit's lines moved. Never edit them by hand.

## Goal, in this order (amend the commit after each step)
1. The order's row; then `cargo test -p space_crystals --lib -- orders` green.
2. The button, the targeting, the refusals; the client tests.
3. The generated files.
4. **The computer player:** say whether it researches Last Resort or uses the order (`grep -rn -E 'LastResort|SuicideCharge' crates/ai/src`); don't change it.
5. **Docs:** `docs/architecture/` where orders, their client rows, area hits and the phases' order are described (`grep -rln -E 'step_mines|combat::area|OrderKind|orders::ROWS' docs/architecture`; `behaviours.md` among them). Cite design locations; never quote them.
6. **The commit:** amend it, its subject `M13-L: Last Resort: the Seeker's and the Sparrow's suicide charge` (without `WIP`), its message ending as it does.

## Checks, once each at the end
- your tests by name, and `cargo test -p sc_sim --test sim_construction cults_research::last_resort`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M14-H**, making the Colonists' Slinger HeavyInfantry and the Slinger and the Psion 36x36 (their defs, crushing tests, the Colonists' goldens); none of your files. If it moves the panels' snapshot or the playtest docs, each phase regenerates its own lines.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim's mechanics** (done and tested: change them only if a client test shows a sim fault, and say so), **Blight Payload**, **other units**, **the computer player**, **`artifacts/`** (the Director records the hash tag).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the row (its indicator, and whether `hud.md` names it); the button, the targeting and the refusals; the Grease Pit's E;
- the tests (names); the generated files (what moved);
- the computer player; the docs;
- the checks (each, green or not).
