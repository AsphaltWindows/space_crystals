# Task M12-E3: the EMP Grenade: one order lost after the release (find why), two tests, the goldens, the docs, the checks (finishing M12-E)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result|DBG' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at that commit's code), and run the two failing tests, in the background:
`git cherry-pick 01b3d5b7 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a71477095706356e7/target target && cargo test -p sc_sim --test sim_syndicate emp_grenade -- --nocapture 2>&1 | grep -E 'DBG|panicked|FAILED|test result' -A4 | cut -c1-220 | head -60`

## Why
The commit (`01b3d5b7`, now yours) holds the Guard's EMP Grenade: one thrown-grenade mechanic (`crates/sim/src/grenades.rs`), the EMP's burst disabling every ground vehicle in its circle through `Sim::disable_round` (`crates/sim/src/sim/throws.rs`, after phase 5e's dead are removed, then `Sim::disable_for`, the Disabled state's timed source, `crates/sim/src/sim/disabled.rs`), and both grenades refused without a finished Vault. Its tests are in `crates/sim/tests/emp_grenade/main.rs`; four pass, two fail:
1. **`a_burst_disables_every_ground_vehicle_in_its_circle_for_64_frames`** (line 114): everything up to the release passes (disabled until burst + 64, the turret held, the deploy paused, infantry and aircraft untouched), but after the release the Raptor's `orders.current` is None: its Attack order didn't resume. The design keeps a disabled vehicle's orders and resumes them at its release (`systems/mechanics/disabled.md > What it does`), as the Psion's tether does (its tests: `crates/sim/src/disable/tests/paused.rs`, `queued.rs`). The test prints `DBG` lines (about lines 146, 163, 186) showing whether the order was gone at the burst already or was dropped while disabled.
2. **`a_vehicle_already_disabled_keeps_the_later_end`** (line 170): the test's timing, not the code: the grenade flies 8 su a frame, so its 192 su take 24 ticks, and the Psion's tether cast at the launch + 1 ends before the EMP's 64 frames; cast it at the launch + 14 so it ends after the burst's end.

## The design (cite locations, never quote)
`systems/mechanics/disabled.md`; `factions/syndicate/units/guard.md > EMP Grenade (ability)`; `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`; `factions/syndicate/structures/vault.md`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0613-emp-grenade.md`, `0624-grenades-gated-by-vault.md`. Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`.

## Goal, in this order (amend the commit after each step)
1. **The lost order:** find where it goes. If a disable by a timed source drops or ends the order (where the tether's doesn't), fix the code so that both keep a vehicle's orders alike, and add a test that a vehicle given an Attack order, then disabled by a timed source, attacks again after its release. If the order was gone before the burst (the test's setup), fix the test and say why. Report which, with the line that did it.
2. **The second test:** its timing, as above.
3. **Remove every `DBG` print.**
4. **Goldens:** a golden may move only where the Vault gate now refuses a throw it made (the earlier phase found that `syndicate_grenade` and the soak already have a Vault before their first throw). Run `cargo test -p sc_sim --test sim_golden`: re-bless (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`) only a golden whose move you have traced to that, and report it; report any other moving golden without re-blessing it.
5. **Docs:** `docs/architecture/combat.md` and `object-model-holding.md` (grep `sonic_grenade` and `Sonic Grenade` in `docs/`): one thrown-grenade mechanic, the EMP's burst, the Vault gate. Cite design locations; never quote them.
6. **The commit:** amend it, its subject without `WIP` (`M12-E: the Guard's EMP Grenade; one thrown-grenade mechanic; both grenades need a finished Vault`), its message ending as it does.

**Four tests fail on master** because the design renamed two Cults buildings, which a phase running beside you renames in the code: `defs::cults::tests::the_construct_menus_follow_the_design`, `defs::cults::tests::the_cults_kinds_are_every_designed_one`, `design_citations::every_cited_design_path_exists`, `design_citations::copies::comments_quote_no_design_after_a_citation`. Don't fix them; list them in your report as failing for that reason.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_syndicate -- sonic_grenade emp_grenade`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M13-N** (renaming the Chop Shop and the Machine Shop everywhere: about 120 files, the Cults' defs, the client's kinds and tests, `docs/`, goldens' JSON as text). Keep out of the Cults' files.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Concussive Charges**, the EMP's look, the disabled look, the red throw indicator (later phases).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the lost order: where it went, and the fix (code or test);
- the tests (names) now passing;
- any golden re-blessed, and why;
- the checks (each, green or not).
