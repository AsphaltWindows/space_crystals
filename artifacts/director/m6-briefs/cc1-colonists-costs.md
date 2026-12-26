# Task CC1: the Colonists' costs in their refined resources; the Hand of Heaven's 10 s

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Colonists' costs in their refined resources (Alloys, Essence, Flux), plus two build times. The design docs are the spec; read each section named.
- **Buildings** (`factions/colonists/economy.md > Warp In > Constructs List`, its table and its Resource types paragraph; the Warp In lines of `factions/colonists/structures/{exophysics_engine,fusion_core,relay_array,navigation_spire,psionic_amplifier,structural_analyzer}.md`):
  - Charge the table's costs.
  - The Bio Portal's Warp In is 100 Space Crystals (30 s).
  - The refineries cost Space Crystals only.
- **Portal upgrades** (`factions/colonists/structures/README.md > Portal Upgrade Line`; `heavy_portal.md`, `star_portal.md`): the Bio Portal's V (to Heavy Portal) costs **100 Alloys** and no Space Crystals; the Heavy Portal's upgrade to Star Portal costs **100 Essence**. A cancelled portal upgrade is **refunded in full, in its own resource**.
- **Units** (the cost lines of `factions/colonists/units/{observer,transporter,demolisher,talon,psion,carrier}.md`; the unit lists of `factions/colonists/structures/{robo_portal,heavy_portal,star_portal,bio_portal}.md`): charge them at their portals. The Psion and the Carrier cost no Space Crystals. The Demolisher costs 100 Space Crystals + 150 Alloys and takes 25 s.
- **Research level lines** (`factions/colonists/structures/README.md > Upgrade Layout`; the research cost lines of `fusion_core.md`, `exophysics_engine.md`, `structural_analyzer.md`):
  - Level 1 costs 100 Space Crystals.
  - Level 2 costs 100 Space Crystals + 100 of the building's resource (Essence at the Fusion Core; Alloys at the Exophysics Engine and the Structural Analyzer).
  - Level 3 costs that + 100 Flux.
  - The times are unchanged (60 / 75 / 90 s). The one-offs keep 150 Space Crystals, 60 s.
- **The rules for every multi-resource cost**:
  - each resource is deducted;
  - the button is unavailable without enough of every one;
  - the 75% cancel refund (rounded down) applies to each resource, while a full refund stays full in every resource.
- **The Transporter's Unit Prerequisite** gains a Fusion Core (`factions/colonists/units/transporter.md`; `robo_portal.md`): its E stays greyed until a Relay Array and a Fusion Core both stand, like the Shield Battery's two. The Observer still needs a Relay Array alone.
- **The Hand of Heaven** takes 10 s at the Junkyard (`factions/cults/units/hand_of_heaven.md`, Cost).
- **One test to rewrite**: `crates/sim/tests/hand_of_heaven/verification.rs`'s `a_direct_artillery_rig_shell_kills_a_fresh_one` (~320) is ignored. The design settled it (`factions/cults/units/hand_of_heaven.md`, the MaxHP note): an unupgraded direct shell leaves it at about 14.5 HP, and a shell with Barrel Weapons level 1 kills it. Rewrite it to claim both and un-ignore it.

The banks already hold all five resources: `player.rs` `pay`/`refund` take a `Price`, and production entries have `flux`/`alloys`/`essence` accessors (`sim/producers.rs` ~116). Construction (the Beacon's Warp In), stage upgrades (`sim/stage_upgrades.rs` ~108, Space Crystals and Supplies only) and research (`defs/research.rs` ~583, `cost` and `supplies`) may need the other resources too. Use the existing `Price` path everywhere rather than adding a second one. Data stays in the Rust def modules.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the economy and Colonists tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a65380b6e94ec848e/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/colonist|economy|refund|price|research|warp|upgrade|portal/)' > target/cc1_base.txt 2>&1`

## The map
- **Defs**: `crates/sim/src/defs/colonists/` (structures and units; `structures/bio_portal.rs`, `heavy_portal.rs`, `fusion_core.rs`, …), `defs/structures/production.rs` (`Recipe`), `defs/research.rs`, `defs/cults/` (the Hand of Heaven's production entry at the Junkyard).
- **Paying and refunds**: `crates/sim/src/economy.rs` (`Refund`), `economy/price.rs` (`Price`), `player.rs`, `sim/producers.rs`, `sim/stage_upgrades.rs`, `sim/builds*.rs`, `sim/construction.rs`, `sim/upgrades.rs`, the research producer `sim/producers/research.rs`, and the gate's rejections `sim/gate/`.
- **The client**: the command panel and its buttons' availability and tooltips are in `crates/game/src/command_ui/`; the resource bar is `hud/resources.rs`. A greyed button and its tooltip must show every resource a cost needs.
- **Tests**:
  - `crates/sim/tests/` (`autotests = false`; programs listed in `crates/sim/Cargo.toml`), and the def modules' unit tests that assert placeholder costs.
  - Goldens: `sim_golden`. A Colonists golden may move with the costs: re-record with `SC_BLESS=1`, check green without it, and check the re-recorded golden's scene checks still hold. If a golden can no longer afford what it builds, give its player the resources in its setup, saying so in a comment, rather than dropping a build.
  - The AI (`crates/ai`) may need the refined resources to plan Colonists builds; if an AI test fails, report it rather than tuning the AI.

## Your goals, in this order (one commit of your own, `CC1: the Colonists' costs in their refined resources; the Hand of Heaven's 10 s`, amended after each)
1. **The base**: your first command's output.
2. **The multi-resource rules** in every place a Colonists cost is paid: construction (Warp In), portal upgrades, unit production and research. That covers the deduction, the availability check and the refunds (75% per resource rounded down, and the full refund of a cancelled portal upgrade in its own resource). Unit tests on the rules.
3. **The amounts**: every cost above, the Bio Portal's 100, the Demolisher's 25 s, the level lines, the Transporter's two prerequisites, the Hand of Heaven's 10 s. Update the def modules' tests that assert them.
4. **Verification as tests** (sim, and client where it's the client's):
   - (a) Energy Weapons Level 2 is unavailable without 100 Essence, even with plenty of Space Crystals;
   - (b) Adaptive Plating Level 3 deducts 100 Space Crystals, 100 Alloys and 100 Flux;
   - (c) the Bio Portal's V costs 100 Alloys and no Space Crystals, and cancelling it gives the 100 Alloys back;
   - (d) a Demolisher costs 100 + 150 Alloys and takes 25 s;
   - (e) a Psion costs no Space Crystals;
   - (f) a cancelled Warp In of a multi-resource building refunds 75% of each resource, rounded down;
   - (g) the Transporter's button is greyed with a Relay Array alone and available once a Fusion Core also stands;
   - (h) the client's greyed button and tooltip name every resource the cost lacks.
5. **The Hand of Heaven's test**: rewritten and un-ignored, as above.
6. **What moved**: re-stage the tests and goldens the costs move, keeping each claim.
7. **Docs**: `docs/architecture` where the paying is described (find it with grep), and `docs/architecture/placeholders.md` regenerated if a placeholder cost was settled. It is generated: find the generator from its header.
8. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line other than the generated `placeholders.md`.

## Running beside you
Other agents work on master in their own worktrees: **R4** (client drawing order and picking: `coords.rs`, `sprites/`, `selection/pick.rs`, the render tool); **AIM1** (aiming turret then hull, range along the line of fire, the approach look-ahead: `shape.rs`, `combat/`, `orders/approach.rs`, `orders/aim.rs`, many combat and movement tests, goldens); **TN1** (Tier 2+ Tunnel pairs: `network*`, `sim/network/`, the Syndicate's tunnel tests). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- where the `Price` path was extended;
- the amounts set;
- the tests added;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: any cost or time the docs above don't set (the other factions, the one-offs' placeholders, the Demolisher's combat numbers), the AI's tuning, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- where the `Price` path was extended;
- the amounts;
- the tests added;
- what moved;
- the goldens, and the checks.
