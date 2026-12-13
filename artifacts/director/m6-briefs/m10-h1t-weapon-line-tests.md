# Task M10-H1t: the weapon lines with the real data (tests only)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a03c4f5a462cd4edf/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Arsenal researches Missile Weapons and Barrel Weapons, and the GDO's weapons follow them: `AttackAttrs::upgrade: Option<WeaponUpgrade { line, per_level }>` on each weapon (`crates/sim/src/defs/gdo/`), applied in `crates/sim/src/combat/upgrades.rs`:
- the bonus goes on the weapon copy's damage and on a falloff's floor;
- an area weapon's damage is its total;
- a projectile keeps the damage it was launched with;
- a defeated player's neutral units keep the research that raises their weapons (`economy::defeat::keeps_research`).

Unit tests cover the mechanism with test values. `crates/sim/tests/arsenal_research/` tests one real case, a Raptor's hit 14 → 16 (`weapons.rs`). This phase adds the other real cases, as tests only: **no code changes**. If a test shows the code wrong, stop and report it.

## The design (cite locations, never quote)
`factions/gdo/structures/arsenal.md > Research` (the lines, their weapons, `> Costs` with the per-level table, `> Not upgraded here`); `systems/combat.md` (AoEDamage: the bonus raises the total); `core/game_rules.md > On Defeat`; change entry 0594 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0594-gdo-arsenal-research.md`).

## Goal
Tests in a new `crates/sim/tests/arsenal_research/weapon_lines.rs` (one `mod` line in its `main.rs`; its helpers: `research()`, `queue()`, `completed()`, `spawn()`, …; give the GDO side power, as the others do). Measure `SimEvent::Hit`'s damage on targets with no armour, or compare against the same shot without the level. Each test shows one thing:
1. the Rocketman's area total rises by 4 at Missile Weapons 1, and its Target Lock missiles' too;
2. the Artillery Rig's total rises by 30 at Barrel Weapons 1;
3. the Twister's machine gun rises by 1 at Barrel Weapons 1, while its mines and the Drone Operator's drones stay unchanged;
4. a projectile in flight when a level completes hits with the damage it was launched with;
5. a Rocketman inside a Bunker fires with its line's bonus;
6. a defeated GDO player's neutral Raptor keeps its bonus, and still does after a save and load.

Commit after the first test passes, then amend after each.

## Checks, once each at the end
`cargo test --workspace --test sim_gdo_colonists -- arsenal_research::`; `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-J1b** (the Career Campus's research): `defs/research.rs`, `defs/gdo/` (the Campus, its techs), `command.rs`, `sim/gate/`, `sim/commands.rs`, `sim/producers/research.rs`, `testing.rs`, `testing/commands.rs`, the client's panels, `crates/sim/tests/campus_research/` and its line in `tests/sim_gdo_colonists.rs`, `docs/`. Keep out of their files. Yours is `arsenal_research/weapon_lines.rs` and one line of its `main.rs`.

## Commit
One commit, `M10-H1t: the weapon lines with the real data: area totals, Target Lock, mines and drones, projectiles, the Bunker, neutral units`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Tests only. A wrong number or behaviour in the code: stop and report it, with the test that shows it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the tests (names), each with what it shows;
- anything the tests found wrong in the code;
- the checks (each, green or not).
