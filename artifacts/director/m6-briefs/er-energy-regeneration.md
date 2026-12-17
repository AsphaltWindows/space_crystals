# Task ER: max-energy researches raise energy regeneration by 25%

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from another worktree's and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a21147603e98a5e13/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- `systems/mechanics/energy_and_effects.md > Energy pools`: max-energy upgrades raise regeneration too: for every energy user, a research that raises a pool's MaxEnergy by 25% raises its regeneration by 25%, a general rule covering later users and upgrades too; today's energy users and their researches (Fervor, Power Cells, Psionic Resonance: 200 → 250); GDO and the Syndicate have none; the pool's own base rate (the Shrine's per-Recruit rate) is what rises, not timed boosts (Empowerment's +1 a second).
- `factions/cults/structures/temple.md > Fervor`, `factions/colonists/structures/fusion_core.md > Power Cells`, `factions/colonists/structures/psionic_amplifier.md > Psionic Resonance`, and the energy lines of the units they raise: the Disciple and the Prayer-mobile 0.5 → 0.625 a second; the Shrine 0.25 → 0.3125 a Recruit inside; the Transporter, the Shield Battery and the Psion 0.75 → 0.9375.
- `factions/syndicate/units/laser_battery.md > Placeholder stats`: its battery (capacity 100, 120 with High-Density Batteries; charge rate 5 a second): no energy user in the rule's sense.

## What is built (read only what each edit needs)
- `crates/sim/src/energy.rs`: the module doc (1 to 33: the def, the state, room from research, regeneration); `max_of` 60; `raised` 73 (the room a new object gets); `regenerate_object` about 147 to 166: the pool's maximum (`units(def.max)` plus `o.energy_raised`), `Regen { inside, serviced, boost: buffs::energy_bonus(o) }`, `pool.regenerate(def.refill, by)`; `step` 168.
- `crates/sim/src/pool.rs`: `per_tick` 39, `Regen` 54, `gain` about 119 to 127 (the rate by its `Refill`: `PerSecond`, `PerUnitInside` times the units inside, `Service`; the boost added), its test about 136.
- The researches: `Effect::Capacity { kinds, pool: PoolUse::Energy, points }` (`defs/research.rs` 671; `PoolUse` 750): Fervor (`defs/cults/research.rs` about 204 to 216: the Disciple, the Prayer-mobile, the Shrine, +50), Psionic Resonance and Power Cells (`defs/colonists/research.rs` about 218 to 240: +50 each), High-Density Batteries (`defs/syndicate/research.rs` 77 to 84 and 285: the Laser Battery's two forms, +20 of 100). The room is `Object::energy_raised` (hashed), given at the research's completion to the objects on the map and at creation to new ones (`sim/producers/research.rs` `give_tech`; `energy::raised`).
- Tests that name the three researches: `crates/sim/tests/psion.rs`, `shrine/empowerment.rs`, `cults_research/temple.rs`, `colonists_research/one_offs.rs`.
- Docs: `docs/playtest/m13.md` (Fervor), `docs/playtest/m14.md` (Power Cells about 103 to 110; Psionic Resonance about 157 to 161).

## Your calls, made (the Director's; technical)
- **The rule computed in one place, from the room research gave the pool**: a pool whose room from research is a quarter of its type's MaxEnergy (`o.energy_raised * 4 == units(def.max)`, exact in fixed point) regenerates its own rate 5/4 times; any other pool (none raised, or High-Density Batteries' 20 of 100) as now. Every energy user, today's and later ones, follows it with no code for a unit or a research, and no new state: it follows `energy_raised`, already hashed and saved. Its doc cites `systems/mechanics/energy_and_effects.md > Energy pools`.
- **The base rate only**: the factor scales the refill's rate (for the Shrine, each Recruit's) before the boost (`buffs::energy_bonus`: Empowerment's +1 a second) is added, unscaled. In integers, a tick's rate times 5 / 4 (2048 → 2560, 3072 → 3840, 1024 → 1280 a Recruit): exact. Where the factor goes in (a field of `Regen`, or the caller's) is yours; a `Service` refill (a tank's) is no energy: untouched.
- **The Laser Battery** keeps its charge rate with High-Density Batteries (its raise is 20%, and the design names no Syndicate energy user).
- **The goldens**: a game that completes Fervor, Power Cells or Psionic Resonance moves after it: re-record those once the sim's tests pass, one at a time (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`, `golden/main.rs` 12), each listed in your commit message with what moves it. Any other golden that moves is a finding: say which and why, and don't re-record it.

## Goals, in this order (commit after each; stop at the end of goal 2)
1. **The sim**: the rule, and tests from the design's checks: a Disciple regenerates 0.5 a second before Fervor and 0.625 after (over 16 ticks, exactly in units); under Empowerment after Fervor, 1.625; the Shrine 0.3125 a Recruit inside after Fervor; the Transporter and the Shield Battery 0.9375 after Power Cells; the Psion 0.9375 after Psionic Resonance; the Laser Battery's charge rate unchanged after High-Density Batteries; a def test over every research: the energy-pool raises that are a quarter of their kinds' MaxEnergy are exactly Fervor's, Power Cells' and Psionic Resonance's, on the six pools. A test of those researches that asserts a rate moves with the rule (its doc says why). Then `cargo test --workspace --lib` and the four test files' targets (`grep -n 'name = \|path = ' crates/sim/Cargo.toml`), fmt and clippy.
2. **The goldens and the docs**: `cargo test --workspace --test sim_golden`; the goldens that move re-recorded as above; the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`); the playtest guide's lines on the three researches (`docs/playtest/m13.md`, `m14.md`): their regeneration too; `cargo test --workspace --test sim_game design_citations`; fmt (`cargo fmt --all -- --check`) and clippy (`cargo clippy --workspace --all-targets -- -D warnings`).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, `shape.rs`, the Cults' unit defs, `sim/spot_work*`, `orders/enter.rs`, `network/paths.rs`, `sim/network/entries.rs`, and test files across `crates/sim/tests/`, among them `shrine/doors.rs`, `holding/`, `altar/`, `garrison/` and `research/doors.rs`) runs on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, amended after each goal, subject `ER: max-energy researches raise energy regeneration by 25%`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have (subject marked WIP) and report what is left, as a map for the next agent.

## Don't
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **A unit's numbers** (the defs' MaxEnergy and rates stay: the factor is the rule's), **the computer players**, **the movement**.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: where the rule lives and how it scales the rate; each test; the runs; the goldens moved (each, and why) and any that moved otherwise; the docs; fmt, clippy, the design citations; any gap.
