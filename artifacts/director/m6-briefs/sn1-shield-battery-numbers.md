# Task SN1: the Shield Battery's numbers; Suppress leaves a mirror running

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Three pieces of design work, all small.

**A. The Shield Battery's numbers**, set by the user (`factions/colonists/units/shield_battery.md`, its Placeholder stats and Overcharge; read those parts only):
- Silhouette **96 × 60 su**, a rectangle (length × width); it fits one-tile gaps. FullArmor follows from the area rule (`systems/units.md > FullArmor`).
- MaxHP **150**, MaxShields **20**, PointArmor **1**; SightRange **6**; BeaconCapacityCost 3 (kept).
- Movement (SpeedTurnRadiusMovement): MaxSpeed **160 su/s**; ReverseMaxSpeed **160 su/s**; Acceleration **160 su/s²**; Deceleration **320 su/s²**; TrackWidth **48 su** (treads 12 su each, flush with the sides). The turning law is changing (law F), but that is another task's: keep today's spin formula and only set the TrackWidth.
- **Overcharge**: +**30** MaxShields and Shields for **25 s** (cost 50 energy and range 6 kept). The Carrier's Talons use the Shield Battery's Overcharge, so they get the same.
- **Stasis Shield**: cast range **6** (`range`, ~68, 7 today); it lasts **15 s** (`time`, ~70, 8 s today); cost 100 energy kept.
- **Regeneration Field**: radius **7** grid units from its centre (`radius`, ~81, 5 today); its +2 Shields per second kept.

**B. Suppress leaves an illusion's mirror running** (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress, its edge case 3). An illusion's mirror of its parent's Shroud isn't a channel of its own, so Suppress never ends it. Today `suppress::lands` (`crates/sim/src/suppress.rs` ~89) ends any unit's Shroud order, an illusion's mirror included, and the mirror doesn't come back (an illusion takes up its mirror only as its parent's channel starts: `crates/sim/src/orders/run.rs` ~70 to 82). Change `lands` so that it ends only a real channel, never an illusion's mirror, and fix its doc comment and the module doc to say so.

**C. One check to pin**: training a Bastion at the Junkyard leaves the Cults' Unit Control total unchanged (the Recruit it consumes stops counting, the Bastion counts 1 in its place; `factions/cults/overview.md > Unit Control`). `crates/sim/tests/bastion/production.rs` (~127) tests a Bastion spawned directly; add the trained case beside it.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests these touch, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9df605cdc7f2f45d/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- shield_battery overcharge suppress 2>&1; cargo test --workspace --test sim_cults suppress bastion 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/sn1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. Find the program holding a test module with `grep -n 'mod <name>' crates/sim/tests/sim_*.rs`.
- `crates/sim/src/defs/colonists/units/shield_battery.rs`: `footprint` (~21), `sight_range`, `max_hp`, `max_shields`, `armor` (~25), the movement (~39), Overcharge's `time` and `amount` (~53 to 57), Stasis Shield's `range` (~68), its tests (~115 onwards). How the Carrier's Talons get Overcharge: `grep -rn -i overcharge crates/sim/src` (`overcharge.rs`, `defs/`).
- Tests that use the Shield Battery or Overcharge: `grep -rlnE 'ShieldBattery|Overcharge' crates/sim/tests crates/game/tests`; the goldens that play one.
- B: `crates/sim/src/suppress.rs` (`lands` ~89, the module doc ~39 to 50); the Suppress tests in `crates/sim/tests/prayer_mobile/suppress.rs`, among them `a_suppressed_illusion_still_mirrors_its_unsuppressed_parent_s_shroud`, whose comment explains why it suppresses first.

## Your goals, in this order (one commit of your own, `SN1: the Shield Battery's numbers; Suppress leaves a mirror running`, amended after each)
1. **The base**: your first command's output.
2. **A, the numbers**, as above, in the defs. In comments, cite the design's location and don't restate its numbers.
3. **B, the mirror**, as above.
4. **Tests** from the design's Verification (name an existing test where one already shows it):
   - A: a Shield Battery passes a one-tile gap; it reaches 160 su/s in about 1 s, stops in about 0.5 s and reverses at up to 160; it shows 150 HP and 20 Shields; it reveals 6 grid units around it; an Overcharged Legionnaire gains 30 Shields above its maximum, and after 25 s its Shields are cut back to the normal maximum; a Talon's Overcharge gives the same; Stasis Shield on a unit whose edge is 6.5 grid units from the Battery's centre makes it drive into range first; a unit put in stasis stays frozen, and immune, for 15 s. An own Legionnaire 6.5 grid units from a Shield Battery regenerates Shields at 6 per second.
   - B: a Disciple channels Shroud with its illusions mirroring; Suppress lands on one illusion only; it keeps mirroring for as long as the Disciple channels. Update the existing illusion test's comment, which says a running mirror would end.
   - C: training a Bastion leaves the Cults' Unit Control total the same before and after.
5. **Every test your change moves**: settle each from its cause, and list any your change doesn't explain. A test whose scene the bigger Shield Battery no longer fits: keep its check (split it into an ignored fault test with the traced cause if need be) rather than dropping it. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old numbers (say which; never open a `.json`);
   - then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
6. **The docs**: `docs/architecture/` where it gives the Shield Battery's numbers, Overcharge's, or Suppress's effect on a mirror; regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 … cargo test --workspace --test game playtest_docs::`.
7. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: RI1 (round infantry: every infantry kind round; it touches the defs, combat, movement and every golden), GL1 (the sprite shader's glow) and RV1 (the Reverse order's planning and the scrape rule for blocked turns: movement and the vehicle tests; being merged). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 4, and amend after each goal after it. Its message names the numbers, the mirror rule, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond A, B and C**: the turning law, other units, other Suppress rules, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a definition's comment.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- the numbers as built, and how the Talons get Overcharge's;
- the mirror rule as built;
- the design's checks and their tests;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks;
- your commit's hash.
