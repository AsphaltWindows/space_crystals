# Task GB3: Finish GB: the Tent's exit, the Bunker's garrison tests, the golden, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.**

GB and GB2 built the Field Engineer's Bunker and First Aid Tent, and both stopped at their budgets. The work builds now; what is left is below, and nothing else. Their briefs are for reference only:
- `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/gb-bunker-and-first-aid-tent.md`;
- `…/briefs/gb2-finish-bunker-and-tent.md`, whose correction stands: the Engineer builds inside the site, one per site.

## Start
- **Take their work:** your worktree is fresh from master, so `git reset --hard worktree-agent-aa565566db8a4419f`. That branch is master plus one squashed WIP commit, rebased by the Director with no conflict.
- **State:** `cargo build --workspace --all-targets` is clean. `crates/sim/tests/bunker/{main,building}.rs`, in `sim_gdo_colonists`, has 7 tests: 6 pass and 1 fails. Nothing else was run after GB2's changes.

## Goal, in this order
1. **The failing test:** `bunker::building::the_tents_engineer_comes_out_at_its_edge_on_the_side_it_came_from` (`building.rs:114`). The Engineer comes out on another side than the one it walked in from.
   - **GB2's guess, unchecked:** `complete_site`'s `AtEdge` arm (`sim/sites.rs`) passes `held.object.pos`, which may be the site's centre rather than where the Engineer stood as it went in, so `Wall::hug` starts from the wrong point.
   - Check it, and fix the code, or the test's geometry if the test is wrong. If the Engineer's spot as it went in isn't kept anywhere, keep it on its held entry.
2. **Run what GB2 never ran,** and fix what fails:
   - `construction/site.rs`'s `the_agent_and_the_recruit_build_their_own`;
   - the two new unit tests in `crates/sim/src/sim/tests/healing.rs`;
   - `crates/game/tests/commands/field_engineer_ui.rs`. Its `ButtonLook::Group` for a Build is GB2's guess.
3. **The Bunker's garrison tests,** in `crates/sim/tests/bunker/`, by `factions/gdo/structures/bunker.md`:
   - **The pattern:** `crates/sim/tests/garrison/*.rs`. The Bunker sits on the same 2x2 AAAB footprint at tile (12, 10), so those tests' `DOOR`, `LO` and `HI` carry over.
   - **Entering:** four Peacekeepers right-clicked onto it go in through door B; a fifth is refused, and so is a Syndicate Guard.
   - **The shield:** a shielded Peacekeeper lowers its shield as it enters (the normal toggle), then fires from inside, and comes out unshielded.
   - **Firing:** the occupants fire their own weapons, measured from the footprint, with no bonus range. A Rocketman's Target Lock isn't offered inside.
   - **Protection:** no enemy can target an occupant. The occupants count toward Unit Control while held. Killing the Bunker evacuates them over its footprint, alive.
   - **Eject All:** everyone comes out at once, through the door.
4. **The golden `gdo_bunker`:**
   - an Engineer builds a Bunker;
   - four Peacekeepers enter it, one shielded, which lowers its shield;
   - they fire at enemy infantry that walks into range;
   - the Bunker is destroyed, and the four come out alive.
   - Leave the Tent out: the tests cover it.
   - Bless it as m6-common's "Goldens" says, and raise the golden count to 46 in its three places. CB2 raises it too; the Director sets the final count at the merge.
5. **The generated client files:**
   - re-bless the panel snapshot: `SC_BLESS=1 cargo test -q -p space_crystals --lib every_kinds_panel_matches_the_snapshot`;
   - regenerate the controls doc: `UPDATE_DOCS=1 cargo test -q -p space_crystals --test game playtest_docs::controls`;
   - check with `git diff --stat` and a look at the diff that only the Field Engineer's, the Bunker's and the Tent's rows moved.
6. **The checks,** once each, at the end:
   - `cargo test -p sc_sim --lib`;
   - `cargo test -p sc_sim --test sim_gdo_colonists` and `--test sim_construction`;
   - `cargo test --workspace --test sim_golden`: only `gdo_bunker` is new, and none moves;
   - `cargo test -p sc_ai`: if a row moves, say which and why;
   - `cargo test -p space_crystals`;
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Amend** the WIP commit as you go, and at the end give it the final message, without the WIP mark: `GB: the Field Engineer builds the Bunker and the First Aid Tent`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have and keep the WIP mark.

## Running beside you
- **CB2** (finishing the Bastion): its client, its golden `cults_bastion`, the panel snapshot and the controls doc. Only the generated files and the golden count overlap with yours; the Director merges them.

## Don't
- **The rules GB built,** beyond what a failing test needs; say where you change them.
- **QA shots:** a later QA pass takes them.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going in the background when you report.

## Report
At most 7 lines:
- the Tent's exit: the cause and the fix;
- what else failed, and the fixes;
- the garrison tests, and any bug they found;
- the golden's final hash; the snapshot and the controls doc;
- the checks, and the `sc_ai` rows;
- anything left.
