# Task M14-R2: the Colonists research panels' client tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7ddd4e0e59b005ec/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Colonists research at six buildings (the Fusion Core, the Exophysics Engine, the Structural Analyzer, the Navigation Spire, the Relay Array, the Psionic Amplifier). Their panels are built (`RESEARCH_TEMPLATE`, `crates/game/src/command_ui/interface/templates/colonists.rs`) and the panels' snapshot shows each one's default keys (`tests/panels.snapshot.txt`, `== FusionCore` and the others). Nothing yet tests how the keys follow the research, the queue or the cancel.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `core/tech_and_research.md > Research buttons` and `> Shared Rules`; each building's `> Research` and its ObjectInterfaceState line in `factions/colonists/structures/{fusion_core,exophysics_engine,structural_analyzer,navigation_spire,relay_array,psionic_amplifier}.md`; `factions/colonists/structures/README.md > Upgrade Layout` (the costs). Colonists research has no building requirements: a level is gated by the one before it and by its cost.

## The map
- **The model:** `crates/game/src/command_ui/interface/tests/propulsion_labs.rs` tests the Syndicate's Propulsion Labs this way: its helpers `key`, `why_text`, `labs_game`, `labs_panel`; its tests (the keys and nothing else offered; the keys follow the research; a level greyed by its requirement; X taking the queued level off with its full refund). Copy its shape; don't share code with it unless a helper is already `pub(super)`.
- **Grants and resources:** `TestSim::grant_at(tick, player, tech)` completes a research at once; resources as the other Colonists panel tests give them (`grep -n -E 'resources|Crystals|grant' crates/game/src/command_ui/interface/tests/colonists.rs | head`).

## Goal: a new module `crates/game/src/command_ui/interface/tests/colonists_research.rs` (registered in `tests.rs` beside the others: one line, your own), each test's doc saying what it shows. Amend the commit after each passing test.
1. **The keys:** each of the six buildings, selected alone, shows its research keys as its ObjectInterfaceState line lists them, each issued at once as its Research, and X Cancel Upgrade; nothing else, and no other building's technology offered.
2. **A line's key follows its research:** Q on the Fusion Core shows Shield Generators Level 1; with Level 1 queued it shows Level 2, greyed until Level 1 completes, then ready; with Level 3 queued the key is gone. A one-off (Plasma Drills) is gone once queued.
3. **The queue:** five research queued at one building; a sixth refused, its key greyed with the queue's reason.
4. **X Cancel Upgrade** takes the last queued research off with its full refund, and the key shows that level again.
A test that finds the client and the design disagree: report it, don't change the panel (say what the design says and what the panel does).

## Checks, once each at the end
- your tests by name;
- `cargo test -p space_crystals --lib` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.
The panels' snapshot and the playtest docs must not move (tests only): if one does, report why.

## Running beside you
- **M13-B2**, the Cults' Blight Payload in the client, finishing: it adds `tests/hand_of_heaven.rs`, registered in `crates/game/src/command_ui/interface/tests.rs` beside yours (keep to your own line), and regenerates the panels' snapshot and the playtest docs (yours must not move: don't regenerate them).
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M14-R2: the Colonists research panels' client tests`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The panels' code, the sim, the generated files, the docs.**
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: each test's name and what it shows; any disagreement between the panel and the design; the checks (each, green or not).
