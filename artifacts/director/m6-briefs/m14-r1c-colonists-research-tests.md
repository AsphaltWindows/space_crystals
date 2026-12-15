# Task M14-R1c: the Colonists' research: two tests, the goldens, the docs, the checks (finishing M14-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phases did the rest: you have their map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **While a cargo run is going, end your turn without any hand-back: its notification wakes you.** One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit (already rebased on master), seed your build cache from the earlier phase's (idle, built at this code), and build, in the background:
`git cherry-pick 5de0fbbd2 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a2c6f1064b6eac12c/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
The Colonists research at six buildings: 29 techs (six level lines of 3, eleven one-offs), the weapon and armour bonuses of the lines, the buildings' research lists and panels. The earlier phases (M14-R1 and R1b, commit `5de0fbbd2`, now yours) did all of it but the end; **done and passing**:
- The build. `Tech::ALL` and `Techs` sized 96; Stasis Shield at 94 (the Fusion Core's last), Wideband Sensors at 95 (the Relay Array's second); the pinning test covers them. `cargo test -p sc_sim --lib -- research colonists augmentation` passes.
- The client: the six buildings use `RESEARCH_TEMPLATE` (a Structure base and X Cancel Upgrade, `crates/game/src/command_ui/interface/templates/colonists.rs`; keep it, a later phase builds on it); `cargo test -p space_crystals --lib` passes; the panels' snapshot and `docs/playtest/controls.md` regenerated (only the six buildings' lines moved).
- The def test `every_kinds_lines_and_amounts` (`crates/sim/src/defs/colonists/research.rs`), the coverage table.
- Sim tests in `crates/sim/tests/colonists_research/main.rs` (registered in `crates/sim/tests/sim_gdo_colonists.rs`): four pass (Adaptive Suits 1 queued, paid and completed; Level 2 refused until Level 1; Adaptive Plating 1 on a Drone and a Demolisher, before and after; a Lancer's Energy Weapons 1).

**Two tests fail**, both in that file, both wrong in the test, not the code:
1. `energy_weapons_1_gives_a_demolisher_7_a_hit_and_21_at_full_ramp`: its target, a player 2 Storage, has 1 point of armour, so the baseline reads 5 and 17 instead of 6 and 18. Use a target without armour (or add its armour back), so the test shows 6 and 18 before and 7 and 21 after.
2. `a_wardens_torpedo_gains_10_in_all_a_level`: its totals (43.3, 38.8, 0, 0) show its Recruits die at 40 HP, so the hits are capped or lost. Use targets with HP to spare (structures, or a shielded unit), count only the blast's tick, and aim again between levels.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/structures/README.md > Upgrade Layout`; the units' upgrade lines (grep `Upgrades per level` in `factions/colonists/units/demolisher.md` and `warden.md`). The Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/` `0655-*`, `0659-*`, `0660-*` (find the names with `ls`).

## Goal, in this order (amend the commit after each step)
1. **The two tests** as above, then the one the earlier phase left: units made before and after a level alike (a Warden made before Antimatter Generators 1 and one made after it hit alike). `cargo test -p sc_sim --test sim_gdo_colonists colonists_research`.
2. **Goldens:** a game with one of the six buildings now holds its idle queue engine, which the state hash includes, so such a golden may move. Prove it before you re-bless: with a throwaway edit of `ProductionCapability::hash` (`crates/sim/src/production.rs`) hashing the six kinds' production as `None::<Production>`, every golden must pass (`cargo test -p sc_sim --test sim_golden`). Undo it by editing, re-bless only those that failed without it (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), and check with `git diff --stat` that only those files moved. One that fails with the throwaway too: report it, don't re-bless it.
3. **The computer player:** say whether it researches any of the new techs (`grep -rn -E 'Tech::|research' crates/ai/src | grep -i -E 'colonist|fusion|structural|exophysics'`); don't change it.
4. **Docs:** `docs/architecture/` where the research lines and buildings are listed (`grep -rln -E 'ResearchLine|research building' docs/architecture`): add the Colonists' six buildings and lines as the other factions' are. Cite design locations; never quote them.
5. **The commit:** amend it, its subject `M14-R1: the Colonists' research lines and techs, and their weapon and armour bonuses` (without `(WIP)` and without any line about a stopped build), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (the bonuses' new comments cite design locations: a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M13-RB merged just before you** (one rule for every faction's research keys; `PanelCommand::Researching` is gone). The panels' snapshot and `docs/playtest/controls.md` in your commit were generated before it, so once your build passes, regenerate both (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`; `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) and check with `git diff --stat` and a grep of the diff that only the six Colonists buildings' lines differ from master. Never edit generated files by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The effects of Shield Generators and the eleven one-offs**, the Observer's sight and detection, the Psion's energy (later phases), **the panels' own work** beyond `RESEARCH_TEMPLATE`, **the computer player**, **refined-resource costs**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the two tests' fixes, and any fault the tests found in the code (with its fix);
- the Warden's before-and-after test;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the docs;
- the checks (each, green or not).
