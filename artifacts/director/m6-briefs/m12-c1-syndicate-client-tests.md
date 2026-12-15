# Task M12-C1: the Syndicate's client leftovers: the labs' reasons, the grenade throw's indicator, the Guard's grey

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-abe07391a59deacab/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `systems/controls/hud.md > CommandIndicators` and `> Indicator assignments` (the thrown grenades' row); `core/tech_and_research.md > Research buttons`; each Syndicate lab's `> Research` in `factions/syndicate/structures/{optics_lab,chemical_plant,forge,null_chamber,orbital_command}.md`; `factions/syndicate/units/guard.md` (the EMP Grenade: its Vault gate and its rearming) and `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The labs' reasons.** The five labs' keys are tested (`crates/game/src/command_ui/interface/tests/syndicate.rs`, `each_research_expansion_keys_its_research_in_its_panels_order`), but of their greyed reasons only the Optics Lab's (a Tier 2 Tunnel; the level before). Add tests, beside those, of each other lab's greyed `Requires ...` reasons as the snapshot shows them (`tests/panels.snapshot.txt`: Refract and the others needing a Vehicle Assembly, an Aerospace Assembly or a Vault), each one going ready once the building stands, as the Optics Lab's test does with its Tunnel.
2. **The grenade throw's indicator** (`crates/game/src/command_ui/orders.rs`, the `ThrowGrenade` row: today Move's look and pointer, marked a placeholder): red as Attack Ground's, its indicator and its pointer Attack Ground's, for both grenades, per the design's row. Drop the placeholder mark. A test beside the other indicators' (`crates/game/src/command_ui/indicators/tests.rs`).
3. **The Guard's grey.** The Grenadier's R greyed while no selected Grenadier carries its grenade is tested (`syndicate.rs`, `r_is_greyed_while_no_selected_grenadier_carries_its_grenade`); the Guard's R greyed `No EMP grenade` (`command_ui/feedback.rs`) is not: add it, the same way.
4. **Generated files:** `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (the placeholders list loses the indicator's mark; anything else moving: say why); the panels' snapshot must not move.

## Checks, once each at the end
- your tests by name;
- `cargo test -p space_crystals --lib` and `cargo test -p space_crystals --test game` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **MC-1**, the comment rule's change-entry paths (`crates/sim/tests/design_citations/`, three sim comments); none of your files.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M12-C1: the Syndicate labs' reasons, the grenade throw's red indicator, the Guard's grey`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Refract, the disabled look and its timer** (the next phase), **the sim**, **other factions' panels**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the reasons tested (each lab, test names); the indicator (what changed, its test); the Guard's grey test; the generated files (what moved); the checks (each, green or not).
