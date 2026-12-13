# Task M8-CA1c: the Star Portal's rally into a Carrier

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The Carrier's phases fill 140k in 68 to 100 calls: this one is small, keep it so.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master (the Carrier and the Hangar carrier merged). Bring in Launch Talons (one commit, `6baa8c71`, its gate running) unless master has it by now, seed your build cache from an idle one (built at the Carrier's first phase), and build, in the background:
`(git log --format=%s -40 | grep -q '^M8-CA1b: Launch Talons' || git cherry-pick 6baa8c71) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a25cacf799f1119c9/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md > Rally into the Carrier` (and its Why), `> Carrying Talons` (Full), `> In stasis`; design change 0587: **a Star Portal rule**, not a general container rule: the Syndicate's rally into a Tunnel stays its own rule, untouched; any other producer rallied on a carrier gets the normal rally (its unit's default right-click on it: Enter, travel and board), e.g. a Barracks rallied on a Supply Chopper.

## As built
- **The Hangar carrier** (`crate::carry`'s docs, `carry::hangar`, `CarrierDef::only`): an Enter on a full Carrier keeps going and boards when a place frees (`sim/network/entries.rs::board`, `orders/enter.rs::run`); passengers held at `network::Place::Carrier` in `Sim::held`; `Sim::room`; `Sim::passengers`; Launch Talons frees places (`sim/holding/launches.rs`).
- **The release of a produced unit**: `Sim::release_unit` (`sim/producers/release.rs`) and its model for a unit that appears inside instead of at the door, `release_into_network` (the Syndicate's rally into a Tunnel, `sim/network/produced.rs`); the rally's order for a unit that comes out (`Sim::rally_order`, `production/rally.rs`). `ProductionDef` (`defs`) with its `default_rally` field in each producer's literal (about 22, in `crates/sim/src/defs/**` and `production/tests.rs`).
- M8-CA1b's plan for this phase: a `ProductionDef` flag (e.g. `rally_aboard: bool`, `#[serde(default)]`, appended after each `default_rally:` line), true only on the Star Portal; in `Sim::release_unit` an early branch, modelled on `release_into_network`, when the rally is `Rally::Object` on an own Hangar carrier that lets the unit in (`network::lets_in`), isn't held (`crate::acts::held`: in stasis, nothing boards) and has room (`carry::places(def, kind) <= self.room(carrier)`): release the production, create the unit, hold it at `Place::Carrier(carrier)`, with `UnitProduced` and `Boarded` events; otherwise the normal release and rally (check that the rally gives the Talon an Enter on the Carrier).

## Goal
1. The flag and the branch above (or a better shape that keeps the rule the Star Portal's alone and reads data, not a kind).
2. **Tests** (`crates/sim/tests/carrier.rs`, its helpers): a Star Portal rallied on a Carrier across the map: the Talon is aboard at once, with its events, and counted against Beacon Capacity; the Carrier full: the Talon comes out at the portal with an Enter on it, follows it and boards once a launch frees a place; the Carrier in stasis: the same as full; a Barracks (or any other producer) rallied on a Supply Chopper: its infantry walk to it and board, not put inside; a Bio or Heavy Portal rallied on a Carrier: its unit gets its default right-click on it (no Enter it could carry out); the Syndicate's rally into a Tunnel: its tests green, unchanged; the Carrier destroyed: the rally points on it cleared (as for any own object gone).
3. No new state expected (a ruleset flag): if you add any, hash it under the next free tag and say so.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-RR** (`production/rally.rs`'s `follow`, the rally on an enemy unit) and **M8-DT** (the detectors: `vision/detection.rs`, `vision/scans.rs`, `network/services.rs`, some defs' `detection_radius`, `testing/invariants/detection.rs`). Keep out of `follow` and of those.

## Commit
One commit, `M8-CA1c: the Star Portal's rally into a Carrier (0587)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the goldens**, **Launch Talons** (as built), **the service aboard** (M8-CA2), **the client** (M8-CA3: if a client match needs a new arm to compile, the plainest), the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the shape (the flag, the branch); each test (green, or what it found); design gaps; the checks (each, green or not). Then **Handoff**, at most 2 lines, for M8-CA2 (the service aboard) and M8-CA3 (the client: the rally on a Carrier).
