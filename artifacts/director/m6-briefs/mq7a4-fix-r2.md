# Task MQ7a-4: fix MQ7a's gate: R2 for units firing from inside, a raw read, clippy, fmt

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files (`grep -n` then `sed -n 'a,bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output piped through `grep -E '^error|panicked|FAILED|test result|invariant' -A3 | head -40`.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-aa7eb8df97ebdd6aa`, one commit, `MQ7a: M7's soak invariants WIP` (`c749e253`): M7's soak invariants X1, Y2, N2, R2, R3, V2 and J1's extension (`crates/sim/src/testing/invariants/{frozen,fields,reloads,detection,relays}.rs`; the module doc in `testing/invariants.rs`), each with a passing negative test.

## The Director's gate on it (9 failures; the seed sweep passed)
1. **R2 is wrong for units firing from inside a building or a vehicle** (7 tests and a golden): `invariant R2 broken in tick 57: #3 (Recruit) has reloaded 2 ticks, past its 1` in `sim_air`'s `garrison::fire::*` (4 tests) and `garrison::protection::destroying_the_garrison_evacuates_them_alive`, `sim_cults`' `bastion::ride::its_occupants_fire_from_its_edge_each_with_its_own_weapon` and `its_occupants_fire_while_it_moves`, and `sim_golden`'s `golden_cults_bastion` (tick 926). A Recruit inside a garrison fires the Militant's attack (`factions/cults/` the garrison's doc; `garrison::fire::a_recruit_inside_fires_the_militants_attack_unchanged`): R2 bounds its clock by its own type's reload, not by the weapon it fires there. Bound each clock by the weapon that clock belongs to, as the combat code finds it for a unit inside (find how `crate::combat` and the garrison's and the Bastion's firing pick the weapon; reuse that, don't re-derive it).
2. **A raw read:** `augmentation::raw_reads::no_code_reads_a_unit_s_stats_past_the_accessors` refuses `crates/sim/src/testing/invariants/reloads.rs: 1 × weapons_of(`: read through `combat::weapons` (or the accessor item 1 leads you to); allow it with a reason only if no accessor fits.
3. **clippy:** `collapsible_if` at `crates/sim/src/testing/invariants/frozen.rs:109`; then the rest clippy finds.
4. **fmt:** `cargo fmt --all`.

## Goal
Fix all four, with no rule of the game changed (a real bug in the sim: report it, don't fix it). Then run: the failing tests above; `cargo test -p sc_sim --lib -- testing::invariants`; `cargo test --workspace --test sim_golden` (no golden may move: re-bless none); `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. Not the seed sweep (it passed).

## Commit
Amend MQ7a's commit and drop ` WIP` from its subject; its message keeps ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Running beside you
- **MQ7a-3** (M7's kinds in the soak fight): `crates/sim/tests/pairings/soak/`, `crates/sim/tests/demolisher.rs`. Keep out of those.

## Don't
- **The sim's rules**, the design, the goldens: change none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 6 lines: R2's fix (which weapon it now reads, through what); the raw read; clippy and fmt; the runs and their results; any real bug.
