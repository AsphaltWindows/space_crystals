# Task GB: The Field Engineer builds the Bunker and the First Aid Tent

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 75 tool calls, a hard limit.**

## Start
- **Take R9's work:** your worktree is fresh from master, so `git reset --hard 4bf37141`. That is master plus two commits still in the Director's merge gate:
  - `Fix: a debug spawn's checks see a surfacing unit's reserved spot`;
  - R9, one garrison holder.
- If the gate finds a failure in them, the Director fixes it and rebases your work at the merge.

## Why
- **The design:** read these as they stand:
  - `factions/gdo/structures/bunker.md`, all of it: its Garrison, its entry rule for a shielded Peacekeeper, its Placement and its Placeholder stats;
  - `factions/gdo/structures/first_aid_tent.md`, all of it;
  - `factions/gdo/units/field_engineer.md`: how it builds, and its W Construct menu;
  - `core/entities.md > Placement Validation > Worker-Built Structures`.
- **The plan:** `artifacts/director/m6-plan.md`: `#### GB: The Bunker and the First Aid Tent` (its Goal and Acceptance), and `### T99. The Field Engineer's buildings`.
  - **This brief wins where they differ.** The plan's D38 is superseded by the Bunker doc: a shielded Peacekeeper lowers its shield on entering (Q0164), then fires like any occupant. Its HealDef and `heal.rs` are done (R8 below).
- **The refactors before you:** R8's Built entry in `artifacts/director/plan.md` ("R8 …"), and R9's brief, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/r9-the-garrison-holder.md`, since R9 has no Built entry yet:
  - **R8:** a unit builds through `UnitDef::builds` and `shares_builds`, with no `WorkerDef`. The First Aid Tent's `heals` is live in its def: own and allied infantry, 3 GU, 2 HP/s. Its step, in `hp_restoration/healing.rs`, already heals only units on the map, and only once the structure is complete.
  - **R9:** a garrison is `ObjectDef::hold: Option<HoldDef { doors, fire, on_destroyed }>` (`defs/hold.rs`). Its handoff for you: the Bunker is a `hold` row with doors, fire and `EvacuateFootprint`; the shield-lowering on entry is your exception.

## Goal
1. **The Field Engineer builds:**
   - its `UnitDef::builds` is the Bunker and the First Aid Tent, with no `WorkerDef`, since it gathers nothing;
   - how it builds is `field_engineer.md`'s. If the doc doesn't say, use the plan's D37 placeholder: as a Recruit does, from outside the footprint, shared, so n Engineers build n times as fast. Mark it `Placeholder (…)`.
2. **The sites:** both on any Buildable ground, not limited to the GDO build area, by the Worker-Built Structures rules. A unit standing on the site holds the start back.
3. **The Bunker:**
   - its def's `hold`, by `bunker.md > Garrison`:
     - doors: the door on B, capacity 4, GDO infantry only;
     - fire: their own weapons, no bonus range, no abilities;
     - `on_destroyed`: `EvacuateFootprint`;
   - the occupants see with its SightRange, and keep counting toward Unit Control;
   - its placeholder stats and its cost;
   - **the entry rule:** a shielded Peacekeeper lowers its shield on entering (the normal toggle), fires from inside, and comes out unshielded.
4. **The First Aid Tent:** its site and cost from its doc. Its healing is live already: check that it heals once built, and not before.
5. **The client:**
   - the Field Engineer's W Construct menu goes live: Q the Bunker, W the First Aid Tent, Z back;
   - `templates/gdo/{bunker,first_aid_tent}.rs`: the Bunker's A Eject All, and X Cancel construction on both while being built;
   - take both off the `Planned` list (`command_ui/interface/templates/planned.rs`);
   - re-bless the panel snapshot and regenerate the controls doc (m6-common's "Goldens" and its client notes). Check that only these kinds' rows moved.
6. **The golden `gdo_bunker`:**
   - two Field Engineers build a Bunker;
   - Peacekeepers enter it, a shielded one lowering its shield;
   - they fire at an enemy;
   - the Bunker is destroyed, and they come out.
   - The golden count goes up by one in its three places.

## Tests
The plan's GB Acceptance, as this brief changes it:
- **Building:** two Engineers build a Bunker in half the time one takes. A Peacekeeper standing on the site holds the start back.
- **Entering:**
  - four Peacekeepers right-clicked onto it go in through the B door;
  - a fifth is refused, and so is a Syndicate Guard;
  - a shielded Peacekeeper lowers its shield as it enters, and fires from inside.
- **Firing:** the occupants fire their own weapons, measured from the Bunker's footprint, with no bonus. A Rocketman's Target Lock isn't offered inside.
- **Protection:** no enemy can target an occupant. Killing the Bunker evacuates them; they keep counting toward Unit Control throughout.
- **Eject All:** everyone comes out at once, through the door.
- **The Tent:**
  - an injured Peacekeeper at 2.9 GU heals 2 HP/s, and one at 3.1 GU doesn't;
  - two Tents still give 2 HP/s;
  - an allied infantry unit heals, and an enemy doesn't;
  - a Peacekeeper inside a Bunker doesn't;
  - a Tent under construction heals nobody.
  - R8's six tests cover part of this: reuse them, and add only what is missing.
- **Goldens:** only `gdo_bunker` is new, and none moves.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the construction, garrison and GDO tests (`grep -lE 'construction|garrison|gdo' crates/sim/tests/sim_*.rs`);
  - `cargo test --workspace --test sim_golden`, `cargo test -p sc_ai` and `cargo test -p space_crystals`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Hash tags
New state hashes only while present. A new tag takes the next above the highest in its namespace, as you find it in the code; name it in your report.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **S6b1** (attack speed, Metabolism and Inspire as percentages; Mirage), in the Director's gate on top of R9: `combat/attack_speed.rs`, `buffs.rs`, `orders/mirage.rs`, the client's Shift+F. Your branch doesn't hold it.
- **S6b2b** (the Tunnel's exit; the Shroud's edge): `sim/network/ejects.rs`, `sim/producers/park.rs`, an air separation test, `shroud_view.rs`.

## Don't
- **CB's parts:** the Bastion and the Chop Shop.
- **R8's and R9's rules:** use them. Change them only where the goal needs it, and say where.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the sim's part builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 8 lines:
- the Field Engineer's builds, and how it builds;
- the Bunker: its `hold`, the entry rule, and the evacuation;
- the Tent: what was missing;
- the client: the menu and the templates, and what moved in the snapshot;
- the golden's final hash, and the tags you used;
- placeholders for the Director to file as questions;
- a handoff for the QA pass: a scene and the shots it should take (the Construct menu, a Bunker firing, the Tent's radius).

Commit in your worktree: `GB: the Field Engineer builds the Bunker and the First Aid Tent`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
