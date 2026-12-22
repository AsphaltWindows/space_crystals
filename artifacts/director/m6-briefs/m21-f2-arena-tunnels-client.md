# Task M21-F2: the Arena's Tunnels in the setup screen

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's worktree (built at master), then run the client's Arena tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afa06e20577576c33/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test game arena:: 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
`core/arena.md > Setup`, What can be placed: the Syndicate's Tunnels with the Null Chamber and the Vault; a placed Tunnel's tier is chosen in the setup, as a structure is turned there, and the Network's tier rules apply; units can be placed inside the Tunnel Network as occupants. `core/arena.md > Running cost totals`.

## The sim (on master, tested; the client calls it)
- `placeable` takes the Tunnel, the Null Chamber and the Vault, so the Syndicate's palette lists them (`crates/game/src/editor/arena/placing.rs`, about 25, lists from it).
- `ArenaObject::tier: Option<u8>` (none: tier 1) and `ArenaObject::tunnel_tier()`; saved in the setup's file.
- A Tunnel's occupants are the units placed in its side's Network: `ArenaSide::network_admits` says which kinds the side's Tunnels let through by the transit tiers (infantry at tier 1, vehicles at 2, air at 3); no room limit.
- New problems with their texts (`ArenaProblem::NoTiers`, `NoSuchTier`, `NoTransit`, `NoTunnel`), listed with the others.
- The totals price Tunnels by the Cost Scaling, in Supplies (`crates/game/src/editor/arena/layout.rs`, about 286, shows Supplies already).

## The map (the client)
- **The object panel**: `rebuild_object_panel` (`crates/game/src/editor/arena/object.rs`, about 182–300): its rows (the energy field, `TextField::ArenaEnergy`, about 255–270, set through `EditorAction::SetArenaEnergy` in `crates/game/src/editor/ui/fields.rs`, about 54, 204, 291; the Augmentations; the holding: `capacity`, `occupants`, `offered`, about 290–300).
- **Occupants**: `admits(structure, unit)` (`object.rs`, about 115: a structure's doors) gives `offered`; `add_arena_occupant` and `remove_arena_occupant` (about 356–370).
- **Turning**: `crates/game/src/editor/arena/moving.rs` (`turn_arena_object`, about 81), with Undo.
- **Tests**: `crates/game/tests/arena/` (`occupants.rs`, `placement.rs`, `problems.rs`, `totals.rs`, `files.rs`, `settings.rs`).
- **The guide**: `docs/playtest/game-flow.md`, the Arena's section (Setting up; What to try, steps 1 to 11; What isn't there yet).

## Your goals, in this order (one commit of your own, `M21-F2: the Arena's Tunnels in the setup screen`, amended after each)
1. **The palette**: the three kinds in the Syndicate's palette and placeable through it (a test).
2. **The tier's control**: a selected Tunnel shows its tier in the object panel and a control that sets it (1, 2 or 3), one Undo step, as the energy field is; the file keeps it (a test of each).
3. **A Tunnel's occupants**: the panel offers the side's units its Tunnels let through (`ArenaSide::network_admits`, not the doors), with no capacity shown; added and removed as a structure's occupants are (tests: an Assault Bike offered with a tier-2 Tunnel, not with tier 1 only).
4. **The problems** listed with their texts (a test of one: a Null Chamber with no Tunnel of tier 2).
5. **The guide**: Setting up mentions the tier and the Network's occupants; a What to try step for the design's check (a tier-2 Tunnel with a Null Chamber, Agents and an Assault Bike in the Network: in the fight, eject them; both come out and the Agents gain Insight); What isn't there yet without the Tunnel's items.
6. **The checks**, once each at the end: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (all green); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment and guide lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work in their own worktrees on the walkers' tests; they don't touch the Arena. Your cargo runs wait for the lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: the sim's rules (written and tested: call them, don't copy them), in-fight purchases (another task), any value in the defs, the goldens, the design.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the palette; the tier's control; a Tunnel's occupants; the problems shown; the guide; the tests; the checks; your commit's hash.
