# Task M8a: stealth and detection in the sim (design change 0535)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a mechanic.** **Your budget is 80 tool calls, a hard limit.**

## The design
- `systems/mechanics/stealth_and_detection.md`, all of it (30 lines): hidden objects and detectors;
- `factions/colonists/units/observer.md > Stealth and detection`: the first unit that is always invisible and the first detector (it comes in a later phase; shape the mechanic for it);
- `core/vision.md > Visible` (sight is measured from the eye's centre to the object's edge; DetectionRadius is measured the same way);
- `systems/controls/command_behaviors.md > AttackingObject`, its rule 6, "Target lost from vision";
- **the change entry** `artifacts/designer/changes/0535-stealth-detection-observer.md`: its Implementation impact and the sim parts of its Verification.

## As built
- **The one rule:** `crates/sim/src/vision/hidden.rs` (93 lines; read it whole). `Hiding::of(object)` and `Hiding::of_kind` decide whom an object is hidden from: every player but its owner (an owned underground structure, a mine, a unit whose Domain is Underground, a fully lowered pop-up turret) or nobody (a neutral one, everything else). Its module doc lists **every reader**: `PlayerVision::object_box_state` (`vision.rs`), the behaviours' `orders::world::World::sees`, combat's targets (`combat::phases`, `TargetView::hiding`), the command gate, the records (`vision/memory`), the deaths (`SimEvent::Died::hiding`), and the client's `Sight` and its event filter (`crates/game`, `viewer_events`). Damage never asks: area damage hits hidden objects.
- **The vision step** (5f): `docs/architecture/vision.md` (grep `Hidden objects`, about line 97, and the step) and `docs/architecture/tick-pipeline.md`.
- There is no shared vision between players in the sim, so "anyone who shares that player's vision" has no case yet: build for the detector's owner.

## Goal
1. **The defs:** an object can be **always invisible** (hidden from every player but its owner, by its type) and can be a **detector** with a DetectionRadius in grid units. Two new fields with their `NONE` defaults, on the def where both units and structures can carry them (`ObjectDef`, unless the code argues for `UnitDef`: say why). Each new field: its design citation; a test of `structural_diff` for the structural one.
2. **The rule becomes per player:** an object is hidden from player P when its own rule hides it from P (as now, plus "always invisible") **and** no detector of P's reveals it. A detector of P's reveals a hidden enemy object while the object's edge is within the detector's DetectionRadius of its centre. Only a detector that exists in the world counts (not one carried, garrisoned, or under construction).
3. **Where it is computed:** once a tick, in the vision step, into a **derived** per-player set of revealed objects in `PlayerVision`. It is not saved or hashed: rebuilt on load (`vision::load`, or wherever `PlayerVision` is rebuilt), kept deterministic (sorted ids, no hash maps iterated), and checked by the vision invariants. With no detector in the game, the pass costs nothing (skip it).
4. **Every reader** of the rule asks the per-player answer, through the one hook: vision (`object_box_state`), the behaviours, combat's targets, the gate, the records, the deaths. The snapshots that carry a `Hiding` (`TargetView::hiding`, the behaviours' views, `SimEvent::Died::hiding`) carry whom it is revealed to as well, so that they answer as the object would: give `Hiding` the players it is revealed to (a small fixed set of player bits, not a heap type).
5. **Leaving the radius:** the object is hidden again from the next vision step. A unit attacking it loses it as a target lost from vision (the existing path: check that it triggers, and test it). No record of it is kept that would show it again once it hides (the records take none of a hidden object today: keep it so when it hides again).
6. **A revealed object** is then as any object the player would see: it is Visible where the player's vision shows its tiles. The Observer's DetectionRadius is shorter than its sight, so what it reveals is in its sight; don't make a reveal grant sight. Say in your report if you find a case where this matters (for example, a hidden object on high ground above the detector).
7. **The client** (`crates/game`): it must compile and its tests pass, and it must not show a hidden enemy object that isn't revealed. Drawing revealed enemies, own invisible units as outlines, and the deaths shown to the revealing player come in a later client phase: change the client only where it no longer compiles, and list what you left for that phase.

## Tests (sim, with `TestDef`: no new kind of the design yet)
- An always-invisible unit of player 2's is not Visible to player 1, can't be targeted by player 1's units (an Attack order is refused; idle scans ignore it), even inside their sight; area damage still hits it; its owner sees it.
- A detector of player 1's (a `TestDef` unit with a DetectionRadius) reveals, while within its radius, each kind of hidden object that exists: a Twister mine, a Syndicate expansion, a lowered Laser Turret and a burrowed Subterranean Transport, and the invisible unit: Visible to player 1 and attackable. Find how tests make each hidden (`grep -rln 'hidden_from' crates/sim/tests crates/sim/src`).
- The radius at its edge: an object whose edge is just inside is revealed, just outside is not.
- Leaving the radius: the object hides from the next step, and a unit of player 1's attacking it loses it and stops.
- A neutral hidden object stays hidden from nobody; a detector reveals nothing of its own owner's.
- Save and load mid-reveal: the same revealed set, the same hash.

## Behaviour, goldens, perf
- With no detector and no invisible object in a game, nothing changes: **no golden may move**, and none is re-blessed. A golden that moves is a bug: stop and report it.
- **Saves:** the new def fields serialize with the defs; the object state is unchanged.
- **Perf:** the vision step's cost stays as it is when no detector exists. The Director A/Bs `vision_perf`, `movement_perf` and `behaviours_perf` at the merge.

## Docs
`docs/architecture/vision.md`'s hidden objects paragraph, and `hidden.rs`'s module doc, kept to what the code does.

## Checks
- **While you work:** `cargo test --workspace --lib -- vision::` and the programs that hold the hidden objects' tests (find them with grep).
- **At the end, once each** (by about 60 of your calls):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**R1** rewrites every `AttackAttrs { … }` literal (in `crates/sim/src/defs/`, the combat tests and test helpers) to end with `..AttackAttrs::BASE`. Don't edit `AttackAttrs` literals or `defs/units/attack.rs`; if your tests need an attack, build it from an existing kind's def (`ObjectKind::X.def().clone()`).

## Commits
- **One commit:** `M8a: stealth and detection in the sim (0535)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the rule and its first test are green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Observer, the Null Chamber's detection (TBD in the design) or hidden attackers (TBD).
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the defs and where they live;
- the rule and the revealed set: where computed, how it reaches each reader;
- leaving the radius, and the records;
- the client: what changed, and what you left for its phase;
- the tests;
- the hash, the saves and the goldens;
- the checks; anything left.
