# Task RL: the Relay's pointer and its "End Relay" label (design change 0516)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

Design change 0516 (`artifacts/designer/changes/0516-relay-keys-label-pointer.md`, answering Q0209) settles the Laser Battery's Relay controls:
1. **The keys, as built:** C Relay and V Stop Relaying.
2. **The label:** Stop Relaying's button reads "End Relay". The hint keeps the full name.
3. **The indicator, as built:** an Object indicator around the target Prism, green as an Enter's.
4. **The pointer:** over a highlighted Prism during AwaitingTarget[Relay], the pointer is its own type, Relay, in place of the Move pointer. Its look is a placeholder until the art pass: a small beam or link mark.

## Why
- **The design:**
  - `factions/syndicate/units/laser_battery.md > While relaying` and `> Placeholder stats`;
  - `systems/controls/hud.md > PointerDisplayType > Types` (its Relay row) and `> CommandIndicators > Indicator assignments`.
- **As built:**
  - **the label:** `crates/game/src/command_ui/interface/commands/table.rs` (`C::StopRelaying`, "Halt", marked Placeholder (Q0209 point 2));
  - **the keys:** `crates/game/src/command_ui/interface/templates/parts.rs` (marked Placeholder (Q0209 point 1));
  - **the indicator and the Move pointer:** `crates/game/src/command_ui/orders.rs` (a relay to a Prism, marked Placeholder);
  - **the pointers:** `crates/game/src/command_ui/resolution/pointer.rs` (`PointerDisplayType`), and their drawing in `crates/game/src/command_ui/cursor.rs`. Their tests are in `crates/game/src/command_ui/resolution/tests/`.

## Goal
1. **The label** "End Relay"; the hint keeps "Stop Relaying". Remove the Q0209 marks on the keys and the label: they are the design's now.
2. **The Relay pointer:** a `PointerDisplayType::Relay`, shown over a highlighted Prism (one the Battery can relay to) during AwaitingTarget[Relay], where the Move pointer shows now. Elsewhere during AwaitingTarget[Relay], what is built stays.
   - **Its look:** a small beam or link mark, drawn the way the other pointers are drawn. Mark the look as a placeholder the way the other pointers' looks are marked (the art direction).
3. **The indicator:** the green Object indicator stays as built. Remove the Placeholder mark in `orders.rs` on the pointer.
4. **Tests:**
   - over a highlighted Prism during AwaitingTarget[Relay], the pointer is Relay; elsewhere it is unchanged (the resolution tests show how);
   - the panel of a deployed Battery that is relaying shows V "End Relay" (the panel tests show how).

## Checks
- **The client:** `cargo test -p space_crystals --lib` filtered to what you touch, and the `game` target's tests of the panel or the pointer if you touch any (`cargo test -p space_crystals --test game <module path>`);
- **the docs' test:** `cargo test -p space_crystals --test game playtest_docs`. `docs/playtest/controls.md` is generated from the panels. If the test fails because the label changed, regenerate it with the command at its top and include it in your commit;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- The first build in a fresh worktree is slow: one foreground command at a time, with a timeout of at least 30 minutes.

## Commits
- **One commit:** `RL: the Relay's pointer and its End Relay label (0516)`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **MQc3**, the playtest guide `docs/playtest/m6.md`. Don't touch it.
- **The Director's gate** on SD: `crates/game/src/command_ui/feedback.rs`, `interface/conditions/modes.rs` and `interface/tests/airfield.rs`. Keep out of them.

## Don't
- **As built:** the keys, the indicator, and the Relay's rules in the sim.
- Don't edit anything under `artifacts/`, or `docs/playtest/m6.md`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- the label and the marks;
- the pointer: where it shows, and its look;
- the tests;
- the checks;
- anything left.
