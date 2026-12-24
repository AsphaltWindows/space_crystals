# Task AL1: recipes cost Alloys; the Warden's 50

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Warden costs 175 Space Crystals and 50 Alloys at the Heavy Portal (`factions/colonists/units/warden.md`, its Cost line). A recipe can cost Space Crystals, Supplies and Flux, but not Alloys, so the Warden takes its crystals alone. Give recipes an Alloys cost the way they carry Flux: paid when the unit is queued, refused when the bank is short, refunded on a cancel, shown in the cost hint. Then set the Warden's 50.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Warden's and the production tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a010f1ce6071ab4d2/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --no-fail-fast -- warden production producers flux 2>&1 | grep -E '^error|^ +Running|FAILED|test result' > target/al1_base.txt`

## The design (cite locations, never quote)
- `factions/colonists/units/warden.md`, the Cost line: 175 Space Crystals and 50 Alloys, 20 s.
- `factions/colonists/economy.md` and `factions/colonists/overview.md > ColonistResources > Alloys`: what Alloys are and where they come from.

## The map (follow Flux through each)
- **The recipe**: `crates/sim/src/defs/structures/production.rs`, `Recipe` (`cost`, `supplies`, `flux`). Every recipe literal names each field, so the compiler lists the sites. The Warden's recipe is the Heavy Portal's (`crates/sim/src/defs/colonists/structures/heavy_portal.rs`), and `defs/colonists/units/warden.rs` if its recipe lives there; the Psion's 150 Flux (`defs/colonists/units/psion.rs`) is the model.
- **Paying, refusing, refunding**: `crates/sim/src/sim/producers.rs` (the queue's pay, about line 116; the cancels' refunds, about lines 176 and 227), `crates/sim/src/production.rs` (the refusal for short Flux, about line 122), `QueueEntry`'s `flux`.
- **The banks**: `crates/sim/src/player.rs` (`alloys` already a bank, hashed), `crates/sim/src/economy.rs` (module doc: a spend is refused when the bank is short).
- **The price**: `crates/sim/src/economy/price.rs`, `Price` (`crystals`, `supplies`, `flux`, `recruits`), read by the repairers' terms and the Arena's totals. Its hash in `crates/sim/src/hash.rs` (`would_have_spent`, hashed only in a free-purchases game).
- **The client**: `crates/game/src/hud/info_panel/hint.rs` (the cost hint's `plus_flux`), so a Warden's hint reads its Alloys too.

## Your goals, in this order (one commit of your own, `AL1: recipes cost Alloys; the Warden's 50`, amended after each)
1. **The base**: your first command's list.
2. **Alloys in recipes**, as Flux is carried at each step of the map:
   - a field on `Recipe`, 0 on every recipe but the Warden's;
   - paid when the unit is queued;
   - refused when the bank is short, after what the producers before it took, with its own refusal;
   - refunded in full on a cancel;
   - in `Price`;
   - in the cost hint.
3. **The Warden's 50 Alloys**, and its checks as tests:
   - building a Warden takes 175 Space Crystals and 50 Alloys;
   - with 49 Alloys it is refused, and nothing is taken;
   - a cancelled Warden gives both back.
   The test that checks the Warden's def follows.
4. **Every test and golden this moves**: settle each from its cause. A scenario that builds a Warden gives its player the Alloys it needs, if it doesn't already, so that it plays as before.
   - Record the goldens with `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it.
   - Re-derive any golden's scene check that fails, and the recorded hashes your base list shows failing.
5. **The docs**: `docs/architecture/` where recipes' costs and the refusals are described, and the m7 playtest guide's Warden, if it states its price.
6. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: only faults you list fail;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: the Artillery Rig's numbers and the centred blast's side-on rule (`defs/gdo/units/artillery_rig.rs`, the Factory's Rig recipe in `defs/gdo/structures/factory.rs`, `combat/damage`, `combat/area.rs`), the Cults' energy numbers and Suppress (`defs/cults/`, `suppress.rs`, the cast paths, the HUD's ability buttons), and the stuck rule and creeping turns (`movement/`, `mover.rs`, `nav/`), being merged. Your new field touches every recipe literal, the Rig's too: add it there and leave the Rig's other numbers as they are; the Director settles the overlap when he merges. The agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal. Its message lists the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Other costs**: no unit or structure but the Warden gets an Alloys price; no other number changes.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- how Alloys are carried (one clause per step);
- the Warden's tests;
- the tests and goldens moved, each with its cause;
- the faults listed;
- the checks;
- your commit's hash.
