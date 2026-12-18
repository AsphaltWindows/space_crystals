# Task M19-Bc1b: the tests batch-1 infantry's new damage and attack phases move, in sim_combat, sim_cults, sim_air, rules, tuning (the second part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the switch to 32 frames a second, gathered (thirteen commits), then the infantry's values (`WIP M19-B: ...`, the fourteenth; not yours, never amend it), then M19-Bc1's work in progress (the fifteenth, yours to amend), each with its own cherry-pick, seed your build cache from M19-Bc1's worktree (with M19-B's `target/base_run.txt`, the chain's failures before the values, and its `target/pan.sh <target>`, which prints each failing test's file:line and its left and right) and run your targets, in the background:
`git cherry-pick bb9df48eb..d55920d8b && git cherry-pick 94b6691e6 && git cherry-pick 3e1bf05e9 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1b18d1fb9a70f04d/target target && cargo test --workspace --test sim_cults --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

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

## What M19-B left you (its commit, `WIP M19-B: ...`)
- **Done**: the twelve defs' values; the library's tests (only its golden fails); `crates/sim/tests/infantry_damage.rs`, its nine tests green; `tests/combat_phases.rs` moved by hand, not run since (the Peacekeeper's period 32, its shots at 7, 39, 71, 103; the Guard's 11 hits every 24 ticks, the last at 246).
- **How the engine counts a unit's moves** (from `combat/phases.rs`): the movement step runs before the attack step, so a unit also moves in the tick its next Aim begins: it moves for Reload + 1 ticks and stands still for Cooldown ticks after a hit. A single-target attack emits `Attacked`; a projectile weapon emits `ProjectileLaunched`.
- **Your targets' failures** from its first whole run (some fixed since; your first run is the truth): see `target/full_run.txt`. Each is yours unless it is in `target/base_run.txt`.
- **Running beside you**: Another agent moves the tests of `sim_syndicate`, `sim_gdo_colonists`, `sim_construction`, `sim_game` and the client (`game`) in its own worktree: edit no file of theirs.

## What M19-Bc1 left you (its commit, `WIP M19-Bc1: ...`)
- **Green**: `sim_combat`, `rules`, `tuning` (their old replay the goldens' phase's). Its notes: `target/pan_c.txt` (`sim_cults`' failures, each file:line and left and right), `target/pan_a.txt` (`sim_air`'s).
- **Edited, not run**: `garrison/fire.rs` (`sim_air`: a Recruit's gap 20, inspired 16 then 20; a Gunner's 14 a shot): run it first (`cargo test --workspace --test sim_air garrison`).
- **`sim_cults` left**, each from the values, each to check by hand before editing: `altar/orders.rs` 64, 120, 148, `augmentation/stats.rs` 76, `cathedral/disciple.rs` 57 (the stats' third field is the Firing in ticks: the Recruit with both augmentations 4, the Militant with Constitution 2, the Recruit with Metabolism 3: each from the table and `factions/cults/augmentation.md`' attack speed); `prayer_mobile/inspire.rs` 153 (the gap from the Militant's new cycle and Inspire's speed); `prayer_mobile/suppress.rs` 155 (the Rocketman's fire tick 158, from its 8 / 3 / 8 / 61); `cults_combat.rs` 89 (a Peacekeeper kills a Militant in six hits of 8; check who hits whom in the test, then the doc's numbers after it); `bastion/hull.rs` 44 (a Militant's 4 on the Bastion's armour and facing); `gunner.rs` 144, 180, 233, 261, 287, 323, 352 (the first shot at tick 21, then every 48). Two of the Gunner's scenes (a unit leaving the spot during Firing, a unit walking across the line, about 233) were built on its old Firing of 0.25 s: where a scene checks the mechanism (a shot locked as Firing starts misses a unit that moves its radius off by Firing's end), give its attacker a weapon of its own with the Firing it needs, as the library's `combat/phases/tests/tail_disjointed.rs` now does; where it checks the Gunner, it checks the design's (walking unaugmented infantry can't dodge it).
- **Not yours**: the Hand of Heaven's three hull tests fail in your base and are fixed in another commit; leave them.

## Goals, in this order (amend the fifteenth commit after each module; never a new commit)
1. **`garrison`, then `sim_cults` green**, as above, each value by hand from its rule.

## Checks, once each at the end
- Your targets whole: `cargo test --workspace --test sim_combat --test sim_cults --test sim_air --test rules --test tuning --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: only failures of `target/base_run.txt` (the goldens', the old replay's, the Hand of Heaven's three). Then drop `WIP ` from the fifteenth commit's subject.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another agent moves the tests of `sim_syndicate`, `sim_gdo_colonists`, `sim_construction`, `sim_game` and the client (`game`) in its own worktree: edit no file of theirs. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
Your one commit: the fifteenth, M19-Bc1's (`M19-Bc1: <what you moved>`; never amend the fourteen under it), amended as you go (`git commit --amend`: amending your own commit is allowed and expected; never a new commit). Its message ends with:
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
At most 12 lines: each module (green or not; the tests moved and why, in a few words); any fault; the checks, each green or not; your commit's hash.
