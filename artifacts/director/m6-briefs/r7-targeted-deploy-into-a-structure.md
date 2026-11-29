# Task R7: Deploy's targeted form, and a deploy into a structure

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist", "Goldens" and "X1's and X2's shapes". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 90 tool calls, a hard limit.** This is a mechanic phase, sim only: **GP** composes the Prospector and the Outpost from it after you, with their rows, the client and the golden.

## Why
- **The design:** read these as they stand:
  - `systems/mechanics/modes.md > Archetype: Deploy`: its parameters, permanent and targeted, and what carries over;
  - `core/entities.md > Placement Validation > Worker-Built Structures` and `> Lingering build ghosts`;
  - `systems/mechanics/construction.md > Archetype: Builders outside`, its Start: the site is checked when the builder arrives;
  - `factions/gdo/units/prospector.md` and `factions/gdo/structures/outpost.md`, for what GP will compose (not to build).
- **The open question** `artifacts/director/questions/Q0211-targeted-deploy-footprint-during-the-switch.md`: build its option 1, marked `Placeholder (Q0211)`.
- **The audit:** `artifacts/director/x4-mechanics-audit.md > 2. The mechanics docs against the code > Unit Modes: Deploy`, and its §5 candidate "The Deploy archetype".
- **The plan:** `artifacts/director/m6-plan.md > §B > GP`, its Code and Acceptance: what GP will check on top of you.

## What's built
- **The deploy in place** (GA; the Artillery Rig, the Laser Battery, the Transport):
  - `UnitDef::vehicle_deploy: Option<VehicleDeploy { into, frames }>` (`defs/units.rs`), and `vehicle_deploy.rs` with `orders/vehicle_deploy.rs`;
  - `OrderKind::VehicleDeploy { into }` (tag 21): the unit stands, can't be cancelled, and holds the orders given meanwhile (R3a's one predicate for orders held during a process). At completion `change_kind` (`sim/kinds.rs`) makes it the pair's other type.
- **The Drone's Deploy into a Beacon** (`deploy.rs`, `OrderKind::Deploy { origin }`, tag 8):
  - the gate judges the site by what the player knows (`placement.rs`, `Mode::Known`);
  - the walk;
  - the check on arrival by the truth, the Drone itself left out (`Method::WorkerBuilt`); a failure stops the worker and it idles;
  - its pending site reserves the ground against its owner's further placements (`Sim::pending_builds`, `check_reserving`).

  It is not this archetype (`modes.md > Not these archetypes`): keep its rules, and reuse its parts.
- **`change_kind(id, kind, placement)`** already turns a unit into a structure: the Drone into a Beacon.
- **A footprint that blocks only at times:** the Laser Turret's, read by `paths.rs` (`blocking_footprint(..).filter(|_| popup::blocks(o))`), with `sim/popups.rs` telling the paths when it changes. Reuse that route for the site while it deploys.
- **Test defs:** `defs/test_defs.rs` (`TestDef`). R4's `crates/sim/src/stock/tests.rs` is an example.

## Goal
1. **Targeted, as a parameter** of `VehicleDeploy`. The shape is yours: a flag, or the kind of site it takes.
   - The deploy in place is unchanged, and keeps its bytes in the hash.
2. **The targeted order** names a site: the structure's footprint origin, as the Drone's Deploy does. The client centres the ghost on the pointer, which is GP's.
   - It is queueable with Shift, as any Deploy.
   - **The gate** judges the site by what the player knows, as for a worker-built structure.
   - **A pending deploy reserves its site** against its owner's further placements, as a pending worker build does (`pending_builds`).
   - **The unit drives to the site.** On arrival it checks the site by the truth: Buildable, flat, and no ground unit of any player on the footprint but itself.
   - **On failure** the order is cancelled, and the unit stops and idles, with the feedback event a worker's failed build gives.
   - **On success** the deploy starts where it stands: the type's frames, standing, can't be cancelled, and the orders given meanwhile are held, as in place.
3. **While it deploys, the footprint blocks** other units (Q0211 option 1), from the deploy's start. Nothing can step onto it, so the structure never appears over a unit.
4. **Into a structure:** at completion `change_kind` makes it the structure, its footprint on the site.
   - The damage taken carries over unchanged: the structure starts at its MaxHP minus the unit's damage (`prospector.md`).
   - The unit's Unit Control is counted until completion, and then freed.
   - The structure counts as a building from its first tick (defeat, power).
   - **Permanent:** the structure has no deploy row back, so nothing to build, but test that it takes no Undeploy.
5. **Held orders at completion:** each is tried against the structure, which can carry out none, so each is dropped with the usual feedback. The model's rule is built already: test it here.
6. **Hash tags:** new state hashes only while present. If you need a new tag, take the next above the highest in its namespace: `Object` 42, `OrderKind` 49, `Behaviour` 37 (R6 holds 40, 47 and 35, and SCa 41, 48 and 36, both running now). Name what you used.

## Tests
Unit tests in the sim crate. A `TestDef` gives the Prospector a targeted deploy into the Outpost, and the Outpost the numbers it needs (3×3, MaxHP 600). GP makes them live, so give their real defs nothing here.
- **The deploy:** the unit drives to the site, deploys after its frames, and becomes the structure on the site. HP 200/300 becomes 500/600.
- **The check on arrival:**
  - a Peacekeeper on the footprint makes it fail: the unit stops and idles, with the feedback;
  - the deployer itself never counts;
  - a site that isn't Buildable, or isn't flat, fails.
- **The gate by knowledge:** a site remembered clear but blocked now is accepted, then fails on arrival.
- **The reservation:** a second placement of its owner over a pending site is refused.
- **While it deploys:**
  - Stop doesn't interrupt it;
  - a Move given meanwhile is held, then dropped at completion with the feedback;
  - a unit sent across the footprint goes around it.
- **Shift:** Move, then a Shift-queued Deploy: it moves first.
- **Unit Control** and **defeat**, as in Goal 4.
- **Unchanged:** the Rig's deploy and undeploy, the Laser Battery's and the Transport's, and the Drone's Deploy into a Beacon. Their tests pass as they are.
- **The ruleset:** `structural_diff` tests for the new structural fields.
- **Goldens:** none moves (`cargo test --workspace --test sim_golden`).
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs that hold the deploy tests (`grep -lE 'deploy' crates/sim/tests/sim_*.rs`);
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **R6** (aircraft rearming in the network): `aircraft.rs`, `network/services.rs`, `orders/enter.rs`, the landing code.
- **SCa** (smoke blocks sight): `vision/`, `patches/`, the Shadebringer's def.
- **OD** (one constructor for `Object`): every full `Object` literal. If it has merged before you start (`git log --oneline -8 master`, "Object: one constructor"), new `Object` state goes in the constructor only. If you add an `Object` field, say so in your report.
- **GMb** (the mines' client): the client.

## Don't
- **GP's entity:** the Prospector's and the Outpost's live rows, the Factory's E recipe, the client, and the golden `gdo_outpost`.
- **Rules that stay:** the Drone's Deploy (it is immediate and cancellable), `transform.rs`'s rules, and the deploy in place's behaviour.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 8 lines:
- the shape: the def's field and the order;
- how the walk, the check on arrival and the reservation reuse the Drone's Deploy;
- the footprint's blocking while it deploys;
- the tags you used;
- placeholders for the Director to file as questions;
- **a handoff for GP:** what its rows set, and what the client sends.

Commit in your worktree: `Deploy: the targeted form, and a deploy into a structure`.
