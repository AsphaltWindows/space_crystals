# Task GB2: Finish GB: green, the Bunker's and the Tent's tests, the golden `gdo_bunker`

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 55 tool calls, a hard limit.**

GB built most of the sim's part and stopped at its budget with a WIP commit that doesn't build. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/gb-bunker-and-first-aid-tent.md`. Its goal, tests and checks still stand, except where this brief corrects them. You finish it.

## Start
- **Take GB's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a65a9b19bd846df47`. That branch is master plus GB's one WIP commit, rebased by the Director with no conflict. Master already holds R9, its Fix and S6b1.

## The correction: how the Field Engineer builds
GB's brief was wrong here, and GB rightly followed the doc. `factions/gdo/units/field_engineer.md > Building` says the Engineer builds as an Agent builds a Tunnel: it goes inside the site, one Engineer per site, with no help. It is Groupable false. So:
- **Void:** the plan's D37 placeholder (shared, from outside), and GB's brief's test "two Engineers build a Bunker in half the time".
- **Tests instead,** by that section's five points:
  - a second Engineer can't join a site (`Reject::SeveralConstructors`);
  - the cost is paid when the order is given, and refunded in full if the order ends before construction starts;
  - while it builds, the Engineer is inside, untargetable and unseen, and the site starts at 10% HP;
  - **completed:**
    - from the Bunker, the Engineer comes out through its door B, and doesn't stay in it as an occupant;
    - from the Tent, it comes out at its edge, on the side it walked in from;
    - then it idles;
  - **site destroyed:** the Engineer survives at the footprint's centre, and the cost is lost;
  - **cancelled:** the Engineer comes out at the centre, with 75% back, rounded down (75 of the Bunker's 100, 56 of the Tent's 75).
- **Citations:**
  - the Tent's "the side it walked in from" is the designer's own placeholder: cite that point, as "a designer placeholder", rather than a mark of ours;
  - how far out it lands, and where if that side is blocked, are ours: keep GB's `Placeholder (…)` there.
- **The client's wording:** the doc's commands are "Build Bunker" and "Set up First Aid Tent" (`> Abilities`): the hints follow them.

## What GB built
- **The Engineer:**
  - `builds: [Bunker, FirstAidTent]`, `shares_builds: false`, no `WorkerDef`, on the Agent's held-builder path (`Builder::Held`);
  - `PLANNED_RECIPES` is empty, and both kinds are LIVE in `defs/gdo/tests.rs`;
  - two new `BuilderGoes` variants, handled in `sim/sites.rs::complete_site`:
    - `ThroughDoor`, the Bunker's: the Engineer becomes an occupant with `leaving = Some(tick)`, so the holding step lets it out through door B;
    - `AtEdge`, the Tent's: `Sim::come_out_at_edge`, through `placement::Wall::hug`.
- **The Bunker:**
  - its `hold`: door B (`AtOnce(B)`), capacity 4, the GDO's infantry kinds (a test checks the list against every GDO infantry kind), its fire with no stand-in and no bonus, `EvacuateFootprint`;
  - `BUNKER_SITE`: 100 SC, 320 frames, start HP 0.1.
- **The entry rule:**
  - `Sim::lower_shield_to_fire` (`sim/network/entries.rs`) applies the normal toggle when a unit enters a building whose occupants fire;
  - `step_modes` steps the shields of units held in buildings (`riot_shield::step_one`);
  - `combat/occupants.rs` fires only if `riot_shield::allows_attack`.
- **The Tent:** its site, `FIRST_AID_TENT_SITE` (75 SC, 240 frames, 0.1, `AtEdge`).
- **The client:**
  - the Construct menu is live (`PanelCommand::Build`);
  - `templates/gdo/{bunker,first_aid_tent}.rs`: the Bunker's A Eject All, and X Cancel from the site panel;
  - both kinds are off `Planned`.

## Goal
1. **Green:**
   - `crates/game/tests/commands/field_engineer_ui.rs:150-151` doesn't build: `Available` isn't in scope. Use the button-state variant that is, as that file uses `Unavailable`. Drop the unused `Planned` import if it warns.
   - Re-run `construction/site.rs`'s `the_agent_and_the_recruit_build_their_own`: GB changed it for the Engineer and never re-ran it.
2. **The tests:**
   - the correction's, above;
   - GB's brief's Entering, Firing, Protection and Eject All;
   - the Tent's: reuse R8's six in `sim/tests/healing.rs`, and add only what is missing.
   - Check two things GB didn't: a Rocketman's Target Lock isn't offered inside, and the occupants count toward Unit Control while held.
3. **The golden `gdo_bunker`,** by the correction:
   - one Field Engineer builds a Bunker, and another sets up a Tent;
   - Peacekeepers enter the Bunker, a shielded one lowering its shield;
   - they fire at an enemy;
   - the Bunker is destroyed, and they come out.
   - The golden count goes up by one, to 46, in its three places.
4. **The client:** re-bless the panel snapshot, and regenerate the controls doc (m6-common's "Goldens" and its client notes). Check that only the Field Engineer's, the Bunker's and the Tent's rows moved.
5. **The checks:** GB's brief's list. Run `cargo test -p sc_ai`: if a row moves, say which and why.

## Commits
- **Squash** GB's WIP and your work into one commit: `GB: the Field Engineer builds the Bunker and the First Aid Tent`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- **Commit early:** once it is green, commit, and amend as you go. If the budget message comes before then, commit as WIP anyway.

## Running beside you
- **CB** (the Bastion): `defs/cults/units/bastion.rs`, the Chop Shop's recipe, the Bastion's tests, the Cults' client templates, the panel snapshot and the controls doc. It may touch R9's holding and occupant-fire code: if you both change one function, say so.
- **S6b2,** in the Director's gate: the Tunnel's exit, `sim/producers/park.rs`, `shroud_view.rs`.

## Don't
- **CB's parts,** and R8's and R9's rules beyond what the goal needs; say where you change them.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
GB's brief's form, at most 8 lines, plus what GB2 fixed to make it green.
