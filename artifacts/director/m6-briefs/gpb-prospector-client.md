# Task GPb: The Prospector's R in the client: Deploy into Outpost, with its placement ghost

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and the client half of "M6 in the ruleset's form (T101): your checklist" (the panel snapshot and the controls doc). Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.** This is a client phase (`crates/game`). The sim's part is built and merged: change nothing in `crates/sim`. QA screenshots are a later pass: take none.

## Why
- **The design:** read these as they stand:
  - `factions/gdo/units/prospector.md`, all of it;
  - `systems/controls/interface.md > AwaitingTarget[CommandType]`, its "Shift while placing" and "Exception, Drones";
  - `systems/controls/selection.md > SelectionGroup`, its "Groupable workers used up by a build";
  - `core/entities.md > Placement Validation > Worker-Built Structures` and `core/entities.md > Lingering build ghosts`.
- **The plan:** the Built entries "R7 …" and "GPa …" in `artifacts/director/plan.md`, with GPa's handoff.

## What's built
- **The sim** (R7, GPa):
  - the Prospector deploys at a site into the Outpost (`VehicleDeploy { into: Outpost, frames: 64, targeted: true }`), and the Factory's E trains it;
  - **the order** is `Command::Order { kind: OrderKind::VehicleDeployAt { into: ObjectKind::Outpost, origin }, queue }`, where `origin` is the footprint's top-left tile. It goes to **one unit**: `Sim::check_deploy_at` refuses it to more;
  - **the check**, for the ghost and the click: `Sim::vehicle_deploy_check(unit, into, origin, queued) -> Option<PlacementCheck>`, by what the player knows;
  - a pending deploy reserves its site, as a Build's does (`Sim::pending_builds`). A failure on arrival is `SimEvent::BuildFailed { kind: Outpost }`.
- **The client:**
  - **the placement** (`command_ui/interface/placing.rs`, `Builder`; `command_ui/systems/placing.rs`): the ghost under the cursor (`Placing::origin_under`, which centres the footprint on the cursor), tinted by its builder's check (`placement/ghost.rs > check_now`). Each builder's click sends its order.
  - **`Builder::Drones`** is your model: a Groupable worker used up by its build. With `deploy_recipient`, each click goes to one Drone, and Shift-placement goes on to the next Drone with no Deploy queued.
  - **The Prospector's panel** has no R yet: `templates/parts.rs > fn vehicle_deploy` skips a targeted row (GPa). Its order row is in `command_ui/orders.rs`: `VehicleDeployAt`, a placeholder (Q0214).

## Goal
1. **R, Deploy into Outpost,** on the Prospector's panel, in the deploy slot (`gdo::artillery_rig::DEPLOY_SLOT`):
   - pressed, it enters placement with the Outpost's footprint as the ghost, which follows the cursor;
   - give it a template of its own (`templates/gdo/prospector.rs`) if the parts don't fit: Q Move, X Stop, R Deploy into Outpost, as the doc's panel has them.
2. **The builder for it,** modelled on the Drones':
   - **the ghost's tint** comes from `Sim::vehicle_deploy_check` for the Prospector that the click would send;
   - **the click** sends `VehicleDeployAt { into, origin }` to that one Prospector.
   - **With several Prospectors** in the ActiveGroup, follow the Drones' rule: a plain click goes to the first in selection order; a Shift-click to the first with no deploy queued; and placement ends once every one has one.
     - The doc names only the Drones for this, so mark it `Placeholder (not in the design: a group of Prospectors)`. The Director files the question.
   - Invalid clicks, Back, and the lingering ghost follow the other builders' rules.
3. **The failure's feedback:** a `BuildFailed { kind: Outpost }` gets a build's usual feedback. Check it; build nothing new for it.
4. **The panel snapshot and the controls doc:**
   - re-bless the snapshot (`SC_BLESS=1`); only the Prospector's rows change;
   - regenerate the controls doc (m6-common's checklist).

## Tests
- **The panel:** R is live on the Prospector, and pressing it enters placement with the Outpost's 3×3 ghost.
- **The ghost:** green on known Buildable ground, red over a building and on unbuildable ground, by `vehicle_deploy_check`.
- **The click:**
  - it sends one `VehicleDeployAt` with the ghost's origin, to one Prospector;
  - with two selected, two Shift-clicks send one to each, and placement then ends;
  - a plain click ends placement.
- **Unchanged:** the Drones', the Agent's, the Recruits' and the constructors' placement tests, and the Artillery Rig's and the Laser Battery's R.
- **Checks:** `cargo test -p space_crystals`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Check `git log --oneline -10 master` at your start.
- **SAb** (the Specter's orders): the sim only.
- **ST2b** (the Transport's burrowing, its second phase), if it is running: the sim, and maybe the Transport's panel. The Director merges you in turn.

## Don't
- **The sim** (R7's and GPa's rules), and the other builders' behaviour.
- Don't edit anything under `artifacts/`.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- the panel's R, and the snapshot's changed rows;
- the builder: where it is, and how it picks the Prospector;
- the failure's feedback: as it was, or what you changed;
- placeholders for the Director to file as questions;
- **a handoff for the QA pass:** the scene and key presses for three shots: the ghost, green and red; a Prospector deploying; and the build area grown by the Outpost.

Commit in your worktree: `Prospector: R, Deploy into Outpost, with its placement ghost (the client)`.
