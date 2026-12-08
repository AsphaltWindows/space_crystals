# Task M7a-4: Stasis, frozen in time (2 of 2): a unit's progress paused, and no work done by it or on it (design change 0538)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is a mechanic** in the sim, the second half of Stasis's "frozen in time". Read the functions named below, not their whole files. Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master. Bring in the stack the Director is gating now: `git merge --ff-only worktree-agent-a68b180aa3c9c8990` (E8b, the Transport's client finish; M7a-3, the first half of "frozen in time"). If the gate finds something, the Director tells you. Read `crates/sim/src/stasis.rs`'s module docs first: Stasis as built, with M7a-3's "Frozen in time" and "Its clocks paused" bullets. **How M7a-3 paused things:** a step skips a unit in stasis with one `crate::stasis::holds(o)` check in its per-unit loop; an absolute clock is paused by one line in `stasis::pause` (`buffs::step` sends a unit in stasis there). Do the same.

## The design
- `factions/colonists/units/shield_battery.md > Stasis Shield`: its "Frozen in time" line ("any attack sequence or ability under way, transformation or production progress stops where it is and resumes after").
- `systems/mechanics/hp_restoration.md` (`> Archetype: Repair (by a repairer)`), for item 3.
- **An open question, Q0242** (`artifacts/director/questions/Q0242-hp-restored-to-a-unit-in-stasis.md`): build its option 1, the working assumption.

## Goal: while a unit is in stasis
1. **Its own progress stops where it is and resumes after:**
   - transformations: `sim/transform.rs::step_transforms` (e.g. a Drone deploying into a Beacon) and `vehicle_deploy::step`;
   - toggles under way: `toggle::step_one` (the Riot Shield, a Weapon Conversion);
   - production on a unit: `stock::step` (the Drone Operator's purchase, a unit's only production).
   If a progress is held as an absolute tick rather than a counter, pause it in `stasis::pause` instead.
2. **It does no work for others:** most work runs from its orders, which M7a-1 already stops (`orders::run`). Find any step that counts or uses workers near a target without their order running (construction by a builder, repair by a repairer, harvesting or delivering, a healer, a docked service) and skip a worker in stasis there. List what you checked.
3. **Work on it by others (Q0242's option 1):** a repairer's repair on a unit in stasis restores nothing and costs nothing, and the order stays on, so it repairs once stasis ends. A healing area already skips it (M7a-3).
4. **Not yours:** a Disciple's Shroud channel (an open question, Q0241). Leave it as is and name in your report where its pause would go. Orders given during stasis, Transports and carriers, aircraft, crushing and blocking, the look and the refusals' feedback are M7b's.
5. **The docs:** `crate::stasis`'s module docs and `docs/architecture/combat.md`'s Stasis entry.

## Tests (`crates/sim/src/sim/stasis/tests/`, beside M7a-3's `frozen.rs`, in a file of your own; each checks the value before, unchanged during the 128 frames, and going on from where it stopped after)
- A Drone deploying into a Beacon, put in stasis midway: its progress holds, then finishes the rest after.
- A Weapon Conversion (or the Riot Shield) under way: the same.
- A Drone Operator's purchase under way: the same.
- A builder (or repairer) in stasis beside its target: the target gains nothing during, and gains again after.
- A repairer repairing a damaged own vehicle in stasis: no HP and no cost during; repaired after.

## Behaviour, goldens, perf
- **Goldens:** none may move. A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no unit in stasis costs what it does now: one cheap check where a unit is stepped. The Director runs the A/B.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- stasis transform toggle stock vehicle_deploy construction hp_restoration`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote).
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E5** (the Plasma Turret): a new structure def, `kind_registry!`, the Beacon's recipes, the client's kinds and menus, a new golden. Keep out of those.

## Commits
- **One commit:** `M7a-4: Stasis, frozen in time: a unit's progress paused, no work by it or on it (0538)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first pause works. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its rules or numbers.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each pause (where); the work checked (item 2) and what you skipped; the repair; the tests; the docs; the checks and anything left; where the Shroud's pause would go.
