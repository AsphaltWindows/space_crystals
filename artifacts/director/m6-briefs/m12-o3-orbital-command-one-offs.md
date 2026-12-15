# Task M12-O3: the Orbital Command's one-offs (Reserve Boosters, Wide-Field Optics) and the Prism's detection equal to its sight

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0c3169c23a0acd95/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
Three Prism changes. **Its detection is its sight:** the Prism's DetectionRadius is now defined as its SightRange (6 grid units, was a separate 5), so anything changing its sight changes its detection alike. **Wide-Field Optics** (an Orbital Command one-off) raises every Prism's SightRange, and so its detection, from 6 to 8, existing Prisms included; vision only, not its auto-targeting reach. **Reserve Boosters** (the other one-off) gives Prisms more thrust charges, 5 instead of 3, **but only Prisms made after it completes** (a production finishing after the research gets them; existing Prisms keep theirs): the one exception to research applying to existing units, so a Prism's thrust charges become its own number, fixed when it is made. Both techs, costs and the Orbital Command's research panel are built already (`Tech::ReserveBoosters`, `Tech::WideFieldOptics`); they do nothing yet.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/syndicate/units/prism.md` (its thrust, SightRange, DetectionRadius, Placeholder stats); `factions/syndicate/structures/orbital_command.md > Research` (Reserve Boosters, Wide-Field Optics); `systems/mechanics/stealth_and_detection.md > Detection`; `core/tech_and_research.md > Research > Shared Rules`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0633-reserve-boosters.md`, `0634-prism-detection-equals-sight.md`, `0635-wide-field-optics.md`.

## The map (on master)
- **The Prism:** `crates/sim/src/defs/syndicate/units/prism.rs` (its thrust charges, sight, `detection_radius`); the thrust mechanic (grep `thrust` in `crates/sim/src`), and the invariant that no unit spent more thrust charges than its type has (`crates/sim/src/testing/invariants.rs`, Q1): it must read the Prism's own number.
- **Sight from research:** `Effect::Sight { kinds, gu }` (`crates/sim/src/tech_effects.rs`; model: the GDO's Improved Communications); detection `crates/sim/src/vision/detection.rs` (`ObjectDef::detection_radius`).
- **Refract** (merged): a refracted unit is hidden by its state (`crate::refract`, `Hiding::own`); its tests in `crates/sim/tests/refract/` use an enemy Prism as the detector: keep them passing.
- **A value fixed when a unit is made:** where production completes a unit (`crates/sim/src/sim/producers/`), its owner's completed techs (`crate::tech`); a new object field or capability must be hashed (`crates/sim/src/capabilities.rs`; new tags after the last) and saved.

## Goal, in this order (commit after the first passing step, amend after each)
1. **Detection is sight:** the Prism's DetectionRadius follows its SightRange (research included), by a def rule, not a second number (a Prism-only rule: other detectors keep their radius).
2. **Wide-Field Optics:** every Prism of its researcher, existing ones included, sees and detects to 8 grid units on completion; targeting reach unchanged.
3. **Reserve Boosters:** a Prism's thrust charges fixed when it is made: 5 if its owner had completed Reserve Boosters when its production finished, else 3; existing Prisms keep theirs. The invariant reads the Prism's own number.
4. **Tests** per the three entries' Verification: a hidden enemy (an object hidden by its state or type: a Hideout, a burrowed transport, a mine) 5.5 grid units from a Prism revealed, at 6.5 not; after Wide-Field Optics a Prism already in orbit reveals one 7.5 off and its sight reaches 8; a Prism launched before Reserve Boosters keeps 3 charges, one produced after has 5, one whose production was under way when the research completed has 5.
5. **Goldens:** The Prism's detection grows from 5 to 6, so a golden where a Prism came near a hidden object may move. Re-bless (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`) only a golden whose move you have traced to that, and report it with the trace; any other move is a fault: report it, don't re-bless it.
6. **Docs:** `docs/architecture/` where detection and the Prism's thrust are described: the three rules. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-F2** (Refract for the Phantom and the Specter): their defs, the self-cast gate (`crates/sim/src/sim/cast_self.rs`), the air doors' code, `crates/sim/tests/refract/` (an enemy Prism as the detector there too), the Refract docs.
- **M12-O4b**, being merged by the Director (the Chemical Plant's one-offs): `crates/sim/src/tech_effects.rs` (two new readers: keep your changes apart from them), `Effect` in `defs/research.rs`, `buffs.rs`, `grenades.rs`, `patches/tank.rs`, `sim/producers/research.rs`, `docs/architecture/combat.md`.
- **M13-W**, being merged by the Director (the Cults' Grease Pit research): `Tech`'s new variants at the end of `defs/research.rs`, `defs/cults/`, the client's `commands/table.rs` and `kinds/cults/`, the panels' snapshot and `docs/playtest/controls.md`.

## Commit
One commit, `M12-O3: Reserve Boosters, Wide-Field Optics, and the Prism's detection equal to its sight`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Refract** (another phase builds it: don't depend on it in your tests), other buildings' one-offs, the client.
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
