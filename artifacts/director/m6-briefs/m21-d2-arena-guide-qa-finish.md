# Task M21-D2: the Arena's guide and QA script, finished

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take M21-D's work (one commit: the last check's test in `crates/game/tests/arena/ground.rs` and the guide, written but never built or run: its agent was stopped), seed your build cache from its worktree and run the Arena's client tests, in the background:
`git cherry-pick f750a057f && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aabbf374905659471/target target && cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md` whole (about 60 lines). The Arena is built; yours is what a playtester reads and what the Director looks at. The checks the guide gives as steps to try:
- the Arena opens on open, flat ground with no map list; a GDO Bunker with 2 Rocketmen and a Syndicate Laser Turret both fire in the fight with no power plant and no Tunnel; a side left with only mines loses (`core/arena.md > Setup`);
- high ground raised with the map editor's terrain tool and a turret placed on it; a unit attacking it from below at its range minus 1; the terrain back after a save and load (`core/arena.md > Setup`, Tools);
- both sides see the whole ground: a Rocketman fires at a unit 7 grid units away with nothing else nearby; a caster's energy set before the fight (`core/arena.md > Vision and energy`);
- a side's faction changed: its placed objects and research are gone, and Undo brings them back (`core/arena.md > Setup > Two sides`);
- unsaved changes: Main Menu asks Save, Discard or Cancel; Load takes a second click; a change of the AI's mode alone counts (`core/arena.md > After a fight`);
- research per side, the running totals, the results, Restart, Edit, Save and Load (`core/arena.md > Setup`, `> Running cost totals`, `> After a fight`).

## What the Director decided (technical)
`G/` is `crates/game/src/`, `T/` is `crates/game/tests/`.
- **The cherry-picked commit**: its test and its guide, as written; fix what fails or reads wrong. The guide is the Arena's section of `docs/playtest/game-flow.md` (`## The Arena from the menu`): read it through once, add the two new steps above (the faction change, the unsaved changes) to what to try, and make its list of what isn't there yet name these, which the design has and the build doesn't: the GDO's First Aid Tent placeable; the Syndicate's Tunnel with its Null Chamber and Vault placeable, a Tunnel's tier set in the setup and units placed inside the Tunnel Network; a drone refused without its operator (today a drone placed alone is accepted); purchases during a fight free, building limited to what the Arena places, and the results showing what each side would have spent (`core/arena.md > Setup`, `> After a fight`).
- **A new test** for the last unsaved-change check: in `T/arena/files.rs`, beside `main_menu_over_unsaved_changes_asks_and_its_save_writes_the_file` (about line 274; the helper `leave_dialog`, about 117), a setup changed only in its AI's mode (the change is marked unsaved in `G/editor/arena/fight.rs`, about 76 to 83) opens the leave dialog on Main Menu.
- **The answered marks**: the design now says what these assumed, so each `Placeholder (Q0304): ...` or `Placeholder (Q0305): ...` sentence goes (the rest of its comment stays; a design location may replace it: `core/arena.md > Setup > Two sides` for the faction change, `core/arena.md > After a fight` for the unsaved guard): `G/editor/arena.rs` about 44 and 75, `G/editor/document.rs` about 288, `G/editor/arena/fight.rs` line 5, `docs/architecture/map-editor.md` about 76. Then `UPDATE_DOCS=1` regenerates `docs/playtest/placeholders.md` (the checks below). **Not** the `Placeholder (Q0302)` in `crates/sim/tests/arena/placeable.rs`: the next phase changes that test.
- **The QA script** `qa/menus/arena.json` (the format and the run: `qa/menus/README.md`; `qa/menus/editor.json` is the nearest model; M21-D's stub isn't in your worktree, start your own), and its row in that README: shots at 1280x720 of the Arena opened; a setup with both sides placed (the Bunker with 2 Rocketmen against the Laser Turret); a side's research shown; the fight running; the results after it ends; Edit back on the setup. Each shot looked at (the Read tool shows a picture) and the script corrected until each shows what its name says.
- **Not yours**: any behaviour of the game, the sim, any number in the defs.

## Goals, in this order (amend your commit after each)
1. **The cherry-picked test green** and the Arena's client tests green.
2. **The unsaved-change test** and **the answered marks**.
3. **The guide**.
4. **The QA script**, its README row, each shot looked at.
5. **The checks**, once each at the end: `cargo test --workspace --test game -- arena:: editor::`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves). No full run: the Director's gate runs it.

## Running beside you
Nothing else builds. **M18-R2** (round infantry; the movement, the Cults' unit defs, gathering, sim tests) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit (the cherry-picked one, amended), subject `M21-D: the Arena's playtest guide, its last checks and its QA script`. Its message ends with:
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
- the tests (the cherry-picked one, the unsaved-change one), the marks, the guide;
- the QA script: each shot and what it shows;
- the checks, each green or not;
- any gap, or anything in the game that the guide or a shot found wrong.
