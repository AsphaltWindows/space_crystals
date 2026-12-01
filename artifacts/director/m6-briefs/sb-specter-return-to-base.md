# Task SB: the Specter's Return to Base goes to the nearest Tier 3 Tunnel (design change 0530)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens", and its client notes. Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 55 tool calls, a hard limit.**

## The bug, from the user's playtest
The Specter's F Return to Base is refused because it "isn't assigned an airfield". The Specter rearms by the Network base archetype, which has no assignment.

## The design
- `systems/mechanics/aircraft_landing.md > Rearming archetypes > Network base`, its Return to Base, and `factions/syndicate/units/specter.md > Placeholder stats`, its Panel.
- The change entry, with its Verification: `artifacts/designer/changes/0530-specter-return-to-base.md`.
- In short: F Return to Base flies to the nearest own Tier 3 Tunnel, not one mid-upgrade, and lands in through its air door, as an Enter on it does. It is rearmed inside if the network has a Vault. It never depends on an assigned base. With no Tier 3 Tunnel the command is refused with the unavailable-command feedback. A right-click on a particular own Tier 3 Tunnel sends it to that one.

## As built
- **The panel:** every aircraft with ammo gets F Return to Base (`crates/game/src/command_ui/interface/templates/parts.rs`, `fn ammo`). Its row (`command_ui/interface/commands/table.rs`, `C::ReturnToBase`) gives `OrderKind::ReturnToBase`, and its availability is probed in `command_ui/interface/conditions/probes.rs`.
- **The sim:** `OrderKind::ReturnToBase` is the Assigned base's flight to its Airfield (`crates/sim/src/orders/air_base.rs`, `crates/sim/src/landing.rs`, `aircraft::base_of`).
- **Already there for the Network base:** an out-of-ammo Specter goes in by itself. `Sim::network_base` (`crates/sim/src/sim/aircraft.rs`) finds the nearest own Tunnel that lets it in through its air doors (`network::lets_in`), and the Specter takes an `OrderKind::Enter` on it.

## Goal
1. **The sim:** a Return to Base given to an aircraft that rearms by the Network base (`defs::Rearm::Network`) becomes an Enter on its nearest base, by the same lookup as the out-of-ammo return, at the time the command is applied. With no such Tunnel, the command is refused for that unit, as the gate refuses any order a unit can't take.
   - The Assigned base's Return to Base stays as it is.
   - Check that `network::lets_in` refuses a Tunnel mid-upgrade. If it doesn't, the lookup must skip such a Tunnel.
2. **The client:**
   - F Return to Base on a Specter is available while its owner has a Tier 3 Tunnel it can land in.
   - Otherwise it is greyed, with a reason that says so in a few words (for example "No Tier 3 Tunnel"), and pressed it gives the unavailable-command feedback.
   - Check that a right-click on an own Tier 3 Tunnel sends the Specter there. If it already does, add a test, nothing else.
3. **Tests,** the entry's Verification:
   - with two own Tier 3 Tunnels, F sends the Specter to the nearer one, and it descends through its air door;
   - with a Vault in the network, it comes back armed when ejected;
   - with no Tier 3 Tunnel, F is greyed and refused;
   - the Hornet's Return to Base is unchanged.
4. **The docs:** `docs/playtest/m6.md`, the Specter's section: a line on F Return to Base. Then the docs tests: `cargo test -q -p space_crystals --test game playtest_docs` (regenerate first with `UPDATE_DOCS=1` if it asks) and `cargo test -q -p sc_sim --test sim_game design_citations`.

## Checks
- `cargo test -q -p sc_sim --lib`, the sim programs with the aircraft's and the air doors' tests (`grep -l 'Specter\|ReturnToBase' crates/sim/tests/sim_*.rs`), and `cargo test -q -p sc_sim --test sim_golden` (no golden re-blessed);
- `cargo test -q -p space_crystals --lib`, and the `game` target's tests of what you touch;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- One cargo command at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.
- Not run by you: the full test suite. The Director gates at the merge.

## Commits
- **One commit:** `SB: the Specter's Return to Base goes to the nearest Tier 3 Tunnel (0530)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once item 1 is green, and amend after each item. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Running beside you
- **SV**, smoke shown over the tiles it hides: `crates/sim/src/vision/`, `crates/game/src/patches_view.rs`, `crates/game/src/fog/`, and `docs/playtest/m6.md`'s Shadebringer section and known issues. Keep out of those, but for your own line in `m6.md`'s Specter section.

## Don't
- **The design:** don't change any rule or number beyond this entry.
- **Goldens:** don't re-bless any. If one moves, stop and report it.
- Don't edit anything under `artifacts/`.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the sim's change, and where;
- the client's availability and reason;
- the right-click;
- the tests;
- the checks;
- anything left.
