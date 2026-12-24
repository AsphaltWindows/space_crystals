# Task CE1: the Cults' energy numbers; Suppress stops casts and channels

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Cults' energy, Inspire, Shroud and Suppress tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a5fc526693f55739e/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --lib -- energy suppress shroud buffs disciple prayer_mobile shrine 2>&1; cargo test --workspace --test sim_cults --no-fail-fast 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/ce1_base.txt`

## The design (cite locations, never quote)
- `factions/cults/units/prayer_mobile.md`: Suppress (what it stops: weapon attacks, abilities that use a weapon, **and every ability cast** while it lasts; **of effects already running, only a channel ends**, a Disciple's Shroud; toggles, a Rocketman's Target Lock, Refract and timed effects already applied carry on), Inspire, and its energy;
- `factions/cults/units/disciple.md` (its energy and Shroud, a channel), `factions/cults/structures/shrine.md` (its pool), `systems/mechanics/energy_and_effects.md` (casts, channels, toggles, timed effects);
- the change entries (`artifacts/designer/changes/`, each short): `0953` (Inspire's buffs last 15 s; the Disciple's and the Prayer-mobile's regeneration 0.75 a second, 0.9375 with Fervor), `0954` (the Shrine 0.75 a second for each Recruit inside, 6 when full, 7.5 with Fervor; a suppressed unit casts no ability), `0955` (of running effects, Suppress ends only channels).

## The map
- **The values**: `crates/sim/src/defs/cults/units/prayer_mobile.rs` (`INSPIRE`'s `duration`, the pool's `Refill::PerSecond`), `disciple.rs` (its pool's `Refill::PerSecond`), `crates/sim/src/defs/cults/structures/shrine.rs` (`Refill::PerUnitInside`); Fervor's multiplier in `defs/cults/research.rs` and `crate::energy` (check it gives 0.9375 and 7.5 from the new rates).
- **Suppress**: `crates/sim/src/suppress.rs` (the status and `holds_fire`; its module docs' "What it doesn't stop" list is the rule that changes), `crate::buffs`, the cast paths (`crates/sim/src/sim/cast_self.rs`, `sim/cast_on.rs`, the orders that cast: `grep -rn 'fn may_cast\|Command::Cast' crates/sim/src`), the channel (`orders::shroud`, `crate::shroud`). The client's ability buttons (`crates/game/src/hud/`) show a cast the sim refuses as it shows any refused cast: check how a greyed button is decided and follow it.

## Your goals, in this order (one commit of your own, `CE1: the Cults' energy numbers; Suppress stops casts and channels`, amended after each)
1. **The base**: your first command's list.
2. **The values** of `0953` and `0954`, with the def tests that pin them.
3. **Suppress**:
   - a suppressed unit casts no ability while the status lasts: a cast command for it is refused, as a cast it can't afford is (no energy taken, no cooldown started), and an order that would cast on arriving waits, or is refused, as the code does for a cast that isn't ready (follow that path and say which);
   - a channel under way ends when Suppress lands on its unit (a Disciple's Shroud: its cloud released as a channel's end releases it);
   - toggles, a Target Lock, Refract and timed effects already applied carry on (no change);
   - `suppress.rs`' module docs say it.
4. **The design's checks** as tests: a new Prayer-mobile shows 50 energy and reaches 75 in about 33 s; Inspired infantry keep their buffs 15 s; a full Shrine regenerates 6 a second (7.5 with Fervor); a suppressed Disciple can't start Shroud or Mirage, nor attack, for 4 s; a Disciple channelling Shroud, suppressed, stops at once and can't restart it for 4 s; a suppressed Shadebringer's Cover keeps laying smoke; a suppressed Rocketman keeps its Target Lock and fires nothing.
5. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. A moved test: re-derive it from the new values and rule (its terms in the comment); a bound that is the test's own measure is measured again and pinned with its margin, its doc comment saying so. A golden game: record it (`SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then again without `SC_BLESS`, green), then make sure its scene checks hold, or re-derive the one that rested on an old value (say which; never open a `.json`); the client's replay (`crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client`) recorded again the way its test says. Any other failure: find its cause; one your change doesn't explain is listed.
6. **Docs**: `docs/playtest/` or `docs/architecture/` lines giving an old value or the old Suppress rule (never `docs/playtest/controls.md`, generated; `docs/playtest/placeholders.md` regenerated by `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` if a mark changed).
7. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: the stuck rule and creeping turns (`movement/`, `mover.rs`, `nav/`), the Artillery Rig's numbers and the centred blast's side-on rule (`defs/gdo/units/artillery_rig.rs`, `combat/damage`, `combat/area.rs`), and the client's sprites with the render tool (`crates/game/src/sprites`, `combat_effects`, `tools/render`), being merged. The Prayer-mobile's movement, size, sight and cost lines in `prayer_mobile.rs` are set by the design's numbers already: leave them. The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit as soon as the values are in, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: any other value, the AI, the design. A golden game only by its recording (goal 5), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines: the base; the values set; Suppress as built (the cast refused where, the channel's end); the checks' tests; every test that moved, its cause and what you did; the goldens recorded and their scene checks; anything listed; the docs; the checks; your commit's hash.
