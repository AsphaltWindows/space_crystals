# Task SU: an unarmed Specter's Attack Ground, and its eject with no Vault (design change 0510)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

Design change 0510 (`artifacts/designer/changes/0510-unarmed-specter-attack-ground-and-ejection.md`, answering Q0216) changes two of the Specter's rules while it is unarmed.

## Why
- **The design:** `factions/syndicate/units/specter.md > Attack`: its bullets "Out of ammo", "Ejected unarmed while there is no Vault" and "Attack orders and ammo".
- **As built (SAb, R6):**
  - **The gate** (`crates/sim/src/sim/gate/orders.rs`):
    - an Attack takes an unarmed aircraft that can rearm in its network, which flies home first (the `rearms` filter, about line 128);
    - an Attack Ground goes through `armed_among`, which refuses an unarmed aircraft with `Reject::OutOfAmmo`.
  - **`Sim::step_unarmed`** (`crates/sim/src/sim/aircraft.rs`): an unarmed aircraft's Attack, and an idle unarmed one's flight home. The module docs of `crates/sim/src/aircraft.rs` describe the rules.
  - **The Tunnel's Eject**, which puts a unit out, an aircraft through the air doors: find it from the network's code.
  - **The client** (`crates/game/src/command_ui/interface/conditions.rs`, `Conditions::attacks` and `unavailable`) greys the Attack for aircraft with no ammo, giving the gate's `OutOfAmmo` as the reason.
  - **The tests:** `crates/sim/src/sim/aircraft/tests.rs` and `crates/sim/tests/air_doors/specter.rs`.

## Goal
1. **Attack Ground while unarmed is treated as an Attack:**
   - **With an own Tier 3 Tunnel in its network:** it takes the Attack's path. The Specter takes the order and flies home to re-arm first, and entering the network wipes its orders, as for the Attack.
   - **With no Tier 3 Tunnel:** it does what an unarmed Attack does in that case. Read the doc's rule for the Attack (the bullet "With no Tier 3 Tunnel"), check what the code does with such an Attack (refused at the gate, or taken and dropped at its turn), and make Attack Ground the same. Say which it is: the Director may ask the Designer about it.
   - **Other aircraft** keep the unarmed refusal unless their docs say otherwise: check the docs of the other aircraft that run out of ammo.
   - **The client:** check whether an unarmed Specter that can re-arm gets its A live, for an Attack and for an Attack Ground, now that the gate takes both. If not, bring the condition in line with the gate, with a client test.
2. **Ejected unarmed while its network has no Vault:** it stays out, circling where it came out (the Glider's idle), until a Vault exists or it is given orders.
   - Once a Vault completes in its network, it flies home by itself.
   - Given orders, it carries them out. Say what it does once they are done, by the doc's rules.
   - **Unchanged:** after it drops its bomb, it still flies home even with no Vault.
   - **The hash:** if this needs state on the Specter, the state is hashed. Take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.
3. **Tests,** by 0510's Verification:
   - an unarmed Specter given Attack Ground flies to a Tier 3 Tunnel and enters it, its orders wiped;
   - with no Vault, an unarmed Specter that is ejected circles outside;
   - once a Vault is built, that Specter flies home to re-arm;
   - after a bomb with no Vault, it still flies home: pin it if no test does.
- **Code marks:** remove any `Placeholder (Q0216)` mark (`grep -rn Q0216 crates`).

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the aircraft and Specter tests (`grep -lE 'air_doors|aircraft' crates/sim/tests/sim_*.rs`), and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: if the golden `syndicate_specter` moves, say why, and re-bless it only if the change explains it;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- if you change the client: `cargo test -p space_crystals --test game` for its module;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `SU: an unarmed Specter's Attack Ground and its eject with no Vault (0510)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **MQb7**, a QA pass: `qa/walkthrough/m6/` only. Its s9 scene has a Specter's bombing run.

## Don't
- **As built:** the Out of ammo rule after a bomb, and the re-arm in the Vault's queue.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the Attack Ground's path with and without a Tier 3 Tunnel, and what the Attack does in the second case;
- the eject rule, and what the Specter does after the orders it is given;
- the client;
- the tests;
- the hash tag, and the goldens and `sc_ai` rows that moved, and why;
- anything left.
