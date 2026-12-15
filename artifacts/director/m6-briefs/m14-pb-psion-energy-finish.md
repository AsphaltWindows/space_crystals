# Task M14-Pb: the Psion's energy: its golden, the replay test, the generated files, the docs, the checks (finishing M14-P)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase did the rest: you have its map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from the earlier phase's (idle, built at nearly this code), and build, in the background:
`git cherry-pick 5a07ec4cc && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab8c9834603793d3d/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
The Psion gets an energy pool: Disable and Preservation cost energy instead of cooldowns, Preserve is renamed Preservation and needs its research, and Psionic Resonance raises the pool by 50. The earlier phase (M14-P, commit `5a07ec4cc`, now yours) did all but the end; **done and passing**:
- **The rename** Preserve to Preservation, in 31 files (crates and docs); the goldens unchanged by it.
- **The def** (`crates/sim/src/defs/colonists/units/psion.rs`): a pool of 200, starting at 50, regenerating 0.75 a second; Disable costs 50 and Preservation 75, with no cooldowns; Preservation gated by `Tech::Preservation`; Phase Anchor unchanged. Psionic Resonance (`crates/sim/src/defs/colonists/research.rs`): `Effect::Capacity` of 50 on the Psion.
- **Sim tests:** four at the end of `crates/sim/tests/psion.rs` (Disable costs 50 with no cooldown; Preservation needs its research and costs 75, with no regeneration in stasis; Psionic Resonance raises the pool to 250 with the 50 empty; a queued Disable without energy is dropped). The lib tests the new def broke are fixed: `psions()` in `crates/sim/src/testing/invariants/edits.rs`, `launched` in `cooldowns.rs`, `disable/tests/queued.rs`.
- **Client tests:** `crates/game/src/command_ui/interface/tests/psion.rs` (five, D reading "Requires Preservation"); `crates/game/tests/commands` (all pass; `psion_game()` grants Preservation and runs 1600 ticks to charge the Psion to 125). No client code needed changing.
- **The goldens' proof:** with the Psion's old def back (no pool, free casts, cooldowns, no gate), all 64 goldens passed, so only the Psion's golden can move.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/units/psion.md` (`## Abilities`, `### Disable`, `### Preservation`; its energy: grep `Energy`), `factions/colonists/structures/psionic_amplifier.md > Research`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0664-psion-energy-psionic-amplifier.md`.

## Goal, in this order (amend the commit after each step)
1. **The Psion's golden:** `golden_colonists_psion` fails: its Preservation queued at tick 1001 is now refused. In `crates/sim/tests/golden/colonists.rs`, `psion()` (about line 1141), add `(1, grant(P1, Tech::Preservation))` to its `commands` (`grant` is in `crates/sim/tests/golden/main.rs`), and give the Psion the energy its casts need: it arrives at about tick 400 with 50, the Disable at tick 440 spends it, and by tick 1001 only about 25 has come back, under Preservation's 75 (75 takes 100 s, 1600 ticks). Move the Preservation later, or restructure the sequence, keeping both casts. Then `SC_BLESS=1 cargo test -p sc_sim --test sim_golden golden_colonists_psion`, and check with `git diff --stat` that only that golden's files moved.
2. **The replay test:** `replay::golden_games_play_back_in_the_client` (`crates/game/tests/replay.rs`, about line 504) failed before step 1. Run it after; if it still fails, find why and fix the cause.
3. **The generated files:** regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`; `every_kinds_panel_matches_the_snapshot` fails until then) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); check with `git diff --stat` and a grep of the diff that only the Psion's lines moved. Never edit them by hand.
4. **The computer player:** say whether it casts Disable or Preservation (`grep -rn -E 'Disable|Preserv|Psion' crates/ai/src`); don't change it.
5. **Docs:** `docs/architecture/` where the Psion, ability cooldowns and energy pools are described (`grep -rln -E 'Psion|cooldown|PoolUse::Energy' docs/architecture`; the rename already touched `combat.md` and the client's command docs). Cite design locations; never quote them.
6. **The commit:** amend it, its subject `M14-P: the Psion's energy; Preservation researched; Psionic Resonance` (without `WIP`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check` (comment lines in `research.rs` and `edits.rs` may run long);
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M13-T** (the Cults Temple's one-offs, Fervor and Empowerment, techs at `Tech`'s end; the Shrine's abilities renamed Perseverance and Empowerment; the Temple's and the Shrine's panels). The panels' snapshot and `docs/playtest/controls.md` merge when each phase regenerates its own lines: regenerate yours, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The other one-offs' effects** (Power Cells, Wideband Sensors, Stasis Shield's gate and the rest: later phases), **Shield Generators**, **the panels' own work**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the golden: how its sequence changed, and what moved;
- the replay test: its cause and fix;
- the generated files; the computer player; the docs;
- the checks (each, green or not).
