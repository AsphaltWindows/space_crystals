# Task M11-Q: four confirmed assumptions: their Verification as tests, their placeholder notes resolved

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build the tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ababfe0a2f17f4246/target target && cargo build -p sc_sim --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Designer confirmed four behaviours the sim already has (design change entries 0605, 0606, 0608 and 0609, each "Matches the Director's assumption; no change"). This phase changes no behaviour. It proves each entry's Verification with a named test, writing only the missing ones, and turns the two code notes that still call these behaviours placeholders into design citations.

## The entries (read each one's Verification; cite design locations, never quote them)
In `/home/iv/dev/space_crystals/artifacts/designer/changes/`:
- `0605-launch-talons-remembered-structure.md` (`factions/colonists/units/carrier.md > Launch Talons`);
- `0606-carrier-services-same-talon.md` (`factions/colonists/units/carrier.md > Service aboard`);
- `0608-glider-map-edge-overshoot.md` (`systems/units.md > UnitCollision > Air Collision`);
- `0609-improved-communications-vision-only.md` (`factions/gdo/structures/career_campus.md > Improved Communications`; `systems/controls/behaviors.md > Acquisition reach`).

## The map: tests that exist (check what each asserts; extend it rather than duplicate it)
- **0605**: `crates/sim/tests/carrier.rs` (in `sim_gdo_colonists`): `a_launch_on_a_remembered_enemy_structure_attacks_it` (line 699), `the_enemy_dying_mid_stream_stops_it` (629), `the_enemy_leaving_sight_mid_stream_stops_it` (642), and the helpers `launch`, `run_launches`, `step_launches`, `units_of`, `launch_over` (149-210). Likely missing: a remembered structure **destroyed** mid-stream, and one **found gone** mid-stream (destroyed unseen earlier, its spot scouted while the Talons stream out): in both, the Talons still aboard stay aboard.
- **0606**: the lib test about line 236 of `crates/sim/src/sim/holding/service/tests.rs` (one damaged Talon alone in the hold gets both services at once). Likely missing: it can leave Charged before it is fully repaired.
- **0608**: `crates/sim/tests/talon.rs`: `its_attack_run_at_full_speed_on_the_map_edge_turns_back_at_once_past_it` (420) and the two edge tests after it; `crates/sim/tests/air/edge.rs`: `past_the_edge_it_stays_visible_and_attackable_as_at_the_nearest_edge_tile` (33). Check that the overshoot is bounded at about 5½ tiles and that the Talon comes in again; add the assertion if missing.
- **0609**: `crates/sim/tests/campus_research/improved_communications.rs` (the sight tests, its `standing` helper). Likely missing: a researched idle Raptor reveals fog 9 GU out but auto-acquires an enemy only at its old reach (about 6 GU: one at 7-8 GU stays untouched); an Attack-moving researched Raptor doesn't leave its route for targets 7-8 GU away. Read `systems/controls/behaviors.md > Acquisition reach` for the reach.

## The notes
- `crates/sim/src/service_aboard.rs` line 14 ends "Placeholder (Q0256).": the behaviour is designed now; cite `factions/colonists/units/carrier.md > Service aboard` instead.
- `crates/sim/src/tech_effects.rs` lines 20-21: "Placeholder (Q0259): vision only; ..." becomes a design citation (`factions/gdo/structures/career_campus.md > Improved Communications`, `systems/controls/behaviors.md > Acquisition reach`). Change only those two lines of that file: another phase edits its module doc from line 30 and its impl.
- Then regenerate `docs/playtest/placeholders.md`, which lists every `Placeholder (` mark: `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`.

## Goal, in this order (commit after the first passing step, amend after each)
1. For each entry, each Verification point: the test that shows it, existing or new, and passing.
2. The notes, and the regenerated list.
3. If a test shows the sim contradicting its entry, don't change the sim: report it with the test's name.

## Checks, once each at the end
- the new and extended tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M11-S2** (the Sonic Grenade's rearm at a Vault): `crates/sim/src/network/services.rs`, `crates/sim/src/sonic_grenade.rs`, `crates/sim/tests/sonic_grenade/`, the Vault's paragraphs in `docs/architecture/`.
- **M11-P1** (the Propulsion Labs' research, being finished): `crates/sim/src/defs/research.rs`, `defs/gdo/`, `tech_effects.rs` (but for your two lines), `carry.rs`, `sim/holding/` (not `sim/holding/service/`), `sim/network/entries.rs`, `landing.rs`, `economy.rs`, `crates/sim/tests/labs_research/`, `crates/sim/tests/airfield/ammo.rs`, `crates/sim/tests/golden/`, the client's panels and `docs/playtest/controls.md`.
Keep out of their files. `docs/playtest/placeholders.md` is generated: regenerate it, never edit it by hand.

## Commit
One commit, `M11-Q: 0605, 0606, 0608 and 0609 proven by tests; their placeholder notes resolved`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim's behaviour**, the client, or any golden (none may move).
- **The design.** A gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- per entry, the tests that show its Verification (names; new ones marked new);
- the notes changed;
- anything found;
- the checks (each, green or not).
