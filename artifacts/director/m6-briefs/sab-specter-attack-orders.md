# Task SAb: The Specter's Attack orders while unarmed (0272), and the golden `syndicate_specter`

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.**

This is the second of SA's three phases. **SAc**, after you, does the client (the Specter's look) and the QA shots.

## Why
- **The design:** read these as they stand:
  - `factions/syndicate/units/specter.md`, all of it, above all `> Attack orders and ammo` and its Out of ammo rule;
  - `systems/mechanics/aircraft_landing.md > Rearming archetypes > Network base`.
- **The plan:** `artifacts/director/m6-plan.md > §B > SA: The Specter`: its Acceptance's "After a bomb" and "Unarmed". This brief wins where they differ.
- **SAa's and R6's Built entries** in `artifacts/director/plan.md` ("SAa …", "R6 …"), with SAa's handoff for you.

## What's built
- **The Specter** (SAa) is live:
  - its bomb has a fixed 24-tick fall (`AttackAttrs::fall_ticks`, `combat::flight_of`);
  - ammo 1, rearming in the network (`Rearm::Network { service: Vault }`, 160 ticks);
  - `air_door_ticks` 24;
  - the Aerospace Assembly's W trains it.
- **Going home** (R6): `Sim::send_home` gives an aircraft whose ammo rearms in the network an `Enter` into `Sim::network_base`: its nearest own Tunnel that lets it in by its air doors. With none, it circles. The Vault's queue rearms it.
- **Where 0272's rules hook in** (SAa's handoff):
  - the gate, for an Attack ordered while unarmed with no `Sim::network_base`;
  - the Attack's start, where an unarmed unit gets `send_home`'s Enter first;
  - after the bomb, in phase 5e where `emptied` is set. **Today `send_home` replaces every order there, so after a bomb that destroys its target the queue is lost.** That is the bug this phase fixes.
  - A unit that has entered the network can't be ejected until its transit delay has passed.

## Goal
Build `> Attack orders and ammo` as the doc has it. Hold to its words: here is how the Director reads them.
1. **Ordered to attack while unarmed,** with an own Tier 3 Tunnel: it flies to the nearest one to re-arm.
2. **On entering the Tunnel its orders are wiped:** the Attack and everything queued after it are dropped. It stays inside once re-armed; re-arming never resumes the attack.
3. **After it bombs:**
   - **The target is destroyed:** the Attack is done, and it goes on to its next queued order, unarmed. With nothing queued it is idle, and an idle unarmed Specter flies home (Out of ammo).
   - **The target survives:** the Attack still stands, and since it is unarmed that means re-arming. It ignores the orders queued after the Attack and flies home, where entering wipes them.
   - The doc's example is the test: an Attack, then a Shift-queued Move.
4. **With no own Tier 3 Tunnel,** an unarmed Specter ignores Attack orders. The Attack is dropped with the usual feedback (`OrderDropped`), and it goes on to its next queued order. With nothing queued it circles.
   - An Attack given then is taken as any order is, replacing or queued, and dropped when it would start.
   - If the gate already refuses it, and that refusal is a convention other aircraft follow, keep it and say so in your report.
5. **The golden `syndicate_specter`:** an Assembly with a Vault and a Tier 3 Tunnel. A Specter bombs a target that dies, flies a Shift-queued Move, then flies home, lands through the air door, re-arms and comes back out armed. The golden count goes up by one in its three places (m6-common's "Goldens"). GPa adds `gdo_outpost` and may merge first: count from master as you find it.
6. **Hash tags:** new state hashes only while present. If you need a tag, take `Object` 46, `OrderKind` 53 or `Behaviour` 41 (the phases running hold the ones below), and name it.

## Tests
- **The example:** Attack, then a Shift-queued Move:
  - the bomb kills: it flies the Move unarmed, then home;
  - the target survives: it never flies the Move, flies home, and stays inside, its orders gone.
- **Unarmed, with a Tunnel:** an Attack sends it home, and entering wipes the Attack and the queue.
- **Unarmed, with no Tier 3 Tunnel:** an Attack is dropped with its feedback. A Move queued after it runs; with nothing queued it circles.
- **Re-arming never resumes the attack.**
- **The Vault:** without one it waits inside; with one it re-arms in 160 ticks. It shares the Vault's two slots with Shadebringers, if R6's tests don't already cover that (say which).
- **Unchanged:** the Hornet's assigned-base rules, and the Phantom's and the Prism's network entry.
- **Goldens:** only `syndicate_specter` is new, and none moves.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the air and Syndicate tests (`grep -lE 'air|syndicate' crates/sim/tests/sim_*.rs`);
  - `cargo test --workspace --test sim_golden`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **ST2a** (the Transport's burrowing), if it hasn't merged: `vision/hidden.rs`, `defs/units/bases.rs`, the Transport's defs.
- **GPa and GPb** (the Prospector and the Outpost): the GDO defs and the client's placement.
- **A QA pass** that takes screenshots only.

## Don't
- **SAc's parts:** the client.
- **R6's rules,** the network's services and the door approach: use them. Change them only if a test of yours proves a bug, and say so.
- **The other aircraft's ammo rules** (the Hornet's).
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- where each rule hooks in;
- the tests, and what they found;
- the golden's final hash;
- the tags you used;
- placeholders for the Director to file as questions;
- **a handoff for SAc:** what the client must show (the bomb's fall, a Specter at a door), and the scene for the QA shots.

Commit in your worktree: `Specter: its Attack orders while unarmed (0272); the golden syndicate_specter`.
