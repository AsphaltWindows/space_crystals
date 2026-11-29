# Task MQc: `docs/playtest/m6.md`, M6's playtest guide

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes on the generated files. Its rules on reading, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.**

M6 adds the GDO's and the Syndicate's remaining buildings and units, and the Cults' Bastion, Pilgrim, Disciple and Inspire. Its playtest needs a guide, as M5's had (`docs/playtest/m5.md`): what is new and how to try it, what isn't in, and what is known.

## Why
- **The model:** `docs/playtest/m5.md`, its form and its tone:
  - "Starting a playtest";
  - "Not in M5";
  - a section per building or unit line, with what to try and what to expect;
  - "Known issues and accepted behaviour";
  - "Design questions from M5".
- **The index:** `docs/playtest/README.md`, with `controls.md` and `placeholders.md`, which are generated (each says how at its top).
- **What M6 built:** `artifacts/director/plan.md > ## Built`, the M6 entries, from M6's first slice to the last merge.
  - The design docs say how each thing plays: cite them, `path/file.md > Section`. Don't copy their text.
  - The walkthrough's scenes (`qa/walkthrough/m6/run.sh` and its lines) show how each line of play is set up in a QA run.
- **The latest changes,** each with its Built entry or its row in the plan's design change table:
  - **SM:** the Shadebringer's smoke is laid clear behind it while it drives, so it keeps its sight; parked, it is blind.
  - **DF:** an enemy's paths go round a deploying unit's site while it is seen.
  - **The Prospector's group deploy:** R, then a Shift-click per Prospector, one site each, in selection order.
  - **DS,** in the Director's gate, to be merged before you finish: a moving vehicle brakes to a complete stop before its deploy's frames start (`systems/mechanics/modes.md > Archetype: Deploy (an order)`). Its row is 0508 in the plan's design change table.
  - **Q0224,** open: a unit blocked by an obstacle it can't see, such as a structure in smoke, gives up its Move after its re-plans. It goes under the known issues.
- **What isn't in:** `artifacts/director/m6-plan.md > §A Scope`, "Not in M6", checked against the code and the Built entries. The Supply Chopper's transport was built after that list was written (GS2): it is in, and the guide says how to use it. Detection isn't.
- **What is known:** the plan's M6 QA items (`artifacts/director/plan.md > ## In progress`, M6's QA), the open questions (`artifacts/director/plan.md`, the questions table), and the Built entries' notes. Include the bugs still open and the placeholders the playtest should know of.

## Goal
1. **`docs/playtest/m6.md`,** in `m5.md`'s form:
   - **Starting a playtest:** the commands and options, by reference to `README.md` and `m5.md` where they are unchanged. Say what is new for M6, if anything.
   - **Not in M6.**
   - **A section per line of play,** grouped by faction:
     - the GDO: the Radar Station and its Scan, the Defense System and its Missile Turrets, the Drone Operator, the Factory with the Twister and its mines, the Artillery Rig, the Field Engineer, the Bunker and the First Aid Tent, the Outpost and the Prospector, the Airfield with the Hornet, the Dragonfly and the Raptor, the Supply Tower and the Supply Chopper (its Supplies and its transport);
     - the Syndicate: the Vehicle Assembly and the Assault Bike, the Laser Battery and its Relay, the Shadebringer, the Null Chamber and the Vault, the Forge, the Aerospace Assembly, the air doors and the Phantom, the Subterranean Transport, the Orbital Command and the Prism, the Specter;
     - the Cults: the Bastion, the Pilgrim and the Airstrip, the Disciple, the Prayer-mobile's Inspire.
     - Each section: its slices, how to get it (what to build first), its keys, what to try, what to expect, and its design doc.
   - **Known issues and accepted behaviour.**
   - **Design questions from M6**, the open ones.
2. **The generated lists:** regenerate `controls.md` and `placeholders.md` by the commands at their tops, and check they changed only by M6's additions since their last run.
3. **`README.md`:** link `m6.md` as the current guide, as it links `m5.md`.
- **Check every key and command you name** against `controls.md` and the panel templates (`crates/game/src/command_ui/interface/templates/`): a guide that names a wrong key is worse than none.
- **`controls.md` shows each panel in its first state only,** so a command shown only some of the time is missing from it: for example the Twister's and the Drone Operator's V Cancel Purchase, shown while a purchase is queued, and the Laser Battery's Stop Relaying. Find them in the templates (`Conditions::shows`), and name each in its section of `m6.md`, with when it shows.

## Checks
- If a generator's test fails, report it rather than fixing code.
- `cargo test -p space_crystals --test game playtest_docs`, the docs' own tests, if any check `m6.md`'s links.

## Commits
- One commit: `MQc: docs/playtest/m6.md, M6's playtest guide`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit when the first sections are written, and amend as you go. If the budget message comes before the end, amend what you have and list what is left.

## Running beside you
- **MQb6**, a QA pass: `qa/walkthrough/m6/` only. Its scenes may change while you read them.
- **The Director's gate on DS** (the deploy from rest).

## Don't
- **Code:** don't change it, except what the generators write.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the guide's sections, and any line of play you couldn't describe for lack of a Built entry or a test;
- the keys that you found in the code but not in a doc, or the other way round;
- what the generated lists changed;
- anything left.
