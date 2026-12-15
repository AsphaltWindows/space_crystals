# Task M12-O2: the Null Chamber's one-offs: Premonition unlocks Insight's damage reduction, Urgency adds an infantry speed buff

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7a5cc068181bdce1/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
A Syndicate unit leaving the Tunnel Network while its owner has a Null Chamber gets the exit buff, now named **Insight**: today it detects, adds sight and cuts the damage the unit takes by 20% before armour. The design moves the reduction behind a one-off, **Premonition**: without it, Insight gives only the detection and the sight. A second one-off, **Urgency**, adds ×1.2 MaxSpeed to buffed infantry (Agent, Guard, Grenadier; not vehicles or aircraft), multiplying with other speed effects (a Sonic Grenade's slow: ×1.2 × 0.6). Buffs already running gain each effect when its research completes. Both techs, their costs and requirements (Premonition a Tier 3 Tunnel, Urgency nothing more) and the Null Chamber's research panel are already built (`Tech::Premonition`, `Tech::Urgency`); they do nothing yet.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/syndicate/structures/null_chamber.md` (the exit buff, Insight, `> Research`: Premonition, Urgency, their placeholders); `core/tech_and_research.md > Research > Shared Rules` (running effects take a completed research). The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0630-insight-premonition.md`, `0631-urgency.md`, `0632-premonition-tier3.md`.

## The map (on master)
- **The buff:** `crates/sim/src/buffs.rs` (grep `NullChamber`), its grant on leaving the network `crates/sim/src/network/services.rs`, the Null Chamber's def `crates/sim/src/defs/syndicate/structures/null_chamber.rs` and its numbers in `defs/syndicate.rs`; the damage taken through it (`combat::damage`); speed multipliers from buffs (the Sonic Grenade's slow, `BuffEffect`).
- **Research:** the owner's completed techs (`crate::tech`, the `Research` view), the techs in `crates/sim/src/defs/syndicate/research.rs`.
- **Merged since this brief was written:** M12-O4 changed `buffs.rs` (`buffs::give(at, facing, wider)`, `buffs::in_wider_circle`: the ability grenades' wider circle) and added `Effect::Capacity`, `Effect::Radius` (read in `tech_effects.rs`); M12-O3 (being merged) adds `Effect::Thrusts`. A research effect you add goes after the last `Effect` variant.
- **Tests to change:** the existing Null Chamber buff tests that expect the reduction without research (grep `NullChamber` in `crates/sim/tests/` and `crates/sim/src/**/tests*`): they now need Premonition granted (`TestSim::grant_at`), or expect no reduction.

## Goal, in this order (commit after the first passing step, amend after each)
1. **Premonition:** Insight's damage reduction applies only while the unit's owner has completed Premonition; detection and the sight bonus as before. A buff already running gains the reduction when Premonition completes.
2. **Urgency:** buffed infantry move at ×1.2 MaxSpeed while their owner has completed Urgency, multiplying with other speed effects; running buffs gain it on completion; vehicles and aircraft never.
3. **Tests** per the three entries' Verification: without Premonition a Guard leaving the network with a Null Chamber owned detects and sees farther but takes full damage; after it, 20% less before armour, and a Guard already buffed gains it at once; after Urgency a buffed Guard moves 20% faster than an unbuffed one for the buff's duration, an Assault Bike leaving with it doesn't; Urgency with a Sonic Grenade's slow gives ×1.2 × 0.6; the existing buff tests updated (say which).
4. **Goldens:** A golden whose Syndicate units leave the network with a Null Chamber may move: Insight no longer reduces damage without Premonition (`syndicate_null_chamber` first). Re-bless (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`) only a golden whose move you have traced to that, and report it with the trace; any other move is a fault: report it, don't re-bless it.
5. **Docs:** `docs/architecture/` where the exit buff is described (grep `Null Chamber`): Insight and its two one-offs. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-O1**, being merged by the Director (the Optics Lab's one-offs): `Effect::Link` at `Effect`'s end and `PoolUse::Energy` (`defs/research.rs`), `tech_effects.rs`, `ruleset/check.rs`, `energy.rs`, `relay.rs`, `object.rs` (`Object::energy_raised`), `sim/capabilities.rs` (hash tags 50 and 51 in its `LATER_HASHED` list). A research effect you add goes at `Effect`'s end: the Director orders it after O1's at the merge.
- **M13-S1b** (the Cults' Scrap Hangar research): `Tech`'s end, `Effect::MaxHp` at `Effect`'s end, `augmentation/stats.rs`, `sim/producers/research.rs`, `sim.rs`, `defs/cults/`, the Cults' tests, the client's Cults panels, the panels' snapshot, `docs/playtest/controls.md`.

## Commit
One commit, `M12-O2: Premonition unlocks Insight's damage reduction; Urgency's infantry speed`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other buildings' one-offs** (other phases), the client (later).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- where each effect applies, and how running buffs or existing units take it;
- the tests (names), each with what it shows;
- any golden re-blessed, with its trace;
- the checks (each, green or not).
