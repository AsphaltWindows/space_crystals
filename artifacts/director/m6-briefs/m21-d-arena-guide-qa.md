# Task M21-D: the Arena's playtest guide, its last check and its QA script

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Seed your build cache from an idle one (built at master's code) and run the Arena's client tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a060d749e9a909463/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md` whole (about 50 lines): the Arena is built; yours is what a playtester reads and what the Director looks at. Its checks, each to be tried in the guide:
- the Arena opens on open, flat ground with no map list; a GDO Bunker with 2 Rocketmen and a Syndicate Laser Turret both fire in the fight with no power plant and no Tunnel; a side left with only mines loses (`core/arena.md > Setup`);
- high ground raised with the map editor's terrain tool and a turret placed on it; a unit attacking it from below at its range minus 1; the terrain back after a save and load (`core/arena.md > Setup`, Tools);
- both sides see the whole ground: a Rocketman fires at a unit 7 grid units away with nothing else nearby; a caster's energy set before the fight (`core/arena.md > Vision and energy`);
- research per side, the running totals, the results, Restart, Edit, Save and Load (`core/arena.md > Setup`, `> Running cost totals`, `> After a fight`).

## What the Director decided (technical)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The guide**: the Arena's section of `docs/playtest/game-flow.md` (`## The Arena from the menu`) read through as a whole and made one guide: how to get there, setting up (sides, ground, placing, moving and turning, occupants, settings, research, totals, the problems list), the fight, after it, saving and loading, then what to try (each check above as a step a playtester follows), and what isn't there yet. `docs/playtest/README.md`'s line for the game flow names the Arena.
- **The last check without a test**: through the client, a patch raised with the Height tool and a turret placed on it, accepted, and the fight starting it on that height (`T/arena/ground.rs`, beside its terrain test).
- **The QA script** `qa/menus/arena.json` (the format and the run: `qa/menus/README.md`; `qa/menus/editor.json` is the nearest model), its row in that README: shots at 1280x720 of the Arena opened; a setup with both sides placed (the Bunker with 2 Rocketmen against the Laser Turret); a side's research shown; the fight running; the results after it ends; Edit back on the setup. Each shot looked at (the Read tool shows a picture) and the script corrected until each shows what its name says.
- **Not yours**: any behaviour of the game, the sim, any number in the defs.

## Goals, in this order (amend your commit after each)
1. **The last check's test**.
2. **The guide**.
3. **The QA script**, its README row, each shot looked at.
4. **The checks**: the full run (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED`, `grep -c 'test result'`, `grep FAILED` on it), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`, `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-D: the Arena's playtest guide, its last check and its QA script`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The Arena's types and rules** (the sim), **prices**, **the AI**: other phases'. **Any number** in the defs.
- **The map editor on a map**: unchanged; every editor test keeps its expectations.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the test; the guide;
- the QA script: each shot and what it shows;
- the checks, each green or not;
- any gap, or anything in the game that the guide or a shot found wrong.
