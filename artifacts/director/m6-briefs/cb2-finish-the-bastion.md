# Task CB2: Finish CB: the client, the golden `cults_bastion`, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

CB built the Bastion's sim part, green, and stopped at its budget with a WIP commit. Its client was written but never compiled, and its golden never run. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/cb-the-bastion.md`: its goal, tests and checks still stand. You finish it.

## Start
- **Take CB's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a60fbcdc58ed780ef`. That branch is master plus CB's one WIP commit, rebased by the Director with no conflict.

## What CB built
- **Green, in `sim_cults`:** twelve `bastion::` tests, which cover:
  - R9's Bastion behaviour: boarding from every side and on the move, each kind's weapon and range from the hull's edge, fire on the move, untargetable occupants, the sight, the evacuation where it stood;
  - crushing, and the directional armour;
  - the training: the Chop Shop's recipe (4 Recruits, 250 SC, 480 frames), refused without a Machine Shop (`Reject::Requires(MachineShop)`), and three Recruits not enough.
- **A fix in R9's code:** Eject All was refused for the Bastion, because only door holders counted. `check_holding` and `apply_holding` (`sim/holding.rs`) now accept a carrier whose def has `hold`, through `holds_aboard`. `Sim::unload` is now `pub(in crate::sim)`.
- **The client, never compiled:**
  - the Chop Shop's R, "Build Bastion";
  - the Bastion's panel, without Patrol (a new `PanelTemplate::without`), with F Eject All (`parts.rs::hold()`);
  - its look, the Hand of Heaven's tracked style, marked a placeholder of ours. That is right: the design gives no look.
  - the client test `r_builds_a_bastion_once_a_machine_shop_stands`.
- **The golden:** `tests/golden/cults_bastion.rs` is written and registered, but not run. There is no `cults_bastion.json` yet. The count is raised to 46 in its three places.

## Goal
1. **The client builds and passes:** `cargo test -p space_crystals --lib`, then `--test game`. Fix what fails.
2. **The golden `cults_bastion`,** by CB's brief's scene:
   - run it, and tune the scene until its checks pass. The likely knobs are the map's layout, the timings, and whether the enemy can bring the Bastion down in time. Don't loosen a check that tests the design: change the scene;
   - bless it, as m6-common's "Goldens" says;
   - keep the count at 46. GB2 adds a golden too, and the Director sets the final count at the merge.
3. **The generated files:** re-bless the panel snapshot, and regenerate the controls doc (m6-common's client notes). Check that only the Bastion's and the Chop Shop's rows moved.
4. **CB's last checks:**
   - `data::` (the X2 round-trip) and `defs/tests.rs`, for the new recipe;
   - a client test that R is greyed with "Requires a Machine Shop" until one stands. CB's new test may already have it: check.
5. **The checks:**
   - `cargo test -p sc_sim --lib`;
   - the test programs with the garrison, carrier, Chop Shop and Cults tests (`grep -lE 'garrison|carr|chop|cults' crates/sim/tests/sim_*.rs`);
   - `cargo test --workspace --test sim_golden`: no other golden may move;
   - `cargo test -p sc_ai`: if a row moves, say which and why;
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Amend** CB's commit, and give it the brief's message, without the WIP mark: `CB: the Bastion, the Cults' Garrison on treads (0485, 0486)`.
- Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- **Commit early:** once it is green, amend, and amend again as you go. If the budget message comes before then, commit as WIP anyway.

## Running beside you
- **GB2** (the Bunker and the First Aid Tent): the GDO's defs for those three, `sim/sites.rs`, a shield lowered on entering a firing building (`sim/network/entries.rs`, `sim/modes.rs`, `riot_shield.rs`, a check in `combat/occupants.rs`), the GDO's client templates, the panel snapshot, the controls doc and the golden `gdo_bunker`.
- **MQa** (M6's soak invariants), maybe: `testing/invariants/`, `tests/air_perf.rs`.

## Don't
- **The rules CB built,** beyond what a failing test needs; say where you change them.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 6 lines:
- the client: what failed, and the fixes;
- the golden: what you tuned, and its final hash;
- the snapshot and the controls doc;
- the checks, and the `sc_ai` rows;
- anything left.
