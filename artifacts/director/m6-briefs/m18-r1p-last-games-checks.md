# Task M18-R1p: the Range work's last two games, two causes traced, the long lines, the checks (finishing M18-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the Range work's commit, seed your build cache from the earlier phase's worktree (built at its code) and build, in the background:
`git cherry-pick d9c69a2ed && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1928d24d7ea669e6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
The commit is yours: amend it. Its subject keeps `WIP ` until the checks at the end are green.

## What the Range change does (the design: `systems/combat.md > Range Measurement`)
An attack's Range is measured from the attacker's centre to the target's edge (it was edge to edge): an attacker closes in by up to half its own size more before it fires. The acquisition reach is the Range alone (`systems/controls/behaviors.md > BaseAutoTargeting`); a spawned object's leash runs from its creator's centre; the garrisons' range bonuses apply to their occupants' fire; damage by distance is full up to half the attacker's shorter side.

## What is done
44 goldens re-recorded with the Range change, each script whose asserts it moved fixed with its reason (`crates/sim/tests/golden/`). Left: two games' ends, two causes the earlier phase inferred without tracing, three long lines, the checks.

## Goal, in this order (amend your commit after each; stop at the end of goal 5)
1. **`syndicate_vs_gdo`** (`golden/syndicate.rs`): `VERSUS_END` (about line 41) holds a throwaway 4500: set it to the game's last tick (3040 in the earlier run: check it), its doc's tick and clock with it. Check the rest of its `expect` (about line 343: the Tunnels lost, the defeat, the stranded units): each holds, or is traced to the Range change and fixed as below. Its assert "Guards died" (no Peacekeeper dies in this game now): the file's doc ("lose one of theirs") and `versus_gdo`'s doc say what happens and why. Re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden golden_syndicate_vs_gdo`), then run it again without `SC_BLESS`: green.
2. **`cults_vs_syndicate`** (`golden/cults.rs`): the game ends in tick 2779: set its `VERSUS_END` as its doc says, the doc's tick and clock with it; re-record it the same way.
3. **Two causes, traced** (a throwaway print each, dropped before you commit; no code change):
   - `syndicate_lasers`: the Battery's surges at the Factory come at ticks 406 and 444 where it fired a continuous stream before. Find why: print, each tick from 400 to 450, the Battery's attack state, its distance from its centre to the Factory's edge, and its Range. If the Range change explains it (where it stands, what it fires at, when), say how in its script's doc; if it is a fault (a target right at its Range counted out and in again by a float, say), report it with the numbers and leave its script as it is.
   - `syndicate_transport`: it dies in tick 1355 (1339 before): who kills it, from where, and why later; say it in its `DIES` doc in a line.
4. **Long lines**: three lines the earlier phase left over 120 columns: `golden/colonists.rs`, the shield battery scenario's doc ("beyond the Lancer's reach (which runs from its centre)..."); `golden/shroud.rs`, the doc line "Guard, trading fire with 5, walks to 4 at [`TURN`]..."; `golden/grenade.rs`, the assert's message "out of range of the clump from where it came out...": re-wrap the docs at 120 (a design citation stays on one line), shorten the message.
5. **The checks**: the client's replay (`cargo test --workspace --test game replay`): green; the full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`: no failures; `cargo test --workspace --test sim_golden` once more: green; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`. Then the subject without `WIP `: `M18-R1: Range from the attacker's centre; the garrisons' range bonuses`.

## Running beside you
Nothing of the Director's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the golden scripts and their files.

## Commit
Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any code under `crates/sim/src/`**: a fault goes in your report.
- **The goldens already re-recorded**, unless one of your edits moves one (say which).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only. In docs and comments, facts only: never "was", "now", "before", "used to".
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the two games (their last ticks; the rest of `syndicate_vs_gdo`'s asserts); the two causes (each in a line, or the fault with its numbers); the long lines; the checks (each, green or not); any fault.
