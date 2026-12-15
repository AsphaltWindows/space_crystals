# Task M13-Lb: Last Resort: build the earlier phase's sim code and test it (continuing M13-L)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase ran out of context by reading too much: don't. You have its map below; read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from the earlier phase's (idle, built at nearly this code), and build, in the background:
`git cherry-pick c67650e66 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a70ec9db78eae87c2/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -80`

## Why
The Grease Pit researches **Last Resort** (a one-off, 150 SC, 960 frames), which gives the Seeker and the Sparrow a **suicide charge** on an object: an order that replaces the unit's orders (Shift queues it), chases its target, and on touching it destroys the unit in an area hit centred on the target's point nearest the unit (the Seeker's a Ground hit, 300 over 64 su; the Sparrow's an Air hit, 300 over 48 su; friendly fire as every area hit). The Seeker charges ground objects, the Sparrow air units. If the target dies or leaves vision, the charger stops, idle, without a blast.

The earlier phase (M13-L, commit `c67650e66`, now yours) **wrote the sim side but never compiled it**:
- **The tech:** `Tech::LastResort` (index 98; `ALL` and the table 99; `TECHS`; the pinning test) in `crates/sim/src/defs/research.rs`; `LAST_RESORT` in `crates/sim/src/defs/cults/research.rs`; the Grease Pit's list and test (`crates/sim/src/defs/cults/structures/grease_pit.rs`); `tech_label`'s "LastR." (`crates/game/src/command_ui/interface/commands/table.rs`).
- **The data:** `UnitDef::suicide_charge: Option<SuicideChargeDef>` (gate, targets, damage, radius, blast domain) in `crates/sim/src/defs/units.rs`, its default in `defaults.rs`, re-exported at `defs.rs:69`; set on the Seeker and the Sparrow.
- **The order:** `OrderKind::SuicideCharge(target)` (hash tag 58, `by_knowledge`, `moves`) in `crates/sim/src/orders/registry.rs`, its test lists extended (`one_of_each`, `variant`, `VARIANTS = 42`). An order of its own rather than a gated cast, so that every selected unit takes it as an Attack does, and a lost target leaves the unit idle with no refusal.
- **The approach:** `crates/sim/src/orders/suicide_charge.rs` (`charge`): `MoveGoal::Object { reach: CONTACT_SU }`, re-sent whenever the move arrives; a remembered structure walked to; a target gone ends the order and halts the unit; a unit that can't move waits; `charging(o)` for the detonation step.
- **The rules:** `crates/sim/src/suicide_charge.rs`: `CONTACT_SU` (8 su, the melee contact gap: the touching tolerance), `def_of`, `reaches` (through `domain_allows`), `touches`, `blast` (a Projectile, as a mine's), two unit tests.
- **The gate and the detonation:** `crates/sim/src/sim/suicide_charge.rs`: `check_suicide_charge` (refusals `NotAttackable`, `LacksAbility`, `RequiresTech`, `CannotHit`; never the unit itself); `step_charges`, run right after `step_mines` (`crates/sim/src/sim/phase.rs`, about line 238): a charger touching its target, neither in stasis nor disabled, its target not in stasis, dies (`SimEvent::Died`) and is removed, its blast centred on `theirs.nearest_to(&mine)`.
- **The contact point:** `Shape::nearest_point` and `Shape::nearest_to` (`crates/sim/src/shape.rs`; two facing edges give the middle of their overlap), tested at the end of `crates/sim/src/shape/tests.rs`.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `systems/mechanics/suicide_charge.md > Rules` (11 lines: read only these); the Verification of `/home/iv/dev/space_crystals/artifacts/designer/changes/0645-last-resort.md`. Nothing else.

**A charger put in stasis:** the docs disagree (the Director's question to the Designer is open). Until it is answered, the charge is **dropped** with the unit's other orders, as `systems/mechanics/stasis.md` has it (`stasis::drops_orders`, unchanged), so the unit is idle after the stasis. A disabled charger keeps its charge (it waits), and a target in stasis makes the charger wait.

## Goal, in this order (amend the commit after each step)
1. **Build** the workspace and fix what the compiler finds. Likely: the path of `combat::Projectile`'s re-export, the arms a new `OrderKind` needs in `crates/sim/src/orders/tests.rs` (about line 328) and in the client's `orders::ROWS` (`crates/game/src/command_ui/orders.rs`), and wherever the gate dispatches an order's check (`check_suicide_charge` must be reached from the command gate: `grep -n 'OrderKind::Attack' crates/sim/src/sim/gate.rs`). In the client, add only what the compiler asks for (a row as the Attack order's, labelled for Last Resort); its button and targeting are the next phase's.
2. **Sim tests**, in a new file beside the Cults' research tests (`crates/sim/tests/cults_research/`, its `main.rs` naming the module), per the Verification:
   - without the research the order is refused (`RequiresTech`);
   - after it, three Seekers charging an enemy building each explode on touching its wall, each blast centred on the wall point it touched, an own unit next to the wall damaged too;
   - a Sparrow chasing a moving enemy aircraft explodes on contact, damaging air units only (a ground unit below untouched): if it circles instead of closing in, fix the chase and say how;
   - the target killed first: the chargers stop, idle, alive; the target leaving vision: likewise;
   - a Seeker can't take an air target, nor a Sparrow a ground one;
   - Shift queues a charge after a move;
   - a disabled charger waits and charges once released; a charger put in stasis loses its charge (the assumption above); a target in stasis: the charger waits beside it without exploding, then explodes once the stasis ends.
3. **Goldens** (`cargo test -p sc_sim --test sim_golden`): none may move (no computer player researches Last Resort); if one does, find why and report it.
4. **The sim's own tests:** `cargo test -p sc_sim --no-fail-fast` green.

## Running beside you
- **M14-E1b**, finishing the Colonists' Power Cells, Wideband Sensors and Stasis Shield's gate (`OnUnitDef::gate`, checked in `crates/sim/src/sim/cast_on.rs`); none of your files.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now), its subject kept as it is (`WIP M13-L: ...`): the next phase does the client, the docs and the checks. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The client's F button, targeting, the Grease Pit's key, its tests, the snapshot, the playtest docs, `docs/architecture`**: the next phase's.
- **Stasis's rule** (`stasis::drops_orders`), **Blight Payload**, **other units**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- what the build needed;
- the tests (names), each with what it shows, and any fix to the mechanics they forced (the chase above all);
- the goldens; `cargo test -p sc_sim`;
- a map for the client phase: the order's row in `orders::ROWS`, the refusal reasons a button must show, the events a view needs.
