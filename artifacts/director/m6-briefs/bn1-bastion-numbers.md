# Task BN1: the Bastion's numbers

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The user has set the Bastion's numbers (`factions/cults/units/bastion.md`, its Placeholder stats, `> Produced at`, `> Garrisoning` and `> Detector`; read those parts only):
- Silhouette **160 × 108 su**, a rectangle (length × width). It needs two-tile gaps.
- MaxHP **750**; PointArmor **0**, so its FullArmor (by the area rule, `systems/units.md > FullArmor`) is 0. Welded Armor stays its upgrade.
- Movement (SpeedTurnRadiusMovement): MaxSpeed **160 su/s**; ReverseMaxSpeed **160 su/s**; Acceleration about **106.7 su/s²** (top speed in 1.5 s); Deceleration **320 su/s²** (stops in 0.5 s); TrackWidth **78 su** (treads 30 su each, flush with the sides).
- Occupants' range bonus, half its width by the existing rule: Militants and Gunners **+1.84375** grid units, Recruits **+0.84375**.
- SightRange 6 (kept); DetectionRadius **6** grid units.
- Built at the Junkyard from **1 Recruit** (its driver) and **400** crystals, in **15 s**; Unit Control cost **1**.

The code has 72 × 56, 600 HP, PointArmor 3, the old movement values, bonuses of 1.4375 and 0.4375, DetectionRadius 5, and 4 Recruits, 250 crystals, 30 s, Unit Control 4. The turning law is changing too (law F), but that is another task's: keep today's spin formula and only set the TrackWidth.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Bastion's tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aef5dc22d6c87826e/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- bastion junkyard 2>&1; cargo test --workspace --test sim_cults bastion 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/bn1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. Find the program holding a test module with `grep -n 'mod <name>' crates/sim/tests/sim_*.rs`.
- `crates/sim/src/defs/cults/units/bastion.rs`: `footprint` (~21), `sight_range`, `max_hp`, `armor` (~26), the movement (~38), `unit_control_cost` (~48), the occupants' `bonuses` (~68: derive them from the Silhouette's width in a `const` if the def can, else set them, and say which), `detection_radius` (~78), its tests (~85 onwards).
- `crates/sim/src/defs/cults/structures/junkyard.rs`: the Bastion's recipe (~74: `cost`, `frames`), the Recruits it consumes (`grep -n recruits`), its test (~189). `crates/sim/src/defs/cults/tests.rs` (~164) lists the Bastion's 4.
- Tests that use the Bastion: `grep -rln Bastion crates/sim/tests crates/game/tests`; the goldens that play one.

## Your goals, in this order (one commit of your own, `BN1: the Bastion's numbers`, amended after each)
1. **The base**: your first command's output.
2. **The numbers**, as above, in the defs. In comments, cite the design's location and don't restate its numbers.
3. **The design's checks as tests** (name an existing test where one already shows it):
   - the Bastion can't pass a one-tile gap;
   - a Gunner inside a Bastion reaches about 1.84 grid units farther than on foot, measured from the Bastion's centre;
   - it reaches 160 su/s in about 1.5 s, stops in about 0.5 s, and reverses at up to 160 su/s;
   - it shows 750 HP, and a Peacekeeper's 8-damage shot does the full 8 to it;
   - a hidden enemy unit 5.5 grid units from a Bastion becomes visible and targetable to the Bastion's owner;
   - with a Grease Pit, the Junkyard builds a Bastion for 1 Recruit and 400 crystals in 15 s, and the Cults' Unit Control display rises by 1.
4. **Every test your change moves**: settle each from its cause, and list any your change doesn't explain. A test whose scene the bigger Bastion no longer fits: keep its check (split it into an ignored fault test with the traced cause if need be) rather than dropping it. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old numbers (say which; never open a `.json`);
   - then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
5. **The docs**: `docs/architecture/` where it gives the Bastion's size or numbers; regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 … cargo test --workspace --test game playtest_docs::`.
6. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: RI1 (round infantry: every infantry kind round and FullArmor's reference area; it touches the defs, combat, movement and every golden), RV1 (the Reverse order's planning and the scrape rule for blocked turns: movement, tracked vehicles) and LB1 (the Laser Battery's numbers, being merged). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the numbers, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the Bastion's numbers**: the turning law, other units, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a definition's comment.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- the numbers as built;
- the design's checks and their tests;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks;
- your commit's hash.
