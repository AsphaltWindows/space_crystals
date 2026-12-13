# Task M8-GL: two leads on Gliders from the Carrier's golden: Attack-move past ground enemies, and the overshoot past the map's edge

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a297a1e5c0f9ec19f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The leads (seen in a draft of the golden `colonists_carrier`, not in its final form)
1. **Attack-move past ground enemies**: Talons given an Attack-move onto a point among GDO Rocketmen flew past them without firing; an explicit Attack on a Rocketman fired. The Talon is a Glider whose weapon targets ground and air (`TargetDomain::Universal`, `crates/sim/src/defs/colonists/units/talon.rs`).
2. **The overshoot**: Gliders (Talons making attack runs on Rocketmen near the bottom edge, as far as the draft shows) flew to about y = 2300 on a map 1792 su high: about 500 su, 8 tiles, past the edge.

## The design (cite locations, never quote)
- Attack-move and auto-targeting: `systems/controls/command_behaviors.md` (Attack-move; the Gliders' attack runs, about line 98) and `systems/controls/behaviors.md` (auto-targeting, turret scanning).
- The map's edge: `systems/units.md > Air Collision` (its Map edge bullet), and design changes 0045 and 0047 (`artifacts/designer/changes/`): a Glider may go a little outside only while turning or circling, never on orders; its turning should steer back in; the maximum overshoot is still undecided.
- The sim: `crate::movement::glider` and its invariant G1 (`crates/sim/src/testing/invariants/gliders.rs`: the true position may leave the map, `Object::map_pos` stays on it).

## Goal, in this order (amend after each)
1. **Lead 1.** A sim test (`crates/sim/tests/`, beside the Talon's or the Carrier's tests) of a Talon Attack-moving onto a point among two or three Rocketmen, its owner seeing them. Does it engage as the design's Attack-move and auto-targeting say? If not, find why (acquisition range, turret arc, the attack-run state, the Attack-move's scan) and:
   - fix it if the design is plain and the fix is small, with the test failing before and passing after;
   - else report the cause with the failing test (`#[ignore]`d with a reason) and leave the sim as it is.
   Also say whether a Dragonfly (GDO's Glider) does the same.
2. **Lead 2.** Measure the overshoot in three cases: a Talon circling idle at a point one tile inside the edge; an attack run on a Rocketman one tile inside the edge; a Talon given a Move to a point at the edge. For each, the deepest point past the edge, against the least the Talon's turn could make: its turning radius from its stats, the circle's diameter at most. Then:
   - an order that takes a Glider out (a Move, or an attack run continuing straight past the edge) breaks the design's "never on orders" and is a sim gap: fix it if small, with a test;
   - a turn that starts late or steers out when it could steer in: the same;
   - an overshoot within the turning circle is the design's "unavoidable": report the numbers (the Director takes the undecided maximum to the Designer).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (a golden that moves because of a fix: say which and why; re-bless only those, with `SC_BLESS=1`, and only if the move is the fix's own effect); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA4a6** (the Carrier's soak arm: `crates/sim/tests/pairings/`, `crates/sim/src/testing/`) and **M8-CA4b** (QA scenes: `qa/walkthrough/m8/`). Keep out of those.

## Commit
One commit, `M8-GL: Gliders on Attack-move and at the map's edge`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), the client, the AI, the soak.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: lead 1 (engages or not, the cause, the fix or the ignored test; the Dragonfly); lead 2 (the three overshoots against the turning circle; any fix); goldens moved and why; the checks (each, green or not); design gaps (the undecided maximum, with the numbers).
