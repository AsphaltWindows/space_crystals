# Task M13-Tb: the Temple's one-offs: the Shrine's golden, the client, the docs, the checks (finishing M13-T)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase did the rest: you have its map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from the earlier phase's (idle, built at nearly this code), and build, in the background:
`git cherry-pick 52f2eca95 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af240c98829bec81d/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
The Cults' Temple researches two one-offs: **Fervor** (the Disciple's, the Prayer-mobile's and the Shrine's energy 200 to 250) and **Empowerment** (it needs a finished Shrine, and unlocks the Shrine's Empowerment). The Shrine's two abilities are named **Perseverance** and **Empowerment**; Empowerment now needs the research and reaches Prayer-mobiles as well as Disciples, never a Shrine. The earlier phase (M13-T, commit `52f2eca95`, now yours) did most of it; **done and passing** (`cargo test -p sc_sim --lib`, `--test sim_cults`):
- **The rename** of `AreaAbility::HealthRegeneration` to `Perseverance` and `EnergyRegeneration` to `Empowerment`, and their `AbilityDef` names, in code, tests and the golden's file, the declaration order kept (`cults_shrine` passed unchanged after it).
- **The techs:** `Tech::Fervor` (index 96) and `Tech::Empowerment` (97), the table 98, the pinning test; `FERVOR` (`Effect::Capacity` of 50 energy on the Disciple, the Prayer-mobile and the Shrine) and `EMPOWERMENT` (`requires_structures`: the Shrine) in `crates/sim/src/defs/cults/research.rs`; the Temple's list (`temple.rs`, its test); `tech_label`'s "Fervor" and "Empow.".
- **The Shrine's Empowerment:** its `gate` and `affects` (Disciples and Prayer-mobiles) in `crates/sim/src/defs/cults/abilities.rs`; an area ability's gate is checked in `Sim::can_cast` (`crates/sim/src/sim/casts.rs`, after the under-construction check), refused as `Reject::RequiresTech`.
- **Sim tests:** `crates/sim/tests/cults_research/temple.rs` and `crates/sim/tests/shrine/empowerment.rs`; the Shrine's older tests grant the research (`manned_as` in `shrine/main.rs`).
- **The goldens' proof:** with the gate off and the Prayer-mobile out of `affects`, all 64 goldens passed; with the gate on, only `cults_shrine` fails.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/structures/temple.md > Research (one-offs)` (`### Fervor`, `### Empowerment`) and its panel line (grep `Panel:`); `factions/cults/structures/shrine.md > Abilities`; `core/tech_and_research.md > Tech Gates`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0646-fervor.md`, `0647-shrine-energy-ability-prayer-mobile.md`, `0648-perseverance-empowerment.md`, `0649-empowerment-requires-shrine.md`.

## Goal, in this order (amend the commit after each step)
1. **The Shrine's golden.** `cults_shrine` (`crates/sim/tests/golden/shrine.rs`) grants Empowerment at tick 2 (`grant`), yet its cast at `BOOST` is still refused. **The cause, found by the Director:** debug commands are refused (`Reject::DebugDisabled`) unless the game's config turns them on (`SimConfig::debug`, `crates/sim/src/sim/gate/debug.rs`), and this golden's scenario doesn't. The goldens that grant set it (`builder.config(SimConfig::DEBUG)`, as in `crates/sim/tests/golden/colonists.rs`). Give `cults_shrine` that config, check that the cast at `BOOST` then happens, and re-bless only it (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden cults_shrine`). Check with `git diff --stat` that only its files moved, and name the cause in your report. Its doc comment (about line 89) still names the old ability: name it as the code does.
2. **The game crate's tests:** `cargo test -p space_crystals` hasn't run since the rename. Tests that cast the Shrine's W without the research (the Shrine's tests in `crates/game/src/command_ui/resolution` and `crates/game/tests/commands/shrine.rs`) need the research granted first. Fix what fails because of the gate or the names, nothing else.
3. **The client:**
   - The Temple's E Fervor and R Empowerment, each gone once researched, R greyed "Requires a Shrine" until a finished Shrine exists. The panel comes from the def's parts (`crates/game/src/command_ui/interface/templates/cults/temple.rs`); a one-off's button as the Gunworks' Long Barrels shows it.
   - The Shrine's Q Perseverance and W Empowerment, W greyed "Requires Empowerment" until researched (`templates/cults/shrine.rs`, `parts.rs` about line 127, and the client's reasons for the sim's refusals, `crates/game/src/command_ui/feedback.rs`).
   - Tests beside the Temple's and the Shrine's panel tests (`crates/game/src/command_ui/interface/tests/cults.rs`, `tests/shrine.rs`).
   - Regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`; its two Shrine ability lines, about 569 and 570, still read the old names) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`). Check with `git diff --stat` and a grep of the diff that only the Temple's and the Shrine's lines moved. Never edit them by hand.
4. **Doc comments** that still name the Shrine's abilities by their old names (`grep -rn -i -E 'health regeneration|energy regeneration' crates docs`: `combat_effects/buffs.rs`, `sim/buffs.rs`, `shrine.rs`, `energy.rs`, `mirage.rs` among them): name them as the code does. "Energy regeneration" as a pool's general rate is a different thing: leave those.
5. **The computer player:** say whether it casts the Shrine's abilities or researches the new techs (`grep -rn -E 'Perseverance|Empowerment|Fervor|AreaAbility' crates/ai/src`); don't change it.
6. **Docs:** `docs/architecture/` where the Shrine's abilities, tech gates on casts and the energy pools' room are described (`grep -rln -E 'Shrine|RequiresTech|PoolUse::Energy' docs/architecture`). Cite design locations; never quote them.
7. **The commit:** amend it, its subject `M13-T: the Temple's Fervor and Empowerment; the Shrine's Perseverance and Empowerment` (without `WIP`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M14-E1** (the Colonists' Power Cells, Wideband Sensors and Stasis Shield's gate: a `gate` on `OnUnitDef` checked in `crates/sim/src/sim/cast_on.rs`; the Shield Battery's and the Observer's panel lines). The panels' snapshot and `docs/playtest/controls.md` merge when each phase regenerates its own lines: regenerate yours, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other buildings' research** (the Grease Pit's Blight Payload and Last Resort, the Scrap Hangar's), **the Colonists**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the golden: what made the cast happen, and what moved;
- the game crate's tests fixed, and how; the client's buttons and tests;
- the doc comments and docs; the computer player;
- the checks (each, green or not).
