# Task MQ12a: the soak: the Syndicate side researches, refracts and throws EMP grenades

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); the soak by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa12ba328f8bea155/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The soak (`crates/sim/tests/pairings/soak/`) plays random four-faction fights through the real commands and checks the game's invariants, the books and the replays on many seeds. Only its GDO side researches. The Syndicate's research is now complete in the sim: five labs (the Optics Lab, the Chemical Plant, the Null Chamber, the Forge, the Orbital Command), their lines and one-offs, and Refract, a self-cast of the Shadebringer, the Phantom and the Assault Bike gated by the Optics Lab's Refract technology. The Guard's EMP Grenade, gated by a Vault, disables the vehicles in its burst for a time. The soak plays none of it.

## The design (cite locations, never quote)
`factions/syndicate/structures/optics_lab.md`, `chemical_plant.md`, `null_chamber.md`, `forge.md`, `orbital_command.md` (each `> Research`); `factions/syndicate/units/shadebringer.md`, `phantom.md`, `assault_bike.md` (`> Refract`); `factions/syndicate/units/guard.md > EMP Grenade (ability)`; `systems/mechanics/disabled.md`; `core/tech_and_research.md > Research > Shared Rules`, `> Tech Gates`.

## The map (line numbers on master, approximate)
- `crates/sim/tests/pairings/soak/labs.rs`: the research ([`Labs`]): which labs research, at random, paid, some cancelled, the grant of its means on a side's first step, the books' `paid`; **line 89 returns for every faction but the GDO**. The Riot Shield presses there are the pattern for a press a tech gate refuses (counted, not issued).
- `crates/sim/tests/pairings/soak/fight.rs`: `EXTRAS` (line 52; the Syndicate's at about 84: Guards, Grenadiers, Assault Bikes, a Vault); the labs matched as structures at about 340 and 922 (a match listing the GDO's lab kinds); `Labs::granting` at 231.
- `crates/sim/tests/pairings/soak/grenades.rs`: the Grenadiers' Sonic Grenade throws (refused throws counted, a Shift-queued one now and then): the pattern for the Guards' EMP throws.
- `crates/sim/tests/pairings/soak.rs`: the `Tally`, its sum, its summary line and the sweep's assertions that each counter is above 0 on its total (grep `above 0` or the counters' names).
- The sim's queries: Refract is a self-cast (`Ability::CastSelf` with `OnSelfEffect::Refract`; `sc_sim::refract::holds(&Object)`); a press before the technology is refused with `Reject::RequiresTech`. The disable: `sc_sim::disabled` (`left`, or `Object::disabled`).

## Goal, in this order (commit after each step)
1. **The Syndicate's labs research**: add its five labs to its extras and to the labs the research picks from, with whatever their research needs (its means granted on the first step, as the GDO's), so their technologies are queued at random, paid, some cancelled, like the GDO's. The books must balance as they do for the GDO.
2. **Refract**: add a Shadebringer and a Phantom to the Syndicate's extras; its Shadebringers, Phantoms and Assault Bikes press Refract at random, before and after the technology. A press the gate refuses for want of it is counted, not issued.
3. **The EMP throws**: its Guards throw their EMP Grenade at random at a point near enemy vehicles within reach, as the Grenadiers throw theirs (refused throws counted, not issued), now and then Shift-queued.
4. **Counters**, in the `Tally`, its summary and the sweep's assertions, as the others are: the Syndicate's technologies completed; Refracts cast; Refract presses refused by its gate; EMP Grenades thrown; vehicles disabled by an EMP burst (each vehicle each burst). The sweep asserts each is above 0 on its total when one of its games had a Syndicate side.
5. **Docs:** `docs/architecture/sim-scenarios-and-tests-systems.md`, where the soak is described: the Syndicate's research, its Refract presses, its EMP throws, the new counters. Cite design locations; never quote them.

If the soak finds a fault in the sim (an invariant, the books, a replay or a save diverging), don't fix the sim: stop, commit what you have, and report the seed, the failing check and what you saw.

## Checks, once each at the end
- the soak by name (grep `fn` in `crates/sim/tests/pairings/soak.rs` for its test names);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M17-U1**, times in seconds: `crates/sim/src/units.rs`, `crates/sim/src/tuning/`, timing constants across `crates/sim/src/` (not the defs) and `crates/ai/src/tuning.rs`; no test changes. Stay out of `crates/sim/src/`.
- **M16-A**, the render tool (`tools/render/`, Blender, no cargo).
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `MQ12a: the soak: the Syndicate side researches, refracts and throws EMP grenades`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (`crates/sim/src/`), **the client**, **the computer players**, **the other factions' sides** (the Cults and the Colonists come in later phases), **any golden**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the labs (which, their means); Refract's presses; the EMP throws; the counters and the sweep's totals for each; the docs; the checks (each, green or not); any sim fault found (seed, check).
