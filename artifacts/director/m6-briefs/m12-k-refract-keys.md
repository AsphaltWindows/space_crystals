# Task M12-K: Refract on R on the four Refract units; the Shadebringer's Sludge on C

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code but the sim's Range work: the sim rebuilds) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1929e849aad9090f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/syndicate/units/assault_bike.md` (Refract hotkey; ObjectInterfaceState), `factions/syndicate/units/specter.md` (Panel), `factions/syndicate/units/phantom.md` (Refract hotkey; ObjectInterfaceState), `factions/syndicate/units/shadebringer.md` (toggle hotkeys; Refract hotkey; ObjectInterfaceState); `systems/controls/interface.md > BasicCombatUnitInterfaceState` (D is Attack Ground). The keys are the user's placeholders until the hotkeys are redone.

## The map
- `crates/game/src/command_ui/interface/templates/parts.rs` about 180: `casts_self` puts a unit's casts on itself in D, but not on a unit whose D is Attack Ground (the Assault Bike, the Specter): the comment's `Placeholder (Q0271)`, an open question now answered. Find the Shadebringer's toggles (Sludge, Cover) and each unit's panel from there.
- The panels' tests and snapshots: `grep -rln 'Shadebringer\|Refract' crates/game/tests | head`.
- Generated docs: `docs/playtest/controls.md` and `docs/playtest/placeholders.md` (`UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs`); the M12 playtest guide `docs/playtest/m12.md` (its "Not in M12" says Refract isn't on the Assault Bike's and the Specter's panels yet, and its Refract section names D).

## Goal, in this order (amend the commit after each)
1. **The keys**: Refract on R on the Assault Bike, the Specter, the Phantom and the Shadebringer; D stays Attack Ground on the Assault Bike and the Specter, and greyed on the Phantom (its laser can't target the ground); the Specter's F stays Return to Base; the Shadebringer's Sludge on C, its Cover on F, its D empty. The `Placeholder (Q0271)` comment goes, the comment saying what the code does now in the present tense.
2. **Tests**: each of the four panels' keys (Refract on R and cast from it; the Shadebringer's C and F toggling); the snapshots updated where they show these panels.
3. **Docs**: the generated lists regenerated; `docs/playtest/m12.md`'s Refract section and its "Not in M12" line; any doc naming Refract's or Sludge's key (`grep -rn -E 'Refract.*\bD\b|Sludge.*\bR\b' docs | head`).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M15-EN11** (the make-way sidestep: `crates/sim/src/movement/`, the sim's tests, `docs/architecture/movement-and-collision.md`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the client's panels, their tests and the docs above.

## Commit
One commit, `M12-K: Refract on R; the Shadebringer's Sludge on C`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The sim** (the spells themselves are unchanged), **other units' panels**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the four panels' keys; the tests and snapshots; the docs; the checks (each, green or not); any gap.
