# Task M8-CA1b: Launch Talons, and the Star Portal's rally into a Carrier

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **The Carrier's first phase spent 141k context in 88 calls before a test: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. **Compile after each step; amend after each step that compiles; write each rule's test as soon as the rule compiles.**

## Your first command
Your worktree starts at origin/master (M8-CA1a merged). Seed your build cache from an idle one (built at M8-CA1a's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a25cacf799f1119c9/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md > Launch Talons`, `> Rally into the Carrier`, `> In stasis`; `systems/mechanics/carrying.md > Hangar carrier`; `systems/mechanics/energy_and_effects.md > Queueing`; `systems/mechanics/stasis.md > Rules`; `systems/controls/interface.md > Pressing an unavailable command`; `systems/controls/selection.md > No smart-casting`. Design change 0587: the rally into a Carrier is a **Star Portal** rule, not a general container rule (the Syndicate's rally into a Tunnel stays its own rule; any other producer rallied on a carrier gets the normal rally). Design changes 0589 and 0590 (answering Q0254; `carrier.md > Launch Talons`): (1) a launch sends only the Talons aboard when it is pressed (a snapshot); a Talon boarding during the stream (a follower taking a freed place, or one the Star Portal delivers) stays aboard; (2) **the enemy target lost mid-stream (it dies or leaves its owner's sight): the launch stops**; the Talons not yet out stay aboard (still served; Charged ones keep the charge, M8-CA2's); those already out keep their Attack and its usual rules. 0590's other half, a rally point on an enemy unit reset when it dies or leaves sight, is phase M8-RR's (`production/rally.rs`'s `follow`): leave that function to it.

## As built (M8-CA1a)
- `CarrierArchetype::Hangar { launch_interval, passengers_survive }` (the Carrier: 8, true); `CarrierDef::only` (Talons only); `carry::{hangar, passengers_survive, unloads}`; Unload All refused on a Hangar.
- **The way out**: `Sim::leave_hangar` (`sim/holding/hangar.rs`): puts a passenger back on the map; M8-CA2 hooks the Overcharge on leaving into it, so every launched Talon leaves through it. `Sim::throw_out` (its destruction) and `SimEvent::ThrownOut` are the model for a launch event. `Sim::passengers(carrier)`: longest aboard first.
- **Thrown out** (`hangar.rs`' `spots()`): passengers leave on a circle a quarter of the Carrier's width round it, from straight ahead, in boarding order (the air layer alone left units on one point stacked for good): put each launched Talon on the map so it can't stack either. A debug Remove of a passenger is refused (the gate takes objects on the map only).
- **Tests**: `crates/sim/tests/carrier.rs` (nine, with their helpers); `a_talon_at_the_full_carrier_keeps_its_enter_and_follows_it` lacks its second half (it boards once a launch frees a place): add it.
- **The client**: a placeholder kind (`crates/game/src/kinds/colonists/carrier.rs`, label CA); its panel still shows a disabled F Unload All, which M8-CA3 replaces with Launch Talons: leave the panel to it.
- **Following when full** is built (`sim/network/entries.rs::board`, `orders/enter.rs::run`): an Enter on a full Hangar keeps going and boards when a place frees.
- **Models**: the Drone Operator's Launch (an order that streams units out), the Supply Chopper's targeted `OrderKind::UnloadAllAt`, the gate's refusals (`Reject`, as Unload All's), the rally's order (`Sim::rally_order`, `production/rally.rs`), the Syndicate's rally into a Tunnel (`sim/network/produced.rs`: its own rule, leave it as it is).

## Goal
1. **Launch Talons**: a targeted order on a Hangar carrier (F; on an enemy object or a point), Shift-queueable; the gate refuses it with a reason the client shows as the unavailable-command feedback when the carrier is empty or in stasis; groupable (each selected Carrier launches its own).
2. **The stream**: the Carrier stays where it is while it launches; one Talon every `launch_interval` frames, longest aboard first, each through `Sim::leave_hangar`, at the Carrier, already flying, with an Attack on the enemy clicked, or an Attack-move to the point (anything that isn't an enemy: its position), and an event per Talon. The order ends when the Talons aboard at its press are out (0589); the enemy target lost mid-stream stops it, the rest staying aboard (0590). A new order replacing the Launch mid-stream leaves the rest aboard; a stasis mid-stream drops it (stasis drops orders). A queued Launch that comes up with the carrier empty: as `energy_and_effects.md > Queueing` says for an order that can't be carried out.
3. **The Star Portal's rally on a Carrier**: a Talon a Star Portal completes while its rally point is on an own Carrier appears aboard at once, from any distance, if it has a place and isn't in stasis (an event); otherwise it comes out at the portal as usual with the Enter order on the Carrier (it follows when full). Any other producer rallied on a carrier keeps the normal rally (its default right-click: Enter): a test with a Barracks rallied on a Supply Chopper (the infantry walk to it and board), and the Syndicate's Tunnel rally's tests green. No general container-rally check.
4. **Tests** (in `crates/sim/tests/carrier.rs`, M8-CA1a's file) for each rule: launch on an enemy and on a point (the interval, the order each gets, the events); refused empty and in stasis; queued behind a Move; two Carriers in one command; a new order mid-stream; a stasis mid-stream; a full Carrier with two followers: six come out, the two board into the freed places and stay aboard (0589); the target dying after two are out: the launch stops, four stay aboard (0590); the target leaving sight mid-stream: the same; the portal's rally (aboard; full; in stasis; far across the map); the Barracks on a Supply Chopper; and M8-CA1a's seventh-Talon test's second half if it was left for you (it boards once a launch frees a place).
5. **State**: the stream's state (what is left to launch, the next frame, the target) hashed under the next free tag above the highest in its namespace in `hash.rs` (name it in your report), and in the save: a save/load round trip mid-stream.

## Not in this phase
The service aboard and the aura (M8-CA2: don't touch `leave_hangar` beyond calling it); the client (M8-CA3: if a client match needs the new order or event to compile, the plainest arm, no new look or panel); the golden, the soak, the QA (M8-CA4). The AI: compile only.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Commit
One commit, `M8-CA1b: Launch Talons; the Star Portal's rally into a Carrier`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report, with the reading you built), **the goldens**, **the AI's behaviour**, **the client's looks**, **the service aboard**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the order (its shape, the refusals); the stream (each rule: built, tested); 0589's snapshot and 0590's stop (where each lives); the portal's rally and the normal rally's test; the hash tag taken; design gaps; the checks (each, green or not). Then **Handoff**, at most 3 lines, for M8-CA2 (the service aboard) and M8-CA3 (the client: the order, its refusals, the events).
