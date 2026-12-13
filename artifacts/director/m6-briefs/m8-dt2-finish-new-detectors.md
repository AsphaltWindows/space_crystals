# Task M8-DT2: finish M8-DT's new detectors: the build, the tests, the goldens, the end checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-DT's brief for its design locations and its goals (skip its "Your first command"): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-dt-four-new-detectors.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-DT filled 140k in 80 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); don't read the whole diff (its file list: `git show --stat HEAD`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next (the machine is loaded: a build can take 15 minutes; wait for it, don't edit meanwhile), its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master. Bring in M8-DT's work in progress (one commit, `2a8d9249`), seed your build cache from an idle one (built at master's code), and build, in the background:
`git cherry-pick 2a8d9249 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6c91e97c57cfe5b3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-DT stopped (its report; written, never compiled or run)
- **The five defs**: `detection_radius` with an assert in each def test: Missile Turret 6, Skysling 6, Prism 5, Garrison 5, Bastion 5.
- **The buff's detection**: `ChamberDef::detection` (`defs/structures.rs`; 4.0 in `null_chamber.rs`, its const and test; 2.0 in `ruleset/tests.rs`); `network::services::detection_radius(o)`; `vision::detection::radius(o)` (the larger of the type's and the buff's), used by `Detector::of`.
- **The Scan's detection**: `Detector::scan` (`detection.rs`); `Vision::scan_detectors` (`scans.rs`) pushes each player's active scans into `self.detectors`, called in `vision.rs`' `update` between `step_scans` and `detect` (a borrow error there: destructure `self`).
- **The invariant**: V2 (`testing/invariants/detection.rs`) builds `(owner, at, radius)` from the complete objects (the type's radius or the buff's) and each player's `vision.player(p).scans()`; U3 untouched.
- **Tests**:
  - `crates/sim/tests/detectors.rs`, registered in `sim_combat.rs`: Missile Turret vs an Observer, Skysling vs a burrowed Transport, Prism vs mines, an empty Garrison vs an Observer, a moving Bastion vs mines, and a Garrison site that detects nothing (the Missile Turret is never a site: the Defense System places it complete).
  - `radar/scans.rs`: the underground expansion's test now expects it revealed; `a_scan_reveals_mines_for_its_duration` added.
  - `null_chamber/buff.rs`: `a_buffed_guard_reveals_mines_within_4_gu_for_the_whole_buff` (it expects the buff to drop at the end of tick out + duration − 1: check against how the buff ends as built).

## Goal, in this order
1. The workspace compiling.
2. The new and changed tests green: `detectors::`, `radar::`, `null_chamber::buff::`, the five def tests, `ruleset::`. A failing test: judge the rule against the design first; fix the code if it is wrong, the test if it set things up outside the rules. Each test asserts what M8-DT's brief's goal 4 asks: e.g. the Missile Turret shoots the revealed Observer; another Colonists unit can target the Transport the Skysling reveals while the Skysling, air-only, doesn't fire at it; the mines are hidden again after the scan and after the buff.
3. `cargo test -p sc_sim --no-fail-fast` green (the invariants run in many tests: a V2 failure means its count misses a detector), then the goldens by M8-DT's goal 5: re-bless only a golden whose first difference is a reveal by a new detector (name it, its tick, the detector, the object); report any other, don't re-bless.
4. The end checks.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA1c**, finishing (`sim/producers/release.rs`, the production defs, `crates/sim/tests/carrier.rs`), then **M8-CA2** (the Carrier's service aboard: `carry`, `sim/holding/`, the Carrier's def, `sim/phase.rs`, perhaps `buffs::step`). Keep out of those.

## Commit
Amend M8-DT's commit as you go, its subject at the end `M8-DT: the Missile Turret, the Skysling, the Prism, the Garrison, the Bastion and the Radar Scan detect, and the Null Chamber exit buff (0591, 0592, 0593)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the client**, **the AI**, any golden but one moved by a new detector's reveal.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-DT's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: the build fixes; each test (green, or what it found and what you changed); the invariant (green across the suite); goldens moved (each, its tick, re-blessed or reported); design gaps; the checks (each, green or not).
