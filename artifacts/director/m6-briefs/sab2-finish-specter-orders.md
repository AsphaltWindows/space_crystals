# Task SAb2: Finish the Specter's Attack orders while unarmed, and its golden

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

SAb built 0272's rules for the Specter and stopped at its budget with a WIP commit: four tests failing and the golden not written. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/sab-specter-attack-orders.md`: its Goal and Tests still stand. You finish it.

## Start
- **Take SAb's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-ad909dd12ff908bb0`.
- That branch is SAb's WIP commit, rebased by the Director onto master, which now also has ST2a (the Transport's burrowing) and GPa (the Prospector and the Outpost). The rebase was clean.

## What SAb built
- **The Attack while unarmed:**
  - an unarmed Attack stands while the Specter flies home (`AttackOrder::home`);
  - its descent and its going in run through `Sim::step_entries`, which wipes the orders;
  - a destroyed target ends the Attack, on the removal path, and the queue runs.
- **The gate** (`check_attack`) takes an Attack from an unarmed aircraft that rearms in the network only while `Sim::network_base` is Some. With none, it keeps the refusal `OutOfAmmo` that every aircraft has. The doc's "ignores Attack orders" reads as that.
- **`Sim::step_unarmed`,** after `step_too_close`:
  - starts the flight home for an Attack (`rearm_for_attack`);
  - drops one with no Tunnel (`OrderDropped`);
  - sends an idle unarmed Specter home;
  - for an Attack Ground, gives an Enter in place of its orders.
- **`send_home`** keeps the queue behind an Attack (the bug fix), and after the bomb, with no Tunnel, drops the attack silently.
- **The tag:** the `AttackOrder` hash sub-tag 6, hashed only while `home` is Some.
- **Covered already:** R6's tests (`sim/aircraft/tests.rs`) cover waiting without a Vault, and the Vault's slots shared with Shadebringers.

## Goal
1. **The four failing tests** in `crates/sim/tests/air_doors/specter.rs`:
   - **(a) SAa's `out_of_ammo_it_lands_in_its_tier_3_tunnel…`** saw no descent ticks (`network::door_lift`). Since SAb, the flight home after a surviving target goes through `AttackOrder::home`.
     - Find out which it is: `door_lift` doesn't read that descent, or the descent doesn't happen. Fix the cause.
     - The rule is `factions/syndicate/units/specter.md > Placeholder stats`: 24 frames down at the door, during which it can be hit.
   - **(b) `ordered_to_attack_unarmed…`:** the gate gives `NotVisible`, because the Guard is out of sight after the bomb. Fix the test's setup, for example with a spotter that keeps the Guard in sight.
   - **(c) `unarmed_with_no_tier_3_tunnel…`:** no `OrderDropped` came, likely for the same reason. Check, and fix.
   - **(d) The kill test** now expects `[Move, Enter]`, a change SAb never ran. Run it.
2. **The golden `syndicate_specter`,** as SAb's brief's Goal 5 has it.
   - The target must die to the one 400 bomb: check its HP and armour, and pick a target that the bomb kills.
   - The count is 43 on master (GPa's `gdo_outpost`), so it becomes 44, in its three places (m6-common's "Goldens").
3. **Run the checks SAb didn't:**
   - the air and Syndicate test programs (`grep -lE 'air|syndicate' crates/sim/tests/sim_*.rs`), with the Hornet's, the Phantom's and the Prism's tests;
   - `cargo test -p sc_sim --lib`;
   - `cargo test --workspace --test sim_golden`;
   - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Squash** SAb's WIP and your fixes into one commit, with the message `Specter: its Attack orders while unarmed (0272); the golden syndicate_specter`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **SAc's parts:** the client.
- **R6's rules,** and the other aircraft's ammo rules. Change them only if a test of yours proves a bug, and say so.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 6 lines:
- the descent: its cause, and the fix;
- the four tests;
- the golden's final hash;
- what the checks found, and your fixes;
- anything left.
