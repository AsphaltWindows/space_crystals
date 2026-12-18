# Task M19-B: batch-1 infantry damage, attack phases and upgrades, at 32 frames a second

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the switch to 32 frames a second, gathered (the switch, the values it missed, every test target re-timed: commits not yours, never amend them), seed your build cache and run the whole workspace once, in the background:
`git cherry-pick 104dad0b9..2429f46e6 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a883ad44f8f69f3b4/target target && cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/base_run.txt; grep -c FAILED target/base_run.txt`
(Thirteen commits; the combat tests' commit among them is a work in progress whose last part, names and messages, comes with the gathering.) Its failures are your base's, not yours (the goldens, that a later phase re-records, and any that the agent gathering the switch fixes beside you): keep `target/base_run.txt` to tell yours from them.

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

## Goals, in this order (amend your commit after each)
1. **The values**, as the table; each def's comments giving its numbers say the new ones (no history: never "was 10"); the defs' own tests that pin them, moved, citing the doc. `grep -rn` the old numbers in `docs/` and `crates/ai/` and say what you found (a playtest guide giving a unit's damage says the new one; the computer players' code is not yours).
2. **The design's checks as tests**, in a new `crates/sim/tests/infantry_damage.rs` registered in `crates/sim/tests/sim_combat.rs` (`infantry_toughness.rs` beside it is the model: its helpers and its style). Each unupgraded, its target's armour as built, a dummy being a unit with no armour that doesn't fight back:
   - single hits: a Peacekeeper's on a Militant takes 8 (dead in 6 hits); a Militant's on a Peacekeeper 3; a Gunner's on a Guard 13; a Guard's on a Militant 8, on a Peacekeeper 7, on a Rifle Legionnaire 8 off its 15 Shields first; a Sabre's on a Militant 12, on a Peacekeeper or a Guard 11;
   - rates on a dummy: a Peacekeeper 8 a second, 1.25 times a Militant's (4 every 0.625 s); a Guard 8 every 0.75 s; a Sabre 12 every 0.875 s; a Rifle Legionnaire and a Rifle Slinger 10 every 1.25 s; a Gunner 14 every 1.5 s; an Agent 5 every 0.875 s; a Recruit 3 every 0.75 s; a Psion 25 once a second, killing a Peacekeeper (75 HP, armour 1: 24 a hit) in 4 hits; a Rocketman one missile every 2.5 s; a Grenadier attacking a building a grenade every 1.5 s;
   - area: a Rocketman's missile gives a Militant wholly inside about 18 (three kill it), a Legionnaire its 15 Shields and about 26 HP, a building larger than the blast 100 before armour; a Grenadier's grenade gives a Militant wholly inside about 6, each of a clump inside about 6, a building larger than the blast 75 (each share from the unit's own area over the blast's, as `systems/combat.md > AoEDamage` says, then rounded to compare with the design's "about");
   - the Slinger (Missile): a salvo on an unarmoured aircraft 15, on one of PointArmor 1 12; its three missiles leave on three consecutive ticks; over the same time it deals about 2.3 times a Militant's damage to an unarmoured aircraft;
   - the phases: a Peacekeeper ordered to attack and to move after each shot walks about 0.69 s of each 1 s cycle; a Gunner stands still about 1.06 s of each 1.5 s cycle; a Sabre and a Recruit stand still about half of each cycle after the hit; a Grenadier can move again for the last half of each cycle; a Psion takes a Move order 0.3125 s after its swing lands, and swings again 1 s after the last;
   - upgrades: after Missile Weapons 3 a Rocketman's missile does 160 in all over its blast, about 29 to a light infantry unit wholly inside; after Explosive Weapons 3 a Grenadier's grenade 120 in all; after Gun Tuning 3 a Gunner hits for 23; after Energy Weapons 3 a Psion hits for 37.
   Each check's doc cites its design location. A check the design gives as "about" asserts the exact value the rule gives, and says the design's figure is rounded.
3. **The rest**: the full run (below); each failure not in `target/base_run.txt` is yours: a test the values move (a kill's tick, the shots to kill, a fight's winner, the HP left, a cycle's ticks): its expectation moved, checked by hand (the HP over the damage a hit; the cycle's ticks from the table), its doc saying why where it gives the numbers; a failure the values don't explain is a fault: report it. **The goldens** (`sim_golden`, the library's golden test, the client's replays) are a later phase's, after yours: leave them failing.

## Checks, once each at the end
- The full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep FAILED target/full_run.txt`: only the failures of `target/base_run.txt`, the goldens among them.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
The agent gathering the switch fixes, in its own worktree, tests that fail when the switch's commits are put together, and comments at 16: edit no test that isn't failing for your values. Two investigations of tests ignored at 32 run in their own worktrees: leave every ignored test as it is. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit of your own on top of the gathered ones, subject `M19-B: batch-1 infantry damage, attack phases and upgrades`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Make it once goal 1 is done, then amend it after each goal (`git commit --amend`: amending your own commit is allowed and expected; never a new commit). When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (speeds, ranges, sight, HP, costs, projectile speeds: other phases'), **any rule**, **the movement**, **the client's code**, **the computer players' code**. The Gunner's two dodging checks need the new speeds: another phase's.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the values (any def built from one; what `docs/` and `crates/ai/` held); your tests (each group, green or not); the tests the values moved (each, why); any fault; the checks (each, green or not); any gap.
