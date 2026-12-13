# Task M8-CA1a: the Carrier (its def, its production) and the Hangar carrier: Talons boarding in flight, following when full, thrown out alive when it is destroyed

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Keep your context tight**: read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); `crate::carry`'s module docs are the map of the carriers as built. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. **Compile after each step; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aaf215e92ab814c6e/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md` (the headers, Carrying Talons, Destroyed, In stasis, Placeholder stats); `systems/mechanics/carrying.md > Hangar carrier` (and its Loading, Passengers, Carrier destroyed, which the Hangar carrier's rules are exceptions to); `factions/colonists/structures/star_portal.md` (Produces); `factions/colonists/structures/navigation_spire.md` (Unlocks); `systems/mechanics/stasis.md > Rules`. Design change 0586 is the summary; the docs are the spec.

## As built
- **Carriers**: `crate::carry` (module docs: aboard, loading, boarding by the Enter order, Unload All, death) with `UnitDef::carries` = `CarrierDef { capacity, places, archetype, paradrop }` (`defs/units.rs`); `CarrierArchetype` has `Ground` (the Subterranean Transport), `Landing` (the Supply Chopper), `Docked` (the Pilgrim): the carrier logic reads the archetype, never the kind. Boarding: `orders::enter`, `Sim::board`, `network::admits`, `Sim::room`; passengers are held off the map at `network::Place::Carrier`; the removal path takes a carrier's passengers along when it dies.
- **The Talon**: `defs/colonists/units/talon.rs` (`UnitBase::Glider`, Air): a Glider keeps flying, so "following" a carrier is circling it, as a Glider ordered to a unit does now.
- **HoverCraft**: an air base that can stop and turn on the spot (`movement.rs`; grep `HoverCraft` for the unit that uses it, and copy its base attributes' shape).
- **The Star Portal**: `defs/colonists/structures/star_portal.rs` (the Talon its one recipe); a recipe's prerequisite is its `requires` (as the Bio Portal's Psion requires its building).
- **Kinds and the hash**: the state hash hashes `ObjectKind` by its declaration index, so a kind inserted before others moves every golden that uses a later kind: add `Carrier` where no golden moves (after the last kind). New optional state: hashed under the next free tag above the highest in its namespace as you find it in `hash.rs`, named in your report.

## Goal
1. **The Carrier's def** (`defs/colonists/units/carrier.rs`, registered as the other Colonists units are): the placeholder stats (silhouette, separation, HP, shields, armour, sight, HoverCraft's attributes, Groupable, Beacon cost 6), unarmed, Air; produced at the Star Portal (400 Space Crystals, 960 frames) only while its owner has a Navigation Spire. A def test of its numbers against the doc, as the other units' defs have.
2. **The Hangar carrier** as a new `CarrierArchetype` variant with its own parameters: the launch interval (8 frames: read by M8-CA1b's Launch, not used yet) and whether passengers survive its destruction. The Carrier carries 6, Talons only (keep "only the Talon boards" true for every unit a player can own: by base if no other unit of the Glider base can be its owner's, else by kind; a test either way).
3. **Boarding in flight**: an Enter with own Talons on an own Carrier: they fly to it from any distance, following it as it moves, and each boards on reaching it (by the boarding rule of every carrier, `carry` module docs), in the air, with no landing. The Carrier itself has no Load input.
4. **Full**: a Talon that can't board because the Carrier is full keeps its Enter and follows the Carrier, boarding as soon as a place is free (an exception to Loading > Units that don't fit; every Enter on a Hangar carrier, not only a rallied one). The Carrier gone: the Enter ends, the Talon idles.
5. **No way out but Launch**: no Unload All on a Hangar carrier (the gate refuses one; M8-CA1b builds Launch Talons).
6. **In stasis** (`carrier.md > In stasis`): nothing boards it: a Talon reaching it keeps following, as at a full Carrier, and boards once the stasis has ended and there is room. Its passengers are carried, unaffected.
7. **Destroyed** (`carrier.md > Destroyed`): the Talons aboard are thrown out alive, idle in the air where it was (by the air layer's rule for putting units on the map, so they spread as air units do), each with an event the client can show. Leave one function where a passenger leaves the Carrier (thrown out now, launched in M8-CA1b), for M8-CA2's Overcharge on leaving to hook into: a note in its doc, no Overcharge yet.
8. **Tests** for each rule above (in the `sim` test program that holds the other carriers' or the Colonists' units' tests; `test_programs` names a file left out), and the state hash and a save/load round trip with Talons aboard and one following.

## Not in this phase
Launch Talons and the rally into a container (M8-CA1b); repair, charging, the Overcharge on leaving and the aura (M8-CA2); the client (M8-CA3: if a client match needs the new kind or variant to compile, add the plainest arm, no new look); the golden, the soak, the QA (M8-CA4). The AI: compile only.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**MQ8a3b** (the invariants: `crates/sim/src/testing/`, `crates/sim/src/sim/stasis.rs`'s visibility, `crates/sim/tests/transport/surfacing.rs`, `crates/sim/src/disable/` tests, `docs/architecture`'s invariant list). Keep out of those; if the invariants need a word about Hangar passengers, report it.

## Commit
One commit, `M8-CA1a: the Carrier and the Hangar carrier (Talons board in flight, follow when full, are thrown out alive)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap or a contradiction goes in your report, with the reading you built), **the goldens**, **the AI's behaviour**, **the client's looks**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the def and its production; the archetype's shape (its variant, its parameters, how "Talons only" holds); boarding, following when full, stasis, destruction (each: built, tested); the hash tags taken; design readings or gaps; the checks (each, green or not). Then **Handoff**, at most 4 lines, for M8-CA1b (Launch Talons, the rally into a container) and M8-CA2 (the service aboard, the hook for leaving).
