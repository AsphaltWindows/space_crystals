# Task CB: The Bastion, the Cults' Garrison on treads

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.**

## Why
- **The design:** read these as they stand:
  - `factions/cults/units/bastion.md`, all of it;
  - `systems/mechanics/garrisoning.md > Garrison vehicle`;
  - `factions/cults/structures/chop_shop.md`: its R, and how it makes a unit from Recruits;
  - `core/tech_and_research.md > Unit Prerequisites`.
- **The design changes:** `artifacts/designer/changes/0485-*.md` and `0486-*.md`, above all their Verification sections.
- **What R9 built,** in its Built entry in `artifacts/director/plan.md` ("R9 …"):
  - one garrison holder: `ObjectDef::hold: Option<HoldDef { doors, fire, on_destroyed }>` (`defs/hold.rs`);
  - the Garrison vehicle's evacuation, `EvacuateWhereStood` (`sim/holding/evacuation.rs`, `Sim::stood_spot`);
  - the Bastion's def (`defs/cults/units/bastion.rs`), with its `hold`, from the doc's placeholder stats. It isn't trainable yet, has no scenario tests, and its client kind is a placeholder.
- **Built mechanics to reuse:** the Hand of Heaven's tracked movement, crushing and directional armour; the Prayer-mobile's Chop Shop recipe (`defs/cults/structures/chop_shop.rs`, 2 Recruits); the unit prerequisites.

## Goal
1. **R9's tests on the Bastion,** with the debug spawn:
   - infantry board it from any side, and while it drives;
   - its occupants fire while it moves, measured from its edge, each with the weapon the doc gives: a Recruit fires the Militant's attack; Militants and Gunners get +1 grid unit; Disciples and illusions don't fire;
   - its occupants can't be targeted;
   - Eject All brings them out around it;
   - destroyed, they come out alive where it stood;
   - the occupants see with its sight.
   - Fix what they find in R9's code, and say where.
2. **The rest of its def,** from the doc: tracked movement, crushing, and directional armour, as the Hand of Heaven has them. Check what R9's def has already, and add only what is missing. Tests:
   - it crushes enemy infantry it drives over;
   - hits on its front do less damage than hits on its rear.
3. **Training:**
   - the Chop Shop's R makes it from 4 Recruits, at the doc's cost and time, as the Prayer-mobile is made from 2;
   - it requires a Machine Shop (0486): until the player owns one, R is greyed with "Requires a Machine Shop", by the usual unit-prerequisite rules.
4. **The client:**
   - the Chop Shop's R button;
   - the Bastion's panel, by its doc: Q Move, W Reverse, E Hold Position, X Stop, and F Eject All, sending what the Garrison's A: Eject All sends;
   - right-click: own eligible infantry right-clicking it Enter;
   - its look: the doc's, if it gives one. If not, use the placeholder style of the other vehicles, and mark it `Placeholder (…)`;
   - re-bless the panel snapshot and regenerate the controls doc (m6-common's "Goldens" and its client notes). Check that only the Bastion's and the Chop Shop's rows moved.
5. **The golden `cults_bastion`:**
   - a Chop Shop trains a Bastion from 4 Recruits, the player owning a Machine Shop;
   - 2 Militants, a Gunner and a Recruit board it;
   - it drives at enemy infantry, its occupants firing on the move, and crushes one;
   - it is destroyed, and all four come out alive.
   - The golden count goes up by one in its three places.

## Tests
- **0485's and 0486's Verification,** as tests, and Goal 1's and 2's above.
- **Training:**
  - R takes 4 Recruits; with 3, it can't start;
  - without a Machine Shop, R is refused and the client greys it with the reason; with one, the Bastion can be queued.
- **Unchanged:** every garrison, occupant-fire, evacuation and carrier test.
- **Goldens:** only `cults_bastion` is new, and none moves.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the garrison, carrier, Chop Shop and Cults tests (`grep -lE 'garrison|carr|chop|cults' crates/sim/tests/sim_*.rs`);
  - `cargo test --workspace --test sim_golden`, `cargo test -p sc_ai` and `cargo test -p space_crystals`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Hash tags
New state hashes only while present. A new tag takes the next above the highest in its namespace, as you find it in the code; name it in your report.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **GB2** (finishing GB: the Field Engineer builds the Bunker and the First Aid Tent):
  - the GDO's defs for those three, and the Bunker's `hold`;
  - a shield lowered on entering a building whose occupants fire: `sim/network/entries.rs`, `sim/modes.rs`, `riot_shield.rs`, and a check in `combat/occupants.rs`;
  - `sim/sites.rs`;
  - the GDO's client templates, the panel snapshot and the controls doc;
  - the golden `gdo_bunker`, which also raises the golden count. Raise it by one yourself, and the Director sets the final count at the merge.
  - If you both change one function, say so.
- **S6b2,** in the Director's gate: the Tunnel's exit, `sim/producers/park.rs`, `shroud_view.rs`.

## Don't
- **GB's parts:** the Bunker, the First Aid Tent and the Field Engineer.
- **R9's rules:** use them. Change them only where a test needs it, and say where.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the sim's part builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 8 lines:
- R9's tests: what they found, and the fixes;
- the def: what was missing; the crushing and the armour;
- training and the prerequisite;
- the client: the panel, the look, and what moved in the snapshot;
- the golden's final hash, and the tags you used;
- placeholders for the Director to file as questions;
- a handoff for the QA pass: a scene and the shots it should take (the Chop Shop's greyed R, the Bastion firing on the move, its evacuation).

Commit in your worktree: `CB: the Bastion, the Cults' Garrison on treads (0485, 0486)`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
