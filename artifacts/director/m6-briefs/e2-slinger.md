# Task E2: the Slinger, in its two forms, at the Bio Portal; the weapon forms' display names (design changes 0524, 0525, 0541, 0542)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **This is an entity phase**: you assemble a unit from mechanics that exist; no new mechanic. **Your budget is 80 tool calls, a hard limit.**

## The design
- **The unit:** `factions/colonists/units/slinger_missile.md` (31 lines) and `slinger_rifle.md` (28 lines): the physical profile both forms share, each form's AttackAttributes, cost, prerequisite and panel.
- **The conversion:** `factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`, with the Legionnaire's rules it reuses (the same file, from `> Convert Command` to `> Orders are kept`).
- **The change entries** in `artifacts/designer/changes/`: `0524-lancer.md` (the unit, before its rename), `0525-lancer-renamed-slinger.md`, `0541-slinger-two-forms.md` (which replaces 0524's all-round missiles with the two forms) and `0542-form-naming.md` (the display names). Their Verification sections are your acceptance; where 0524 and 0541 differ, 0541 holds (the missiles hit air only).

## As built
- **How to add a unit:** `docs/architecture/adding-a-unit-or-structure.md` (80 lines; read it whole). Append `SlingerMissile` and `SlingerRifle`, in that order, at the end of `kind_registry!` in `crates/sim/src/defs.rs`.
- **The model to copy: the Legionnaire**, one unit in two forms: `crates/sim/src/defs/colonists/units/sabre_legionnaire.rs`, `rifle_legionnaire.rs` and `weapon_conversion.rs` (`LEGIONNAIRE_CONVERSION`, carried by both forms' defs as `mode_toggle`); its client kinds `crates/game/src/kinds/colonists/{sabre,rifle}_legionnaire.rs`; its sim tests (grep `RifleLegionnaire` in `crates/sim/tests/`) and its golden (grep `legionnaire` in `crates/sim/tests/golden/colonists.rs`).
- **Each weapon keeps its own reload** is built (M1): `ModeToggleDef::keeps_reloads`, `crates/sim/src/kept_reloads.rs`. The Slinger's conversion needs only `keeps_reloads: true`.
- **Multi-hit attacks** (the salvo) are built: `AttackAttrs::hit_count` and `hit_interval`; HeadDisjointed homing projectiles too. Every `AttackAttrs` literal ends with `..AttackAttrs::BASE`.
- **The prerequisite:** a `Recipe`'s `requires` (the Bio Portal's list is in `crates/sim/src/defs/colonists/structures/bio_portal.rs`; the Exophysics Engine is `ObjectKind::ExophysicsEngine`, built in the previous phase).
- **The panels:** `crates/game/src/command_ui/interface/templates/colonists/bio_portal.rs` (its W is today a greyed `Planned::Slinger`, in `templates/planned.rs`), the Legionnaire forms' panels, and the Convert command's name and hint (`command_ui/interface/commands/table.rs`, `named("Convert to", kind)`; `crates/game/src/hud/info_panel/hint.rs`, grep `Convert to`).
- **Generated files:** the panel snapshot (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`, re-blessed with `SC_BLESS=1`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **Two defs,** `slinger_missile.rs` and `slinger_rifle.rs` under `crates/sim/src/defs/colonists/units/`, with the design's numbers: the shared profile (Silhouette, MaxHP, MaxShields, armour, sight, LightInfantry movement, BeaconCapacityCost), the Missile form's salvo (HeadDisjointed, air only, 3 missiles of 6, 2 frames apart, its phases, Range and ProjectileSpeed) and the Rifle form's weapon. The Rifle form's weapon is **the Legionnaire (Rifle)'s**: share one const between the two defs, so a retune of one moves both.
2. **`SLINGER_CONVERSION`** in `weapon_conversion.rs`: the Legionnaire's rules (4 frames, the same toggle, deferral and kept orders) on the Slinger's forms, with `keeps_reloads: true`; both forms carry it.
3. **The Bio Portal's W** trains a Slinger (Missile) for 125 SC over 192 frames, only while its owner has a finished Exophysics Engine; `Planned::Slinger` goes.
4. **The panels:** Slinger (Missile): BasicCombatUnitInterfaceState without D (Attack Ground), plus R: Convert to Slinger (Rifle). Slinger (Rifle): BasicCombatUnitInterfaceState, plus R: Convert to Slinger (Missile). The client kinds get placeholder looks like the Legionnaire's, with labels by the kinds' label rule (the label test keeps them unique).
5. **The display names (0542)** wherever the player reads them (the InfoPanel, production buttons and their hints, the Convert labels and hints): "Legionnaire (Sabre)", "Legionnaire (Rifle)", "Slinger (Missile)", "Slinger (Rifle)". In the player's guides (`docs/playtest/README.md`, `m3.md`, `m5.md`), the Legionnaires' names likewise ("Legionnaires (Sabre)" in the plural). Keep the identifiers: `ObjectKind::SabreLegionnaire` and `RifleLegionnaire`, their modules and files, stay as they are (saves and replays name them). Leave `docs/architecture/` and the computer players' comments as they are.
6. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (a test file of your own under `crates/sim/tests/`, in the program with the Colonists' tests), from the entries' Verification:
  - without an Exophysics Engine the Bio Portal refuses the Slinger; with one, it trains a Slinger (Missile) for its cost and time;
  - a Slinger (Missile) attacking an aircraft launches three homing missiles 2 frames apart, a salvo every 24 frames; each does 6, less the target's PointArmor (use an aircraft of a built faction; say which);
  - if the target dies after the first missile, the rest of that salvo is wasted;
  - a Slinger (Missile) doesn't take a ground unit as a target, by order or by itself; a Slinger (Rifle) doesn't take an aircraft;
  - R: after 4 frames a Slinger (Rifle), shooting ground units for 10 a hit; it deals the same damage at the same rate as a Legionnaire (Rifle) beside it;
  - a salvo, then R twice quickly: back in Missile form, it doesn't fire until 14 frames after the salvo's reload began.
- **The client:** the Bio Portal's W is live (greyed without an Exophysics Engine, if its other prerequisite buttons grey so); the two forms' panels; the names in the InfoPanel and the Convert labels; no attack cursor on a ground unit for a Slinger (Missile), if the client already gives other air-only attackers none.
- **One golden,** `colonists_slinger`, with the other Colonists goldens: an Exophysics Engine standing, a Bio Portal trains two Slingers; one converts to Rifle; they fight. No other golden may move.
- **QA shots** at 720p: the Bio Portal's panel with the Slinger's button; a Slinger (Missile) and a Slinger (Rifle) selected (their InfoPanel names: do they fit?); a salvo in flight at an aircraft. Find how shots are taken in `docs/architecture/qa-mode.md`. Look at each PNG yourself; give their paths in your report.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc and the panel snapshot.

## What a new kind breaks (the last entity phase left all of these for the Director)
- Tests with an exhaustive `match` on `ObjectKind` (`crates/sim/tests/robustness.rs`, `any_spawn_settings_are_handled`) and tests holding a list of every unit or every recipe of a producer (grep the Bio Portal's and the Legionnaire's kinds in `crates/sim/src/**/tests*` and `crates/game/src/command_ui/interface/tests/`).
- **Def comments:** a comment after code in a def is a citation alone or a `Placeholder (...)` mark; nothing else (`design_citations::copies`).
- **The lib tests** of both crates, not only the integration programs: `cargo test -p sc_sim --lib` and `cargo test -p space_crystals --lib`.
- **The tuning data:** `cargo test -p space_crystals --test tuning` and the data export's file list (grep `data::` tests).

## Checks
- **While you work:** the program with your sim tests, both crates' lib tests, and `cargo test --workspace --test game`.
- **At the end, once each** (start them by about 50 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**M9** builds a building's upgrade in place: `crates/sim/src/defs/structures.rs` (`StructureDef`), `sim/transform.rs`, the production and gate modules, `command.rs`, the events, and the command arms in the client and `crates/ai`. Keep out of those.

## Commits
- **One commit:** `E2: the Slinger in its two forms; the weapon forms' names (0524, 0541, 0542)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Bio Portal trains a Slinger, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its numbers or rules. No automatic switching between the forms. The Observer's name (0534) and its planned button are the next phases', not yours.
- **The mechanics:** don't change the conversion, the kept reloads, multi-hit attacks or homing; if one doesn't do what the design needs, stop and report it.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 8 lines: the two defs and their kinds' order; the conversion; the Bio Portal and its prerequisite; the panels and the names; the tests and the golden; the shots' paths and what they show; the checks; anything left.
