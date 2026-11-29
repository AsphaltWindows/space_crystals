# Task SAc: The Specter's golden `syndicate_specter`, and its QA shots

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.**

This is SA's last phase. The Specter's rules are built (SAa and SAb merged; SAb2's commit, which finishes SAb, is in the Director's gate). You write its golden game, and then take its QA shots from that game.

## Start
- **Take SAb2's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a626cca2e4cf34459`. That branch is master plus SAb2's one commit, `Specter: its Attack orders while unarmed (0272)`.
- If the Director fixes that commit in the gate, he rebases your work onto it at the merge: you don't need to.

## Why
- **The design:** `factions/syndicate/units/specter.md`, all of it.
- **The plan:** the Built entries "SAa …" and "SAb …" in `artifacts/director/plan.md`, and the SA slice's Acceptance in `artifacts/director/m6-plan.md > §B > SA: The Specter`.

## What's built
- **The Specter** has a 24-tick fall on its bomb, one bomb, and re-arms in 160 ticks with a Vault inside the network. Unarmed, it flies home to the nearest own Tier 3 Tunnel, descends for 24 ticks through an air door, and comes out armed.
- **0272's rules:**
  - after a bomb that destroys its target, it runs its queued orders, unarmed, then flies home;
  - after a bomb that leaves its target alive, it flies home, ignoring the queue;
  - entering the Tunnel wipes its orders.
- **The client** draws it as a plain square with `SPR` on it (`crates/game/src/kinds/syndicate/specter.rs`), and draws a projectile in flight until it lands (`combat_effects`).

## Goal
1. **The golden `syndicate_specter`,** a game in `crates/sim/tests/golden/` beside the others. SAb2 planned it this way:
   - **The scene:** Syndicate player 1 with a Tunnel at Tier 3 (`SimConfig::DEBUG` for its SetTier), an Aerospace Assembly, a Vault, and a Specter. Player 2 has a target that one 400 bomb kills: a Peacekeeper, MaxHP 50, armour included.
   - **What happens:** at tick 2, an Attack on the target, then a Shift-queued Move. The bomb kills it, the Specter flies the Move, then flies home, descends through the air door, re-arms, and is ejected armed.
   - **What it checks:** the tick of the kill, the Move run, the descent's 24 ticks, the re-arming's 160, and the final hash.
   - **SAb2's plan, unchecked:** P1's Tunnel at tile (12,10), set to Tier 3; the Aerospace Assembly at (8,14); the Vault at (16,11); the Specter spawned near them. Check each site is valid before you rely on it.
   - **The golden count** goes from 43 to 44 on your branch, in its three places (m6-common's "Goldens"). ST2b's golden `syndicate_burrow` may merge first: the Director fixes the count at the merge.
2. **The QA shots,** from your golden's replay, into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6sac/`:
   - `specter_bomb.png`: the bomb mid-fall, between release and landing;
   - `specter_door.png`: the Specter over the air door, descending;
   - `specter_rearmed.png`: the Specter out again, selected, so that its panel and info show it armed.
   - **How:**
     - read `docs/architecture/qa-mode.md > QA mode` only. A run is `cargo run --release -q -- --replay <golden.json> --fast [--input-script <s>] --screenshot <tick>:<path>`.
     - Selecting works in a replay. Keys that give commands don't: the command input doesn't run during a playback.
     - `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6qa1/mine_sel.json` is a worked input script with a click that selects.
     - Look at each shot yourself with the Read tool, and retake any that doesn't show what it should.
   - If the bomb or the descent can't be seen (no look for them), say so: the Director files the look as a question. Don't build a look.

## Tests
- **The golden** passes, and no other golden moves: `cargo test --workspace --test sim_golden`.
- **`cargo test -p space_crystals --test replay`:** its count.
- **Checks:** `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- **The Specter's rules,** and any other unit's.
- **The client's code:** you only take shots of it.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the golden passes, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- the golden's scene, its key ticks, and its final hash;
- the three shots and what each shows;
- anything that looked wrong in the game: a bug for the Director;
- looks that are missing, for the Director to file as questions.

Commit in your worktree: `Specter: the golden syndicate_specter`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
