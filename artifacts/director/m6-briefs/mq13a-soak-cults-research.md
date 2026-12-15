# Task MQ13a: the soak: the Cults side researches in its staffed labs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree; logs go in your worktree's `target/`.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1939aa33242a4b41/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The soak (`crates/sim/tests/pairings/soak/`) plays random four-faction fights through the real commands and checks the game's invariants, the books and the replays on many seeds. Its GDO and Syndicate sides research; its Cults side doesn't. The Cults' research is complete in the sim: their research buildings (the Temple, the Gunworks, the Grease Pit, the Scrap Hangar, and any other whose def has a research table: `grep -ln 'research' crates/sim/src/defs/cults/structures/`) research only while Recruits staff them, as fast as their number. The soak plays none of it.

## The design (cite locations, never quote)
`core/tech_and_research.md > Research > Faction Exceptions > Cults — research is staffed by Recruits` (its line 80); `> Research > Shared Rules`, `> Tech Gates`; `factions/cults/structures/temple.md`, `gunworks.md`, `grease_pit.md`, `scrap_hangar.md` (each `> Research`); `factions/cults/economy.md > Cults Building Mechanics` (entering, evacuation).

## The map (line numbers on master, approximate)
- `crates/sim/tests/pairings/soak/labs.rs`: the research ([`Labs`]): which labs research, at random, paid, some cancelled; the grant of a side's means on its first step (`granting`, about 81; the Syndicate's Tunnel tier, about 36); the books' `paid` (about 86); **line 113 returns for every faction but the GDO and the Syndicate**; `after` (about 231) counts the technologies completed, the GDO's and the Syndicate's apart (`syndicate(tech)`, about 268, from `SYNDICATE_LABS`, about 39).
- `crates/sim/tests/pairings/soak/fight.rs`: `EXTRAS` (about 52: each side's extra units and structures; the Cults' Recruits that go into their Shrine, `Refill::PerUnitInside`: **the pattern for Recruits entering a building**); the labs matched as structures at about 340 and 922.
- `crates/sim/tests/pairings/soak.rs`: the `Tally`, its sum, its summary line and the sweep's assertions that each counter is above 0 on its total (grep `above 0` or the counters' names); the Cults' openings (`openings::cults_training`, about 505).
- The sim: a staffed building's research in `crates/sim/src/sim/producers.rs` (its module doc, line 6) and `defs/structures/research.rs` (line 12); entering by `OrderKind::Enter(building)` (as `soak/grenades.rs` about 138 sends Guards into a Tunnel); the units inside a building: `grep -n 'pub fn' crates/sim/src/holding.rs | head`.

## Goal, in this order (commit after each step)
1. **The Cults' labs research**: add its research buildings to its extras and to the labs the research picks from, with whatever their research needs (its means granted on the first step, as the GDO's and the Syndicate's), so their technologies are queued at random, paid, some cancelled. The books must balance as they do for the others.
2. **The staff**: its Recruits enter its labs (as the Shrine's do) and now and then leave, so that the soak plays a lab fully staffed, part staffed and empty while it has research queued (research held while empty). A lab destroyed with staff inside evacuates them as the design says (the soak's destruction already plays evacuation for other Cults buildings: keep its checks whole).
3. **Counters**, in the `Tally`, its summary and the sweep's assertions, as the others are: the Cults' technologies completed; Recruit entries into labs; lab-ticks with research queued and no staff (held). The sweep asserts each is above 0 on its total when one of its games had a Cults side.
4. **Docs:** `docs/architecture/sim-scenarios-and-tests-systems.md`, where the soak is described: the Cults' research, its staff, the new counters. Cite design locations; never quote them.

If the soak finds a fault in the sim (an invariant, the books, a replay or a save diverging), don't fix the sim: stop, commit what you have, and report the seed, the failing check and what you saw.

## Checks, once each at the end
- the soak by name (grep `fn` in `crates/sim/tests/pairings/soak.rs` for its test names);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M15-PB2**, pursuit braking: vehicles chasing a fleeing target (`crates/sim/src/orders/`, `crates/sim/src/movement*`, the goldens it re-records). It changes how vehicles fight, not what the soak checks; the Director merges you both.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `MQ13a: the soak: the Cults side researches in its staffed labs`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (`crates/sim/src/`), **the client**, **the computer players**: tests only.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the labs and their means; the staff (how they enter and leave); the counters and their totals on the sweep; the docs; the checks (each, green or not); any fault the soak found in the sim; any gap.
