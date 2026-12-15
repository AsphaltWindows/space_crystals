# Task M14-E4b: the Drone's mining per resource: the goldens, the docs, the checks (finishing M14-E4)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (rebased on master), seed your build cache from its idle one (built at nearly this code), and build, in the background:
`git cherry-pick a2006e6b0 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a5b503888b839c1b0/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What the commit has (tested: `sim_gdo_colonists`, `sim_economy`, `sim_movement`, the lib tests)
- **The Drone's mining per resource** (`factions/colonists/units/drone.md > Gathering`): `LoadDef::per_resource` (true for the Drone alone) and `LoadDef::ticks_for(amount, ratio)` (`crates/sim/src/defs/units/worker.rs`): a load's time is its size × the time per resource × the research's ratio, in integers, rounded up. A load's size and time are fixed at its first mining frame (`economy::gathering::step`, its `starting` list, about lines 245 to 275 of `crates/sim/src/economy/gathering.rs`), held in `GatherPhase::Mining { done, load: Option<MiningLoad> }` (`crates/sim/src/orders/state.rs`): `None` the plain full load (8 in 32), saved and hashed only when `Some` (`orders/state/hash.rs`).
- **The effects:** Plasma Drills, `Effect::Work` on the Drone with `Job::Mine` (× 25/32); Compact Storage, `Effect::Carry { kinds, extra: 2 }`, read by `TechEffects::carry`, with its arm in `ruleset/check.rs`. Tests in `crates/sim/tests/colonists_research/drone_mining.rs`; two older gathering tests moved to the new rule (`gathering_rules/loads.rs`, `gathering/depletion.rs`).
- **This changes existing play** for a Drone's load smaller than 8 (a patch running out): it now takes less time, and its `MiningLoad` is hashed. No computer player researches the two techs.

## Goal, in this order (amend the commit after each)
1. **The goldens** (`cargo test --workspace --test sim_golden`). Those where a Colonists Drone mines a patch below 8 may move. **Prove what moves before you re-bless:** with a throwaway edit that turns the Drone's per-resource rule off (its `per_resource` false, so that every load is the plain one, `load: None`, as before) and empties the two techs' effects, every golden must pass; if one still moves, find why before re-blessing anything. Undo the throwaway by editing, then re-bless only the goldens that move (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), naming each one's cause. A replay or save test that moves: the same way, naming the cause.
2. **Docs:** the module docs of `crates/sim/src/economy/gathering.rs` (they still say a last partial load takes the full 32 frames: it takes its size × the time per resource now); `docs/architecture/` where gathering, the mining phase and research effects are described (`grep -rln -E 'gathering|GatherPhase|Effect::Work|pick_up_ticks' docs/architecture`). Cite design locations (`factions/colonists/units/drone.md > Gathering`, `factions/colonists/structures/fusion_core.md > Research`, `factions/colonists/structures/structural_analyzer.md > Research`); never quote them. `systems/mechanics/gathering.md > Last load of a patch` still gives the full 32 frames: the Director has asked the Designer; don't cite that section for the Drone's time.
3. **The subject:** `M14-E4: Plasma Drills and Compact Storage; the Drone's mining time per resource` (without `WIP `), the message ending as it does.

## Checks, once each at the end
- `cargo test --workspace --test sim_gdo_colonists colonists_research::drone_mining`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M13-B2**, the Cults' Blight Payload in the client (`crates/game/src/`); none of your files. If you both touch a docs file, keep to your own paragraphs.
- The Director's merge gates, one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` kept in the subject, and report what is left, as a map for the next agent.

## Don't
- **The mechanics or the effects** (done and tested: change them only if a check shows a fault, and say so), **other workers' gathering**, **Field Catalysts**, **the panels**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the goldens (each re-blessed with its cause, and the proof; or none moved); any replay or save test; the docs; the checks (each, green or not).
