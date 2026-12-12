# Task M9-S1: the Custom Game's setup roll in the sim: Random factions and random start positions (design change 0569)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. This is a small sim phase: one pure function and its tests. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A5 | head -40`). Start no timers or sleeps of your own.

## Your first command
Seed your build cache, then build the sim, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a57bb206076873abf/target target && cargo build -q -p sc_sim --all-targets 2>&1 | tail -3`

## The design
`core/game_flow.md`, section "Custom Game": "Players" (each player's faction: one of the four or **Random**, which picks one of the four when the game starts; two players for now), "Map" (a map with more than two start positions uses two of them), "Start positions" (**Random**: each player gets a different one of the map's start positions, at random, when the game starts). The change entry `artifacts/designer/changes/0569-game-flow-and-menus.md`.

## As built
- `crates/sim/src/scenario/setup.rs`: `GameSetup` and `PlayerSetup { faction, slot, .. }`; `GameSetup::per_slot(map, factions, seed)` puts player n in slot n; `PlayerSetup.slot` already lets any player take any slot, and a slot no player takes has its pre-placed objects left out (`Sim::try_new`).
- `crate::rng::Rng` (deterministic); `Faction::ALL`; a map's slots on `MapDef`.

## Goal
1. **`FactionChoice`** (`Random`, or one `Faction`) and **`GameSetup::skirmish(map, &[FactionChoice], seed) -> GameSetup`** (names are yours if the code suggests better): every Random resolved to one of `Faction::ALL`, the players given distinct slots of the map at random, both from an `Rng` seeded by the setup's seed (never a clock: the sim is deterministic; the client brings the seed). The result is an ordinary `GameSetup`, so a replay records the resolved factions and slots, and Restart, which reuses the setup, keeps them (`core/game_rules.md > Playtest menu`).
2. **Refused** with an error the client can show: fewer start positions than players.
3. **Re-exported** where the client reaches `GameSetup` (one line in `crates/sim/src/lib.rs` if needed).

## Tests
Beside `setup.rs`:
- the players' slots are distinct and on the map; over many seeds every slot is used by each player;
- Random resolves to each of the four factions over many seeds; a chosen faction is kept;
- the same seed gives the same setup; different seeds differ somewhere;
- a map with fewer slots than players is refused;
- a `Sim` built from a skirmish setup starts with each player at its slot (one test that builds one, on a map with three or more slots if one exists in `maps/` or the test maps; else two).
- **The docs:** where the scenario's setup is described in `docs/architecture/` (grep `per_slot`).

## Checks, once each at the end
`cargo test -p sc_sim --lib -- scenario::`; `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: nothing existing changes); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. Not the seed sweep or `ai_games`.

## Running beside you
- **M8-2b** (ability cooldowns): `crates/sim/src/{ability_cooldown*, defs*, sim/cast_on*, sim/gate*, economy.rs, object.rs, sim/capabilities.rs, ruleset*}`. **M9-A2b** (the client's launch): `crates/game/`. Keep out of those; your only shared file may be `crates/sim/src/lib.rs` (one line).

## Commit
One commit, `M9-S1: the Custom Game's setup roll: Random factions and start positions (0569)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The client:** no change (M9-C1 calls your function).
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset --hard`, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the function and its types; the refusal; the tests; the checks. Then **Handoff**, at most 5 lines, for M9-C1.
