# Task M19-Bc2b: the tests batch-1 infantry's new damage and attack phases move, in sim_construction, sim_game, game (the second part), and the docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take seventeen commits in one cherry-pick: the switch to 32 frames a second (thirteen), what the switch's commits needed together (the fourteenth), the infantry's values (the fifteenth), the combat, air and Cults tests moved (the sixteenth) and M19-Bc2's work in progress (the seventeenth, `M19-Bc2: ...`, yours to amend; never amend the sixteen under it). Seed your build cache from M19-Bc2's worktree (with its `target/base_run.txt`, the chain's failures before the values, its `target/first_run.txt` and its `target/pan.sh <target>`, which prints each failing test's file:line and its left and right) and run your targets, in the background:
`git cherry-pick bb9df48eb..8ddd3998d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af6758ab671ef5808/target target && cargo test --workspace --test sim_construction --test sim_game --test game --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`systems/units.md > Infantry relationships`: its Damage per shot, Area damage per shot and Phase splits (the table, in seconds, each a multiple of 1/32 s). Each unit's own doc, for its Damage and its upgrade per level: `factions/gdo/units/peacekeeper.md`, `rocketman.md`; `factions/syndicate/units/agent.md`, `grenadier.md`, `guard.md`; `factions/colonists/units/legionnaire_sabre.md`, `legionnaire_rifle.md`, `slinger_missile.md`, `slinger_rifle.md`, `psion.md`; `factions/cults/units/recruit.md`, `militant.md`, `gunner.md`. `systems/combat.md > AoEDamage` (a unit's share of a blast), `systems/mechanics/multi_hit_attacks.md` (HitInterval, FiringDuration). Read only the lines each edit needs (`grep -n 'Damage\|Upgrades per level' <doc>`).

## The values (balance values to playtest: never change one to make a test pass)
Phases in 32nds of a second, Aim / Firing / Cooldown / Reload (the cycle). Each phase written through `secs` from its 32nds (`secs(22.0 / 32.0)`), never as a rounded decimal (the docs' 0.094 is 3/32).
| Unit | def (`crates/sim/src/defs/`) | Damage | Phases (cycle) | Upgrade a level |
|---|---|---|---|---|
| Peacekeeper | `gdo/units/peacekeeper.rs` | 10 to **8** | 4 / 2 / 4 / 22 (1 s) | +1, as built |
| Rocketman | `gdo/units/rocketman.rs` | 40 to **100** total over its AoERadius of 32 su (as built); its Target Lock's missiles alike | 8 / 3 / 8 / 61 (2.5 s); its locked missiles alike | +4 to **+20** total, both missiles |
| Agent | `syndicate/units/agent.rs` | 5, as built | 3 / 2 / 2 / 21 (0.875 s) | as built |
| Grenadier | `syndicate/units/grenadier.rs` | 100 to **75** total; its radius 40 to **48 su**; the EMP Grenade as built | 4 / 3 / 17 / 24 (1.5 s) | +10 to **+15** total |
| Guard | `syndicate/units/guard.rs` | 18 to **8** | 3 / 2 / 7 / 12 (0.75 s) | +2, as built |
| Legionnaire (Sabre) | `colonists/units/sabre_legionnaire.rs` | 15 to **12** | 5 / 4 / 14 / 5 (0.875 s) | +2, as built |
| Rifle: Legionnaire and Slinger | `colonists/units/rifle_legionnaire.rs` (the Slinger (Rifle)'s, `slinger_rifle.rs`, takes it: check) | 10, as built | 10 / 2 / 14 / 14 (1.25 s) | +1, as built |
| Slinger (Missile) | `colonists/units/slinger_missile.rs` | 6 to **5** a missile, HitCount 3 | 3 / 3 / 4 / 22 (1 s); its HitInterval 1/32 s, one tick | +1 a missile, as built |
| Psion | `colonists/units/psion.rs` | 30 to **25** | 5 / 4 / 10 / 13 (1 s) | +3 to **+4** |
| Recruit | `cults/units/recruit.rs` | 3, as built (unaugmented) | 4 / 4 / 12 / 4 (0.75 s); augmentation's attack speed on top, as built | as built |
| Militant | `cults/units/militant.rs` | 4, as built | 4 / 2 / 4 / 10 (0.625 s) | +1, as built |
| Gunner | `cults/units/gunner.rs` | 16 to **14** | 18 / 2 / 14 / 14 (1.5 s) | +2 to **+3** |
A def built from one of these (`grep -rn '\.\.PEACEKEEPER\|\.\.GUARD\|\.\.MILITANT\|\.\.RIFLE' crates/sim/src/defs | head`; a Recruit firing the Militant's attack from a Garrison or Bastion, the Shielded Peacekeeper) takes its numbers as its own doc says: check each.

## What M19-B left you (its commit, `M19-B: ...`)
- **How the engine counts a unit's moves** (from `combat/phases.rs`): the movement step runs before the attack step, so a unit also moves in the tick its next Aim begins: it moves for Reload + 1 ticks and stands still for Cooldown ticks after a hit. A single-target attack emits `Attacked`; a projectile weapon emits `ProjectileLaunched`.

## What M19-Bc2 left you (its commit, the seventeenth)
- **Green**: `sim_syndicate`, `sim_gdo_colonists`.
- **Edited, not run since**: `sim_construction`: `cults_research/amounts.rs` (the Gunner's +3 a level), `research/retroactive.rs` (Firing + 1), `structures.rs` (a run to 1200, hits of 7, 50..=51, a plate's 6 × 15), `repair/regeneration.rs` about line 61 (a run of 200 ticks, not 320: the Hideout would die of the sixth blast); `sim_game`: `arena/start.rs` 168 (+20). Check each by hand from its rule as you make it green.
- **Not started**: the client's (`game`) five: a grenade in `combat`, a shield bar, `shots_hits_deaths`, a conversion's mid-attack case, `rocketman_ui`'s shift-right-click (the client's golden replay is in `target/base_run.txt`: not yours).
- **Not yours**: `production/stalls.rs`' random game and `cults_combat.rs`' Gunner backing off: another agent's, beside you. `design_citations` passes on your base.

## Goals, in this order (amend the seventeenth commit after each target; never a new commit)
1. **`sim_construction`, `sim_game`, then `game` green**, each moved value by hand from its rule (the HP over the damage a hit; the cycle's ticks from the table; a blast's share from the unit's area over the blast's), its doc saying why where it gives the numbers; a failure the values don't explain is a fault: report it, never loosen a test.
2. **The rest**: `docs/` and `crates/ai/`: the old numbers (`grep -rn`; a playtest guide giving a unit's damage or phases says the new ones; the computer players' code is not yours: report what it holds); `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Checks, once each at the end
- Your targets whole: `cargo test --workspace --test sim_syndicate --test sim_gdo_colonists --test sim_construction --test sim_game --test game --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: only failures of `target/base_run.txt` (the goldens' and the old replay's) and the other agent's `production::stalls` random game. Then drop `WIP ` from the seventeenth's subject if it has it.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another agent, in its own worktree on the same seventeen commits, fixes `cults_combat.rs`' Gunner backing off and looks into `production/stalls.rs`' random game: edit neither file. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
Your one commit: the seventeenth, M19-Bc2's (`M19-Bc2: <what you moved>`), amended as you go (`git commit --amend`: amending your own commit is allowed and expected; never a new commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (speeds, ranges, sight, HP, costs, projectile speeds: other phases'), **any rule**, **the movement**, **the client's code**, **the computer players' code**. The Gunner's two dodging checks need the new speeds: another phase's.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: each module (green or not; the tests moved and why, in a few words); any fault; what `docs/` and `crates/ai/` held; the checks, each green or not; your commit's hash.
