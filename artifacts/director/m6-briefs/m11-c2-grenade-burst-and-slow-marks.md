# Task M11-C2: the client shows the Sonic Grenade's burst and the slow it leaves

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code, the client included) and build the client and its tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af7596ad2c0b5cad2/target target && cargo build -p space_crystals --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
A Grenadier's Sonic Grenade bursts where it lands and slows every infantry unit in its 64 su circle for 80 frames. The client shows neither: the QA scenes' shots after the burst look as before it. Every other area ability flashes when cast and marks the units its buff is on, placeholder looks until the art direction; the grenade's are missing:
- **The burst:** the sim emits `SimEvent::Cast` of `AreaAbility::SonicGrenade` where the grenade burst (`crates/sim/src/sonic_grenade.rs`, `burst`, about line 94). The client's flash (`crates/game/src/combat_effects/casts.rs`, `CastFlash::shown_for`, about line 43) shows only `AbilityArea::AroundCaster` and `Toward` casts, so a `Thrown` one shows nothing. Show it: a flash of the ability's circle at the burst point, seen as the other flashes are (the viewer's sighting of the tile).
- **The slow:** `crates/game/src/combat_effects/buffs.rs` gives each area ability's buff a mark on the units it is on (about line 100: Inspire a chevron, Suppress a cross of strokes, the regenerations crosses); `AreaAbility::SonicGrenade => {}` draws none. Give the slow its own mark, distinct from the others in shape and colour, as long as the buff lasts.

## The design (cite locations, never quote)
`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`; `systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`. Neither gives a look: mark both as placeholders the way the neighbouring marks and flashes are marked (`Placeholder (not in the design: ...)`), so they join `docs/playtest/placeholders.md`.

## Goal, in this order (commit after the first passing step, amend after each)
1. The burst's flash, and a test beside `casts.rs`' others: a thrown cast's event shows a flash at its point, at the ability's radius; one on a tile the viewer doesn't see shows nothing.
2. The slow's mark, and a test beside `buffs.rs`' others.
3. The generated list: `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` (it rewrites `docs/playtest/placeholders.md` and anything else stale; keep what it writes).
4. **The QA scenes:** re-run the grenade scenes (`SCENES='grenade_throw' qa/walkthrough/m11/run.sh`) and look at the burst and slowed shots (Read the images): the flash and the marks must show. Don't commit the shots.

## Checks, once each at the end
- the new tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **MQ11d** (the playtest guide): `docs/playtest/m11.md`, `docs/playtest/README.md`, and the generated `controls.md` and `placeholders.md` (both of you regenerate those; the Director regenerates them again at the merge).
- Being merged: **MQ11a** (the soak, `crates/sim/tests/pairings/`).
Keep out of their files.

## Commit
One commit, `M11-C2: the Sonic Grenade's burst flashes and its slow is marked`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim** (`crates/sim/`), **the design**, any golden.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- the flash and the mark: what each looks like, where;
- the tests (names);
- the shots that show them (paths);
- the checks (each, green or not).
