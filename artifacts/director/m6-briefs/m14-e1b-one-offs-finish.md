# Task M14-E1b: Power Cells, Wideband Sensors and Stasis Shield's gate: two tests, a citation, the checks (finishing M14-E1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase did nearly everything: you have its map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from the earlier phase's (idle, built at nearly this code), and build, in the background:
`git cherry-pick f11866465 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adc15d9622d16013b/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
Three Colonists one-offs get their effects: **Power Cells** (the Transporter's and the Shield Battery's energy 200 to 250), **Wideband Sensors** (the Observer's sight and detection 7 to 10; its base drops from 11 and 10 to 7 for everyone, detection now following sight) and **Stasis Shield** (the Shield Battery's Stasis Shield needs the research). The earlier phase (M14-E1, commit `f11866465`, now yours) did all of it; **done**:
- The Observer's base: sight 7, `detects_to_sight`; its def test updated.
- Power Cells' `Capacity` and Wideband Sensors' `Sight` (`crates/sim/src/defs/colonists/research.rs`).
- The gate: `OnUnitDef::gate: Option<Tech>` (`crates/sim/src/defs/spells.rs`), `None` on every other, `Some(Tech::StasisShield)` on the Battery's Stasis Shield; checked in `may_cast_on` (`crates/sim/src/sim/cast_on.rs`), covering the press, the queueing and a queued cast's turn.
- The client: `cast_on_refusal` (`crates/game/src/command_ui/interface/conditions/probes.rs`) greys the Battery's F "Requires Stasis Shield"; the panels' snapshot re-blessed (one line); the playtest docs unmoved.
- Tests: `crates/sim/tests/colonists_research/one_offs.rs` (four, passing) and the client's `f_is_greyed_until_stasis_shield_is_researched` (passing).
- Goldens: only `colonists_observer` and `colonists_shield_battery` moved, proven (with the Observer's 11 and 10 and the gate taken off, all 64 passed); both re-blessed, the Battery's golden granted the research at tick 1.
- Docs: `docs/architecture/production.md` and `vision.md`.

A test of a Stasis Shield **queued before** the research is not wanted: a greyed button can't be queued, so the cast is refused when it is queued, as the Psion's gated cast is. Don't add one.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/structures/fusion_core.md > Research`, `factions/colonists/structures/relay_array.md > Research`, `factions/colonists/units/shield_battery.md > Stasis Shield`, `factions/colonists/units/observer.md`, `core/tech_and_research.md > Tech Gates`.

## Goal, in this order (amend the commit after each step)
1. **Two failing tests** in `crates/sim/tests/carrier.rs`: `a_star_portal_rallied_on_the_carrier_in_stasis_sends_its_talon_out` and `a_stasis_mid_stream_drops_it_and_is_refused_in_stasis` cast Stasis Shield from a Battery without the research. Grant `Tech::StasisShield` to the Battery's owner in each test's own setup (`grant_at` on the test's sim; the earlier phase's grant after `let battery = id(8);` covers neither). Run both by name.
2. **The citation test:** `cargo test -p sc_sim --test sim_game design_citations` fails on `every_citation_names_its_file`: its output lists the citation it rejects (likely in `one_offs.rs` or a doc comment of `shield_battery.rs`). Write it out in full, `path/file.md > Section`, with a heading that exists. Fix the citation, never the test.
3. **The computer player:** say whether it builds Observers or casts Stasis Shield (`grep -rn -E 'Observer|Stasis' crates/ai/src`); don't change it.
4. **The commit:** amend it, its subject `M14-E1: Power Cells, Wideband Sensors and Stasis Shield's gate; the Observer's sight and detection 7` (without `WIP`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it; the Observer's def test and `stasis_looks_tests` were patched but not yet run green);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-Tb**, finishing the Cults Temple's one-offs (techs at `Tech`'s end; the Temple's and the Shrine's panels). The panels' snapshot and `docs/playtest/controls.md` merge when each phase regenerates its own lines: regenerate yours, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The other one-offs' effects**, **Shield Generators**, **the Psion**, **the Cults**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the two tests' fix; the citation;
- the computer player;
- the checks (each, green or not).
