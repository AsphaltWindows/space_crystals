# Task M19-Bb: batch-1 infantry damage, attack phases and upgrades, at 32 frames a second (the second part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the switch to 32 frames a second, gathered (thirteen commits, not yours, never amend them), and M19-B's work in progress (the fourteenth, yours to amend), seed your build cache from its worktree (with its `target/base_run.txt`, the gathered chain's failures before the values) and build every target, in the background:
`git cherry-pick bb9df48eb..d55920d8b c7e3f2c40 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad083ec8e6f1b5919/target target && cargo build --workspace --all-targets 2>&1 | grep -E '^(error|warning)' -A9 | head -80`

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
- **Goal 1 done**: the twelve defs hold the table's damage, phases (`secs(n / 32.0)`), upgrades, the Grenadier's 48 su and the Slinger (Missile)'s HitInterval of one tick; the Shielded Peacekeeper takes the Peacekeeper's unit, the Slinger (Rifle) the Rifle's weapon. Not done: `grep -rn` the old numbers in `docs/` and `crates/ai/`.
- **Goal 2 written, never compiled**: `crates/sim/tests/infantry_damage.rs` (eight tests: single hits, rates on a Field Engineer as the dummy, the Psion's kill in 4 hits, the blasts' shares on a Militant, a Legionnaire and an Arsenal, the Slinger's salvo and its ratio, standing still per phase, the upgrades at level 3), registered in `sim_combat.rs`. Its guesses to check against the code and the rule: `SpawnAt::Tile`, `OrderKind::AttackGround`, the Arsenal at tile (8, 3), centre (576, 256), id 3 in the Rocketman's test, the `mobility` tick offsets, the Legionnaire's area.
- **Goal 3, the library's tests**: moved by hand and green but for the last edits, not run since (the Recruit's and the Militant's phases, `combat/attack_speed.rs`' share-out rows, `augmentation/tests.rs`, the Target Lock's tests (a lock at 96, then 8 + 3, the cycle 80), `orders/tests/air.rs` (the Guard's shots at 6, 30, 54), the research and def tests). `orders/tests/leash.rs`: its cap raised from 400 to 800 ticks on a guess (the Guard needs 11 hits, 24 ticks apart): derive it. `combat/phases/tests/tail_disjointed.rs`' two tests at lines 135 and 172 fail: they use a `FIRING` of `secs(0.25)`, the Gunner's old Firing.
- **The integration targets not started**: the full run against `target/base_run.txt`; expected to move: `tests/combat_phases.rs` (the Peacekeeper's period 34 and the Guard's 48, the ticks it may move), `gunner.rs`, `combat_damage.rs`, `combat_duel.rs`, `infantry_toughness.rs` (`GUARD_DAMAGE` 18, now 8), `slinger.rs`, `shields.rs`, `warden.rs`, `approach.rs`, `cults_combat.rs`.
- **`target/base_run.txt`** (the chain before the values): 80 failures: the 67 goldens, the library's golden, the client's playback and its old replay, and six the gathering fixes beside you (the Hand of Heaven's three hull tests, `design_citations`' history check, and the like): none of them yours.

## Goals, in this order (amend your commit after each)
1. **It builds**: `infantry_damage.rs` compiled, each check against the rule (`systems/combat.md`, the table), never against a run's output; then its tests green.
2. **The library**: `cargo test --workspace --lib --no-fail-fast`: only its golden fails. `tail_disjointed.rs`' two tests: where a test checks the mechanism (a shot locked as Firing starts misses a unit that moves its radius off by Firing's end), give its attacker a weapon of its own with the Firing it needs, the Gunner's numbers no longer in it; where it checks the Gunner itself, it checks the design's Gunner (`systems/units.md > Infantry relationships > Phase splits`: walking unaugmented infantry can't dodge it): a walking Militant is hit by every shot. `leash.rs`' cap from its rule.
3. **The rest**: the full run; each failure not in `target/base_run.txt` is yours: a test the values move (a kill's tick, the shots to kill, a fight's winner, the HP left, a cycle's ticks): its expectation moved, checked by hand (the HP over the damage a hit; the cycle's ticks from the table), its doc saying why where it gives the numbers; a failure the values don't explain is a fault: report it. `docs/` and `crates/ai/`: the old numbers (`grep -rn`), a playtest guide's moved. **The goldens** stay failing: a later phase's.

## Checks, once each at the end
- The full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep FAILED target/full_run.txt`: only the failures of `target/base_run.txt`, the goldens among them.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
The agent gathering the switch fixes, in its own worktree, tests that fail when the switch's commits are put together, and comments at 16: edit no test that isn't failing for your values. Two investigations of tests ignored at 32 run in their own worktrees: leave every ignored test as it is. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit of your own, M19-B's, on top of the gathered ones, subject `M19-B: batch-1 infantry damage, attack phases and upgrades` (drop `WIP ` once the checks are green). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Amend it after each goal (`git commit --amend`: amending your own commit is allowed and expected; never a new commit). When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (speeds, ranges, sight, HP, costs, projectile speeds: other phases'), **any rule**, **the movement**, **the client's code**, **the computer players' code**. The Gunner's two dodging checks need the new speeds: another phase's.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the values (any def built from one; what `docs/` and `crates/ai/` held); your tests (each group, green or not); the tests the values moved (each, why); any fault; the checks (each, green or not); any gap.
