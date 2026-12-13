# Task M8-CA3b: finish M8-CA3's Carrier client: the build, the tests, the docs, the end checks (and the Charged mark when M8-CA2 merges)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-CA3's brief for its design locations and goals (skip its "Your first command"): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-ca3-carrier-client.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-CA3 filled 140k in 75 calls: keep yours tight**: model each test on the one named below and read only what it needs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); don't read the whole diff (its file list: `git show --stat HEAD`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: a build can take 15 minutes. Wait for it and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works.

## Your first command
Your worktree starts at origin/master. Bring in M8-CA3's work in progress (one commit, `9bf58a44`), seed your build cache from an idle one (built at master's code), and build, in the background:
`git cherry-pick 9bf58a44 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aed557b36eb0e2744/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M8-CA3 stopped (its report)
- **F Launch Talons, done and tested**: `PanelCommand::LaunchTalons` (`command_ui/interface/commands.rs`); `hold()` (`templates/parts.rs`) puts it in F for a Hangar carrier (`carry::hangar`); its table row (targeted, queues), its probe (`conditions/probes.rs`), `target_order` in `resolution.rs` (the ground: `Point`; an object: `Object`); right-click and Escape cancel by the existing flow; an empty Carrier's F greyed with `NothingInside`, its press showing the refusal. `command_ui::interface::tests::carrier` green. `tests/commands/carrier_ui.rs` (`--test game -- carrier_ui`): three of four green; `f_then_a_click_launches…` rewritten to use a fresh game for the ground click, not run since.
- **The pips, written, never compiled**: `HpBar::aboard: Option<Aboard>` (`combat_effects.rs`: each Talon's HP fraction, longest aboard first, at most `ABOARD_PIPS` = 8, from `fn aboard()`, set only where `passengers` shows); `health_pips_shape` in `combat_effects/draw.rs` fills each pip to its Talon's health in the HP bar's colours (`hp_fill`, taken out of `hp_bar_shape`).
- **The look**: the Round body already draws at the def's 112 su (`unit_mesh` uses `half_extents`). The aura's ring comes once the def has its aura (M8-CA2).

## Goal, in this order
1. The workspace compiling; `carrier_ui` green.
2. **The pips' test** in a new `crates/game/tests/combat/carrier.rs` (`mod carrier;` in `tests/combat/main.rs`), modelled on `a_transport_shows_its_passengers…`: a Talon's HP set as `set_hp` does in `tests/commands/main.rs`, two Talons boarded, `bars().aboard`'s health in boarding order, and no pips for the other player's view of the Carrier.
3. **The Star Portal's W**: greyed with Requires a Navigation Spire until one stands, then ready: a panel test with `Conditions::of`, set up as `the_star_portal_trains_a_carrier_only_with_a_navigation_spire` in `crates/sim/tests/carrier.rs`.
4. **The right-click on an own Carrier**: a Talon's gives Enter, a Lancer's Follow (`object_right_click`; model: `resolution/tests/pilgrim.rs`).
5. **The rally marker on a Carrier** (`rally_indicators`) and **a delivered Talon's `Boarded`** with no entity of its own (no panic; `viewer_events.rs` routes `Boarded` to the carrier): the `rallied()` setup in `crates/sim/tests/carrier.rs`, or the `sim_event` helper in `tests/combat/main.rs`. Change code only if a test shows it wrong.
6. **Docs**: `docs/playtest/controls.md` and the panel snapshot regenerated as their tests say.
7. **The checks** (below), then ` WIP` dropped from the subject.
8. **The Charged mark** on each pip: when the Director's message gives you M8-CA2's merged commit, `git cherry-pick` it, add the mark (a placeholder look, said so as the code base does) read from `held.charge.is_charged()` on what `Sim::passengers` returns, with a test beside the pips' one, and run the checks again. If every check is green before that message comes, report without it.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA2b** (the service aboard, in the sim: `carry`, `sim/holding/`, `service_aboard.rs`, the Carrier's def, `network.rs`' `Held`). Keep out of the sim but for the tests above.

## Commit
Amend M8-CA3's commit as you go, its subject at the end `M8-CA3: the Carrier's client (F Launch Talons, its targeting and feedback, the passenger pips, the rally on a Carrier, its look)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the sim** (M8-CA2b's), **the goldens**, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-CA3's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: the build fixes; each test (green, or what it found and what you changed); the docs; the Charged mark (done, or left); design gaps; the checks (each, green or not). Then **Handoff**, at most 2 lines, for M8-CA4 (the QA scenes).
