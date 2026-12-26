# Task DM1-I: the DragMovement planner, an investigation

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**This is an investigation: propose, don't build.** Hand back your report when every question below is answered, or when the Director asks you to stop.

## What this is
The design gives every DragMovement unit one shared planner (`systems/units.md > DragMovement`, and the HoverVehicle and HoverCraft bases; read them whole). Each tick the unit may, independently, thrust any way up to its OmniDirectionalAcceleration, thrust forwards up to its ForwardAcceleration, and turn either way up to its TurnRate. Its moves follow **the optimal path** over those controls, which may turn it round to brake with its forward thrust where that is fastest; plan once, re-plan on deviation. **Stop** and **Hold Position** make the **Lancer** brake by omnidirectional thrust and drag only, keeping its facing (`factions/colonists/units/lancer.md`; whether that rule extends to other DragMovement units is open in the design). The units are the Colonists' Lancer, Drone, Observer and Transporter, the GDO's Supply Chopper (the Skyhauler), the air HoverCraft that brake by drag alone (the Hornet and others), and any other unit whose `MovementAttrs` is `Drag`.

The build has a reactive model (`crates/sim/src/movement/drag.rs`, its module docs; `docs/movement.md > 6.7`): each tick it steers the velocity toward the step the shared path follower wants, and it brakes by omnidirectional thrust alone, never turning round. One ignored test names the gap (`crates/sim/src/orders/approach/tests.rs` ~839).

The Director needs an approach to choose, and to put to the user, before anyone builds it.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the DragMovement tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af4eda9de66a95af0/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/drag|hover|lancer|drone|momentum/)' > target/dm1i_base.txt 2>&1`

## Questions to answer
1. **What the build does today**, measured on 2 to 4 scenes of your own (scratch tests in your worktree, never committed): a Lancer and a Hornet each sent to a point behind them; a Lancer stopped at top speed; a Drone's trip on its mining strip. Give the time each takes and the path's shape.
2. **The approach you propose** for "the optimal path over the three controls", for every DragMovement unit. It must be:
   - **deterministic** by the float rules (`docs/movement.md > 7`);
   - **cheap enough**: say what a tick costs with 40 Drones mining at saturation and 20 Lancers moving, against the 32-ticks-a-second frame (`crates/sim/tests/perf*`, `crates/sim/tests/perf.rs` for the frame budget);
   - consistent with the shared path follower (lanes, steps round blockers, yielding, contact: `movement/follow.rs`, `movement/collide/`).
   Say how it plans (for example a closed-form choice per leg or corner: turn round and brake forwards against brake by omni thrust; a short horizon over a few control choices; precomputed manoeuvre tables per unit type), when it re-plans, and what "optimal" means in it.
3. **What changes for the player**, unit by unit: which moves get faster or take a different shape, and whether the Drone's mining trips change (the Colonists' income targets: `docs/economy_oracle.md`, `factions/colonists/economy.md`).
4. **The work**, split into tasks of one agent each, in order, with the files each touches, and the goldens and tests you expect to move.
5. **Design gaps** you find (anything the design leaves open that the planner must decide, beyond the Lancer's Stop rule), each with the options you see.

## Running beside you
Other agents work on master in their own worktrees: CH1 (the Supply Chopper's numbers, weighted cargo, landing and the free one at the cap), RM2 (the corner-first Drone's set-aside gathering tests), TP3 (turn costs in the tracked vehicles' route search). Builds run one at a time on this machine, so expect `lane.sh` to wait. Run only the tests you need.

## Don't
- **No commit.** Your scratch tests stay uncommitted in your worktree; mention their paths in your report.
- **Out of scope**: changing the build; the design, `artifacts/`, `art/`.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no commit, no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 45 lines: the measurements (1); the approach (2) with its cost; the player-visible changes (3); the task split (4); the design gaps (5).
