# Task M13-B1d: the Blight Payload's game tests, part 2, the docs, the checks (finishing M13-B1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Then read lines 9 to 22 of `/home/iv/dev/space_crystals/artifacts/director/m6-briefs/m13-b1-blight-payload-sim.md` (the rules and the design's locations; this brief replaces the rest of it). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 30 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit (rebased on master, which since has a commit that added two research effects: the build may ask for a small fix), seed your build cache from theirs (idle, built at nearly this code), and build, in the background:
`git cherry-pick e9c94912e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac83ef03a04887549/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What the commit has
- **The mechanics** (built, unit-tested in `crates/sim/src/blight/tests.rs`, the goldens unmoved): the tech `Tech::BlightPayload`, the toggle `Ability::Payload { blight }`, the payload fixed at launch; `crate::blight` (`Patch` of 8 su cells, the pickup and cleaning, `Blights`, `Poisoned`); `Sim::step_blight` (`crates/sim/src/sim/blight.rs`: expiry, landing, the landing's pickup by whole shape and the reveal, ground units' pickup each tick, the poisoning on the map and held); `Sim::blights()`.
- **Six game tests** in `crates/sim/tests/cults_research/blight.rs` (program `sim_construction`), with helpers to reuse: `field`, `researched`, `aimed(kind)` (fires the Hand of Heaven at a player 2 unit of that kind), `until_launched`, `launched`, `blasts`, `timer`, `hp_of`, `lost_until_clean`, `walk`. A target must be within the Hand's sight (7 grid units) or it never launches; place targets on a cell centre.

## Goal, in this order (amend the commit after each)
1. **The walk through the centre.** `a_walker_picks_up_cleaned_ground_once` walks its first Militant 48 su off the patch's centre (its target stands there) and gets about 10 s; the Verification gives about 13 s for 3 grid units through a fresh patch. Walk one through the centre (the target moved out of the way after the landing, or the Hand aimed so that the lane is clear) and assert about 13 s (say 11.5 to 14.5), reporting the number. Keep the off-centre walk if it still shows something.
2. **The second walker's edge cell.** The one following the first's track picks up one cell (1 tick). Find why, in at most 10 calls: a fault (fix it, the test then asserting nothing) or a reason in the rules (say which, in your report). If you can't tell, report what you saw.
3. **The rest of the Verification's tests**, beside the others:
   - who picks up nothing: a unit in stasis, a unit underground, a unit inside a carrier (each in the circle at the landing); a poisoned unit that then boards a carrier keeps losing HP;
   - two overlapping patches, each gone 12 s after its own landing, a unit in both picking up from each, the amounts adding;
   - the Hand of Heaven revealed at the landing to the players whose objects picked up Blight, and to no other;
   - a save taken with a live patch and a poisoned unit loads into the same game (the save tests show how: `grep -rln -E 'fn .*save' crates/sim/tests | head -3`).
4. **Docs:** `docs/architecture/` where projectiles, area hits, ground fields and damage are described, and the tick pipeline where the step runs (`grep -rln -E 'combat::area|projectiles|crate::patches|step_mines' docs/architecture`). Cite design locations; never quote them.
5. **The subject:** drop `WIP ` from it, the message ending as it does.

## Checks, once each at the end
- `cargo test --workspace --test sim_construction cults_research::blight`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M14-S**, giving the Colonists' Shield Generators its effect: `crates/sim/src/shields.rs`, the shields' step call in `crates/sim/src/sim/phase.rs` (beside your step's call: keep to your own lines), the ruleset's shield tuning, `crates/sim/tests/colonists_research/`. If you both touch a docs file, keep to your own paragraphs.
- The Director's merge gates, one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` kept in the subject, and report what is left, as a map for the next agent.

## Don't
- **The mechanics**, unless a test shows a fault (fix it, keep the test, say so); **the client** (M13-B2), **the computer player**, **other research**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the walk through the centre (its number); the edge cell (why, and what you did); each new test's name and what it shows; any fault found and fixed; the docs; the checks (each, green or not).
