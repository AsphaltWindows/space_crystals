# Task M8-DT: the new detectors: the GDO Missile Turret, the Colonists Skysling, the Syndicate Prism, the Cults Garrison and Bastion, the Radar Station's Scan, and the Null Chamber exit buff

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master (the detection invariant with U3 merged, Launch Talons merged). Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6c91e97c57cfe5b3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
Design change 0591: `factions/gdo/structures/missile_turret.md > Detector`, `factions/gdo/structures/radar_station.md` (its Scan detects), `factions/colonists/structures/skysling.md > Detector`, `factions/syndicate/units/prism.md > Detector`, `systems/mechanics/stealth_and_detection.md > Detection` (and its Used by). Design change 0592: `factions/cults/structures/garrison.md > Detector`, `factions/cults/units/bastion.md > Detector` (detectors always, with or without occupants). Design change 0593: `factions/syndicate/structures/null_chamber.md > Null Chamber Exit Buff` (and its Placeholder stats): a unit holding the buff detects within 4 GU for the whole buff (20 s; re-exiting refreshes it, as the rest of the buff). Placeholders: Missile Turret 6 GU, Skysling 6 GU, Prism 5 GU, Garrison 5 GU, Bastion 5 GU; the Scan detects in the same circle it reveals, for its duration (8 s). Like the Observer, they reveal underground objects too (mines, the Syndicate's expansions, lowered Laser Turrets, burrowed DrillUnits).

## As built
- **Detection**: `crates/sim/src/vision/detection.rs` (module docs; `Detector::of`: an object in the world, complete, with `ObjectDef::detection_radius` > 0; the pass in phase 5f into `PlayerVision::detects`; derived, never hashed or saved). The Observer is the detector today (`defs/colonists/units/observer.rs`, `detection_radius: 10.0`, and its def test).
- **Scans**: `crates/sim/src/vision/scans.rs` (module docs: a Radar Station's `AreaAbility::Scan` gives its owner a `Scan`, sight of a disc for its duration; today **sight, not detection**: a hidden object stays hidden in its circle). `Scans::active`, the scan's point, radius and end tick.
- **The Null Chamber exit buff**: `crates/sim/src/network/services.rs` (module docs: its detection "isn't built"; `buffed`, `sight_bonus` read in `vision/sight.rs`, `ChamberDef` with its `sight` and `reduction`).
- **The detection invariant**: `crates/sim/src/testing/invariants/detection.rs` counts detectors from the objects (`detection_radius > 0`, complete); with scans detecting, it must count each player's active scans too, or it flags their reveals.

## Goal
1. `detection_radius` on the Missile Turret (6), the Skysling (6), the Prism (5), the Garrison (5) and the Bastion (5) (their defs, with their def tests' asserts), each a detector by the rule as built (complete, in the world), the Garrison and the Bastion whether or not anyone is inside.
2. **The Null Chamber exit buff detects**: a unit holding it is a detector of radius 4 GU (a `ChamberDef` field beside `sight`; the larger of it and the type's own DetectionRadius) while it holds the buff, read where `Detector::of` reads the type's; the services docs say so.
3. **The Scan detects**: each active scan is a detector for its owner at its point, with its radius, while it lasts (from the tick it is stamped to the tick it is taken away, as its sight); the detection pass takes the scans as it takes the objects, at no cost in a game without scans; `scans.rs`' and `detection.rs`' docs say so (cite, never quote). The detection invariant counts active scans and buffed units.
4. **Tests**, one for each of the design change's Verification items: an always-invisible Colonists Observer within 6 GU of a complete GDO Missile Turret revealed to the GDO player and shot; a Radar Scan over mines or a burrowed Subterranean Transport reveals them for the scan's duration (attackable meanwhile), hidden again after; a burrowed Transport near a Colonists Skysling revealed to the Colonists (another Colonists unit can target it) while the Skysling, air-only, doesn't fire at it; a Prism revealing mines within 5 GU and not beyond. From 0592's Verification: an empty Cults Garrison reveals an invisible Colonists Observer within 5 GU (another Cults unit can attack it); a moving Bastion reveals GDO Twister mines it passes within 5 GU. From 0593's: a Syndicate Guard leaving a Tunnel while its owner has a Null Chamber reveals an invisible Observer or GDO mines within 4 GU for the buff's 20 s, and they are hidden again after. Plus: a Missile Turret under construction detects nothing.
5. **Goldens**: one may move where a new detector now reveals something (a Missile Turret, a Skysling, a Prism, a Garrison, a Bastion, a Scan or a buffed Syndicate unit near a hidden object). For such a golden only: confirm its first difference comes at a reveal by a new detector (the tick, the detector, the object), then re-bless it as `crates/sim/tests/golden/` says and name it in your report with that tick. Any other golden that moves: report it, don't re-bless.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA1c** (the Star Portal's rally into a Carrier: `sim/producers/release.rs`, the production defs, `crates/sim/tests/carrier.rs`; the Carrier's `carry` and `sim/holding/`) and M8-RR (`production/rally.rs`, `sim/gate/targets.rs`'s rally order; gating). Keep out of those. `testing/invariants/detection.rs` now has U3 (`Surfacing`) beside the detection clauses: extend, don't rewrite.

## Commit
One commit, `M8-DT: the Missile Turret, the Skysling, the Prism, the Garrison, the Bastion and the Radar Scan detect, and the Null Chamber exit buff (0591, 0592, 0593)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the client** (no detection display unless one exists for the Observer and the new detectors need only data), **the AI**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: the five defs; the buff's detection; the Scan's detection (how the pass takes scans and buffed units; the invariant); each test; goldens moved (each, its tick, re-blessed or reported); design gaps; the checks (each, green or not).
