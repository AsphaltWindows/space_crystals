# Task CF1: Two client fixes, a placeholder mark, and four QA screenshots

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "QA screenshots". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.** This is a client phase (`crates/game`): change nothing in `crates/sim`.

## Goal
1. **The passenger pips' precedence bug** (`crates/game/src/combat_effects.rs`, `passenger_pips`):
   - **The bug:** `shown` reads `carried == 0 && !fogged || owner`, which Rust groups as `(carried == 0 && !fogged) || owner`. So a Chopper's owner sees empty passenger pips beside its Supplies pips while it carries Supplies, against the function's own comment.
   - **The fix:** `carried == 0 && (!fogged || owner)`.
   - **The test:** a client test that a Chopper carrying Supplies shows no passenger pips to its owner, and that an empty Chopper shows its passenger pips to its owner. Put it with the nearest existing tests of `combat_effects`, or make the function testable if it isn't.
2. **The Relay's pointer** (`crates/game/src/command_ui/resolution/pointer.rs`, `awaiting_display`). SRb built the Relay's target pick: Relay on a deployed Laser Battery rings every Prism the selected Batteries can reach (`sc_sim::Sim::relay_targets`), and a click outside that set is refused (`relay_reach` in `command_ui/resolution.rs`, called from `give_targeted` in `command_ui/systems.rs`). The pointer doesn't know the set:
   - **Today:** while Relay awaits its target, the pointer shows Move over any friendly object.
   - **The fix:** over a Prism in the set it shows Move, as now (a placeholder: Q0209 point 3). Over anything else it shows Inactive (`systems/controls/hud.md > PointerDisplayType > Types`: an invalid target for the current context). Take the set from the same `relay_targets` call the click uses, never a copy of the rule.
   - **The test:** in `command_ui/interface/tests/relay.rs`, the pointer over a reachable Prism and over an unreachable one.
3. **The placeholder mark:** Stop Relaying's button label "Halt" (`command_ui/interface/commands/table.rs`) gets the mark `Placeholder (Q0209 point 2)`. In the same way, mark C and V in `templates/parts.rs` `(Q0209 point 1)` and the Relay's row in `command_ui/orders.rs` `(Q0209 point 3)`, replacing their "not in the design" wording.
4. **QA screenshots,** into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6cf1/`. Build them on your fixed client. The QA mode is documented in `docs/architecture/qa-mode.md > QA mode`. `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6cpqa/sel.json` is a worked input script: a middle-drag that pans the camera, then left clicks that select. Each shot:
   - `relay_highlights.png`: the golden `crates/sim/tests/golden/syndicate_relay.json` replayed. Both deployed Batteries are selected (a box drag, or a click and a Shift-click) and C (Relay) is pressed, so the reachable Prisms are ringed. Pan so that the Batteries and the chain are both on screen.
   - `relay_battery_panel.png`: the same replay, with a relaying Battery selected. Its panel shows Halt (Stop Relaying), Relay and Amplify.
   - `relay_armed_prism.png`: the same replay, with the armed Prism (the chain's last) selected. Its panel shows A Attack.
   - `airstrip_pilgrim.png`: the golden `crates/sim/tests/golden/cults_pilgrim.json` replayed with `sel.json`'s first steps. The Airstrip is selected at tick 100 (cursor 914,287), and then Q is pressed: the Pilgrim's W ("Build Pilgrim") is inside the Plain kind's menu, so the top level doesn't show it. Say in your report whether W is live or greyed, and its reason if greyed.

   Look at each shot yourself with the Read tool, and retake any that doesn't show what it should. A run is `cargo run --release -q -- --replay <golden> --fast --input-script <script> --screenshot <tick>:<path>`.

## Tests and checks
- `cargo test -p space_crystals`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- **The panel snapshot** (`interface/tests/panels.snapshot.txt`) must not change: no panel changes.
- Don't run the full test suite: the Director runs the gate at the merge.

## Don't
- Don't change the sim, any other kind's panel, or the Relay's rules.
- Don't edit anything under `artifacts/`.

## Report
At most 6 lines:
- the two fixes and their tests;
- the marks;
- the four screenshots' paths, and what each shows;
- anything that looked wrong in the game, as a bug for the Director.

Commit in your worktree: `Client: the passenger pips' precedence, the Relay's pointer, Q0209's marks`.
