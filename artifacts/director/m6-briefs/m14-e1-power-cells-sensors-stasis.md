# Task M14-E1: the Colonists' one-offs Power Cells, Wideband Sensors and Stasis Shield get their effects; the Observer's sight and detection

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad680623d011356c4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
Three of the Colonists' one-offs exist as techs without effects (`crates/sim/src/defs/colonists/research.rs`); they get them here, all on existing mechanisms but one small gate:
- **Power Cells** (the Fusion Core's R): the Transporter's and the Shield Battery's MaxEnergy 200 to 250. Those on the map when it completes gain the 50 empty and fill at their own regeneration; new ones start as their pool's def says, at the larger maximum. The Psion is unaffected.
- **Wideband Sensors** (the Relay Array's W): the Observer's sight and detection 7 to 10 grid units, existing Observers too.
- **The Observer's base changes for everyone** (it changes existing play): its sight 11 to 7 and its detection 10 to 7, its DetectionRadius now equal to its SightRange, as the Syndicate's Prism's is (`detects_to_sight`).
- **Stasis Shield** (the Fusion Core's A): the Shield Battery's Stasis Shield (F) needs its owner's Stasis Shield research: refused until then, its button greyed "Requires Stasis Shield", checked continuously, so existing Batteries gain it. Overcharge (R) stays free.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/structures/fusion_core.md > Research` (Power Cells, Stasis Shield), `factions/colonists/structures/relay_array.md > Research` (Wideband Sensors); `factions/colonists/units/observer.md` (`## Stealth and detection` and its Placeholder stats: grep `SightRange`); `factions/colonists/units/shield_battery.md > Stasis Shield`; the pools: grep `MaxEnergy` in `factions/colonists/units/transporter.md` and `shield_battery.md`; `core/tech_and_research.md > Tech Gates`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0665-power-cells.md`, `0667-stasis-shield-research.md`, `0668-wideband-sensors.md`.

## The map (on master)
- **The techs:** `POWER_CELLS`, `STASIS_SHIELD` and `WIDEBAND_SENSORS` in `crates/sim/src/defs/colonists/research.rs`, each with an empty `effects` today; their doc comments name the later phase: say what they do instead. Add no `Tech`.
- **Power Cells:** `Effect::Capacity { kinds, pool: PoolUse::Energy, points }` (`crates/sim/src/defs/research.rs`), as High-Density Batteries uses it (`HIGH_DENSITY_BATTERIES`, `crates/sim/src/defs/syndicate/research.rs`); the room's handling in `crates/sim/src/energy.rs` (module docs, "Room from research"; `max_of`). The pools: `crates/sim/src/defs/colonists/units/transporter.rs` and `shield_battery.rs`.
- **Wideband Sensors:** `Effect::Sight { kinds, gu }` (`crates/sim/src/defs/research.rs`; applied in `crates/sim/src/tech_effects.rs`). The Observer: `crates/sim/src/defs/colonists/units/observer.rs` (`sight_range`, `detection_radius`, its def test pinning them); `detects_to_sight` and how detection reads the raised sight: `crates/sim/src/vision/detection.rs` (`radius`). Check that a researched sight raises the detection of a `detects_to_sight` type; if it doesn't, make it, for every such type.
- **Stasis Shield's gate:** `OnSelfDef` has a `gate: Option<Tech>` (`crates/sim/src/defs/spells.rs`), checked in `crates/sim/src/sim/cast_self.rs` (refused as `Reject::RequiresTech`, a queued cast's gate too). `OnUnitDef` (same file) has none: give it one, mirroring `OnSelfDef`'s, checked where a targeted unit cast is checked (`check_cast_on` and `check_ability_cast_on`, `crates/sim/src/sim/cast_on.rs`) and when a queued cast's turn comes. Every other `OnUnitDef` gets `gate: None`. The client greys a gated button with its reason from the sim's refusal (`crates/game/src/command_ui/feedback.rs`, `Requires {}` from a tech's name): check the Battery's F gets "Requires Stasis Shield" through the same path as an `OnSelf` gate's button.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The Observer's base:** sight 7, `detects_to_sight`, its own detection radius dropped or matching, its def test; then `cargo test -p sc_sim --lib -- observer detection`.
2. **The three effects:** Power Cells' `Capacity` on the Transporter and the Shield Battery; Wideband Sensors' `Sight` of 3 on the Observer; Stasis Shield's gate on the Battery's Stasis Shield. Their doc comments name their design locations.
3. **Sim tests**, beside the Colonists' research tests (`crates/sim/tests/colonists_research/`), per the Verification: after Power Cells a full Shield Battery reads 200/250 and regenerates to 250, a Transporter likewise, a Psion unchanged, the other player's unchanged; a new Observer reveals and detects 7 grid units around it (an invisible enemy at 6.5 detected, at 7.5 not), 10 after Wideband Sensors (an Observer made before it too); without Stasis Shield a Battery's Overcharge casts and its Stasis Shield is refused (`RequiresTech`), no energy spent; after the research an existing Battery casts it; a Stasis Shield queued before the research and reached after it casts.
4. **The client:** the Battery's F greyed "Requires Stasis Shield" until researched, then castable; R Overcharge always; a test beside the Colonists' panel tests (`grep -rn -i 'shield_battery\|ShieldBattery' crates/game/src/command_ui/interface/tests*`). If the client draws the Observer's sight or detection ring from a number of its own rather than the sim's, make it read the sim's. Regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) only if they move; check with `git diff --stat` that only the Battery's and the Observer's lines moved.
5. **Goldens** (`cargo test -p sc_sim --test sim_golden`): a game with an Observer may move (its smaller sight and detection), and one where a Shield Battery casts Stasis Shield moves (now refused). Prove what moves before you re-bless: with a throwaway edit restoring the Observer's 11 and 10 and taking the gate off, every golden must pass. Undo it by editing; for a golden whose Battery casts Stasis Shield, keep the cast by granting the tech at its start (`grant(player, tech)` in `crates/sim/tests/golden/main.rs`), then re-bless only the goldens that move (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), and name each one's cause. If the computer player builds Observers or casts Stasis Shield, say which goldens move by it; don't change the computer player.
6. **Docs:** `docs/architecture/` where tech gates on casts, the energy pools' room and detection are described (`grep -rln -E 'RequiresTech|PoolUse::Energy|detects_to_sight' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M14-P merged just before you** (the Psion's energy: its pool and costs, Preserve renamed Preservation and gated by `OnSelfDef::gate`, Psionic Resonance's `Capacity`): mirror its gate for yours.
- **M13-T**, finishing (the Cults Temple's one-offs, Fervor and Empowerment, techs at `Tech`'s end; the Shrine's abilities renamed Perseverance and Empowerment). The panels' snapshot and `docs/playtest/controls.md` merge when each phase regenerates its own lines: regenerate yours, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M14-E1: Power Cells, Wideband Sensors and Stasis Shield's gate; the Observer's sight and detection 7`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The other one-offs' effects** (Plasma Drills, Compact Storage, Field Catalysts, Charge Accelerators, Hangar Fabricators, Low-Latency Control: later phases), **Shield Generators**, **the Psion** (its energy and Preservation: done before you), **the panels' own work**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the Observer's base and how detection follows its sight; the three effects; the gate (where it is checked);
- the tests (names), each with what it shows; the client's;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the checks (each, green or not).
