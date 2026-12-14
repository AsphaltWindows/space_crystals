# Task MQ11a: the soak plays M11: the Propulsion Labs researches, the Grenadiers throw and are rearmed at a Vault

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Phases that read before they build run out of context.** The soak's files are long (`fight.rs` is over 1000 lines): read only the functions the map names, and build after each step.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build the tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7cf9e47b437030ed/target target && cargo build -p sc_sim --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The soak (`crates/sim/tests/pairings/soak/`) plays random four-faction fights through the real commands and checks the game's invariants, the books and the replays on many seeds. M11 added research and an ability it doesn't play yet:
- the **Propulsion Labs** researches Reinforced Airframes (three levels), Automated Rearming and Expanded Cargo Bay; the soak's GDO side has an Arsenal, a Career Campus and Advanced Mechanics (whose new one-offs, Reinforced Barrels and Advanced Minelaying, its random research already picks), but no Labs;
- the Syndicate's **Grenadier** throws a **Sonic Grenade** (R: `Command::Cast` with `AreaAbility::SonicGrenade` at a point within 4 GU, which the sim makes an `OrderKind::ThrowGrenade`): the burst slows every infantry unit in a 64 su circle for 80 frames, whoever owns it. It carries one, and it is rearmed in 80 frames while it is inside the Tunnel Network and its owner has a Vault (taking one of the Vault's two places). The soak's Syndicate side has two Grenadiers that never throw, and no Vault.

## The design (cite locations, never quote)
`factions/gdo/structures/propulsion_labs.md > Research`; `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`; `factions/syndicate/structures/vault.md`; `core/tech_and_research.md > Research > Shared Rules`.

## The map (line numbers on master, approximate)
- `crates/sim/tests/pairings/soak/fight.rs`: `EXTRAS` (line 48: each faction's added units and buildings; the GDO's labs at 55-57; the Syndicate's at 84); the labs matched as structures at about 326 and 903; the Cults' casts as the pattern for a cast at random (`sim.can_cast(player, &[o.id], AreaAbility::Suppress)` about line 311, and the cast given about 445-455 through `give(cast(..))`); the arms' cycles (`const`s at 100-123: `TRANSPORT_GAP`, `CARRIER_CYCLE` show how an arm paces itself).
- `crates/sim/tests/pairings/soak/labs.rs`: the GDO side's research ([`Labs`]: which labs research, at random, paid, some cancelled; the books' `paid`).
- `crates/sim/tests/pairings/soak.rs`: the `Tally` (line 197), its sum (about 287), its summary line (about 298) and the sweep's assertions that each counter is above 0 on its total (about 166).
- The sim's queries: `sc_sim::sonic_grenade::carries(&Object)`; the slow is a timed buff (grep `BuffEffect::Slow` in `crates/sim/src/buffs.rs` for how a unit's buffs are read); a held unit's rearm progress is `Held::service.grenade`.

## Goal, in this order (commit after each step)
1. **The Labs**: add a Propulsion Labs to the GDO side's extras and to the labs its research picks from, so its five technologies are queued at random, paid, some cancelled, like the others. The books must balance as they do for the others.
2. **The throws**: the Syndicate side's Grenadiers throw their Sonic Grenade at random at a point near enemy infantry within reach (through `Command::Cast`, refused throws counted and not issued, as the other arms do), now and then with a Shift-queued throw (`Command::Order` with `OrderKind::ThrowGrenade { at }`, queued) behind a move.
3. **The rearm**: give the Syndicate side a Vault (and whatever its Tunnel Network needs for it, if its start lacks it), and an arm that now and then sends a Grenadier that has thrown into the network and lets it out again, sometimes before its 80 frames are up.
4. **Counters**, in the `Tally`, its summary and the sweep's assertions, as the others are: Sonic Grenades thrown; infantry units slowed by a burst (each unit each burst); grenades rearmed at a Vault. The sweep asserts each is above 0 on its total when one of its games had a Syndicate side.
5. **Docs:** `docs/architecture/sim-scenarios-and-tests-systems.md`, where the soak is described: the Labs among the GDO's labs, the throws, the rearm arm, the new counters. Cite design locations; never quote them.

If the soak finds a fault in the sim (an invariant, the books, a replay or a save diverging), don't fix the sim: stop, commit what you have, and report the seed, the failing check and what you saw.

## Checks, once each at the end
- the soak by name (grep `fn` in `crates/sim/tests/pairings/soak.rs` for its test names);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M11-Q** (tests for four confirmed behaviours): `crates/sim/tests/carrier.rs`, `talon.rs`, `air/edge.rs`, `campus_research/`, `crates/sim/src/sim/holding/service/tests.rs`, `crates/sim/src/service_aboard.rs`, two comment lines of `crates/sim/src/tech_effects.rs`, and the generated `docs/playtest/placeholders.md`.
- **M11-C** (the client, being merged): `crates/game/`.
Keep out of their files.

## Commit
One commit, `MQ11a: the soak plays the Propulsion Labs' research and the Sonic Grenade, its throws and its Vault rearm`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (`crates/sim/src/`) beyond `testing/` support code: a fault the soak finds goes in your report.
- **The client**, **the design**, **the goldens** (none may move).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the Labs, the throws and the rearm arm: what each does in the soak;
- the counters' totals on the sweep;
- anything the soak found (seed, check, what you saw);
- the checks (each, green or not).
