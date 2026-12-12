# Task M8-1: the Psion, trained at the Bio Portal and fighting in melee (design changes 0567, 0568; no abilities yet)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **This is an entity phase**: you assemble a unit from what exists; no new mechanic. Keep tool output short (head, grep, cut, `-q`). Read the functions and defs you copy from, not whole files. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. Start no timers or sleeps of your own.

## Your first command
Seed your build cache from the last agent's, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3e36bf10774f3c69/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- **The unit:** `factions/colonists/units/psion.md` (43 lines, all of it): HeavyInfantry from the Bio Portal (E), needing a Psionic Amplifier; a strong melee attack; its placeholder stats (the paragraph "Placeholder stats"). Its abilities (Disable, Phase Anchor and Phase Shift, Preserve) are **not** this phase's: later M8 phases build their mechanics.
- **The change entries** `artifacts/designer/changes/0567-psion.md` and `0568-psion-melee-attack.md`: their Verification lines on training and the melee attack are your acceptance.
- **The structures:** `factions/colonists/structures/bio_portal.md > Produces`, `psionic_amplifier.md`.

## As built (your models)
- **A melee unit:** the Legionnaire (Sabre): `crates/sim/src/defs/colonists/units/sabre_legionnaire.rs`, its client kind and panel (BasicCombatUnit, no Attack Ground).
- **A unit needing a tech building:** a recipe's `requires` (the Slinger (Missile) needs an Exophysics Engine); the Psionic Amplifier exists (`defs/colonists/structures/`).
- **The Bio Portal's panel:** `crates/game/src/command_ui/interface/templates/colonists/bio_portal.rs`: its E is `Planned::PsionicUnit` (`templates/planned.rs`); it becomes the live E (greyed with its requirement until a Psionic Amplifier stands, as other buttons with a requirement are).
- **A HeavyInfantry unit's movement attributes:** find one (`grep -rn HeavyInfantry crates/sim/src/defs`).

## Goal
1. **The Psion,** `crates/sim/src/defs/colonists/units/psion.rs`, `Psion` appended to `kind_registry!` (`crates/sim/src/defs.rs`; new kinds go last): the design's placeholder stats (32x32 su, 50 HP + 50 Shields, armour 0/0, sight 7, not Groupable, BeaconCapacityCost 2; HeavyInfantry, MaxSpeed 5); a ground-only melee attack: Damage 30, reach 8 su as every melee attack, Aim 4, Firing 4, Cooldown 2, Reload 6; trained at the Bio Portal (E) for 150 Space Crystals over 400 frames, needing a Psionic Amplifier.
2. **The client:** its kind (a short label of your choice, e.g. `PS`; an infantry look), its panel (BasicCombatUnit without Attack Ground: Q Move, E Hold Position, A Attack, S Patrol, X Stop); R, F and D left empty, unless the `Planned` mechanism already serves a unit's panel, in which case show them as planned (greyed); the Bio Portal's E live; `Planned::PsionicUnit` gone.
3. **The computer players** (`crates/ai`): only what no longer compiles. No computer player trains a Psion.
4. **Not built:** the Fusion Core's energy weapon upgrades (their research isn't in the game). Say so in the def's docs, as the Demolisher's and the Talon's defs do.

## Tests
- **The sim** (`crates/sim/tests/psion.rs`, registered where `demolisher.rs` is): trained at the Bio Portal with a Psionic Amplifier, refused without; its stats; 0568's Verification: ordered to attack an enemy ground unit, it walks up and strikes in melee, 30 damage (less armour) once every 16 frames; beside a Legionnaire (Sabre), slower but harder-hitting; it can't attack aircraft.
- **The client:** the Bio Portal's E greyed without a Psionic Amplifier and live with one; the Psion's panel.
- **No golden:** M8-7 writes `colonists_psion`. No golden may move.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`), the panel snapshot (`SC_BLESS=1`), the player's guide where it lists what is planned (`grep -rlni 'psionic' docs/playtest`).
- **No QA shots:** the Director takes them.

## Checks
- **While you work:** `cargo test -p sc_sim --test <the program with psion.rs>` and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (lists that name every kind may need the new kind);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (cite, don't quote) and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep, `ai_games`, the perf A/Bs.

## Running beside you
- **M9-A1** (the app states and the main menu): `crates/game/src/{lib.rs, main.rs, cli.rs, cli/, platform.rs, sim_driver.rs, playtest_menu.rs, playtest_menu/}`, a new `crates/game/src/front_end*`, and the client architecture docs. Keep out of those.

## Commits
- **One commit:** `M8-1: the Psion, trained and fighting in melee (0567, 0568)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Psion trains at the Bio Portal, and amend after each part that compiles. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers.
- **Goldens:** re-bless none.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the Psion (def, recipe, requirement, melee); the client kind and panels; the tests (0568's Verification); the docs; the checks and anything left. Then **Handoff**, at most 8 lines, for M8-7, which gives the Psion its abilities.
