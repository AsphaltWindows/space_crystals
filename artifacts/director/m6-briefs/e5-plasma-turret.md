# Task E5: the Plasma Turret, the Colonists' anti-ground defence (design change 0529)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **This is an entity phase**: you assemble a structure from what exists; no new mechanic. **The Skysling (E1b) is your model throughout**: the same kind of building, warped in from the same menu, one slot to its right. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need.

## Your starting point
Your worktree starts at origin/master. Bring in E8b (the Transport's minimap pick, shimmer and its golden `colonists_transporter`), which the Director is gating now: `git merge --ff-only worktree-agent-a14f3e12f66294c55`. Your golden comes after its golden in every list and count. If the gate finds something, the Director tells you.

## The design
- **The structure:** `factions/colonists/structures/plasma_turret.md` (20 lines, all of it): its TechPrerequisite, its AttackAttributes and its placeholder stats (cite the heading above them: the design-citation test checks headings).
- **The change entry** `artifacts/designer/changes/0529-plasma-turret.md`: its Verification is your acceptance.
- `factions/colonists/economy.md > Warp In` (`> Constructs List`) and `factions/colonists/structures/README.md > Tech Model` (defensive structures are the exception: the Plasma Turret needs a Fusion Core).

## As built
- **The model, the Skysling:** its def (`crates/sim/src/defs/colonists/structures/skysling.rs`), its recipe in the Beacon's Warp In list (`crates/sim/src/defs/colonists/structures/beacon.rs`, a `Recipe` whose `requires` names the kind that must stand), its client kind (label `SK`, `Look::Turret`), its tests (`crates/sim/tests/skysling.rs`) and its golden (`colonists_skysling`, in `crates/sim/tests/golden/colonists.rs`). Do for the Plasma Turret what was done for it: `git show 2bd7b3ad --stat` lists every file it touched.
- **The Fusion Core** is built (E1a): a plain building, warped in from the same menu.
- **The attack's model:** the Syndicate Laser Turret (`crates/sim/src/defs/syndicate/structures/laser_turret.rs`): its targeting (the nearest; it keeps its target) is the one the design asks for. A FullyConnected attack: instant, can't miss, its damage landing at the end of Firing (`crates/sim/src/defs/colonists/units/rifle_legionnaire.rs` has one).
- **The streak:** `ShotStyle::Streak` (C1: a short segment travelling along the shot; `crates/game/src/combat_effects/beams.rs`, `beams::style_of`). No kind uses it yet: the Plasma Turret is the first, through its `ClientKind::shot`.
- **The menu:** `crates/game/src/command_ui/interface/templates/colonists/beacon.rs`, `WARP_IN_ADVANCED`: `Some(P(PlasmaTurret))`, a `Planned` entry, becomes `Some(W(PlasmaTurret))`; the `Planned::PlasmaTurret` variant goes if nothing else uses it, and the menu's doc comment ("the Plasma Turret not in the game yet") is made true.
- **Generated files:** the panel snapshot (`crates/game/src/command_ui/interface/tests/panels.snapshot.txt`, re-blessed with `SC_BLESS=1`) and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **The def,** `crates/sim/src/defs/colonists/structures/plasma_turret.rs`, `PlasmaTurret` appended at the end of `kind_registry!` (`crates/sim/src/defs.rs`): the design's placeholder stats (2x2, AAAA, 250 HP, 50 Shields, armour 2/8, sight 7, Groupable); warped in from the Beacon for 150 Space Crystals over 400 frames, only once its owner has a Fusion Core.
2. **Its attack:** FullyConnected, single target, ground only; Damage 20, Range 6 grid units, MinRange 0; Aim 4, Firing 2, Cooldown 4, Reload 10 (a 20-frame cycle); targeting as the Laser Turret's.
3. **The Beacon's Warp In (Advanced):** the Plasma Turret live, greyed with its requirement until a Fusion Core stands, as the Skysling is until an Exophysics Engine stands.
4. **Its client kind:** a placeholder look like the Skysling's, label `PT`, its shot drawn as `ShotStyle::Streak`. Its panel has no commands beyond selection.
5. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (`crates/sim/tests/plasma_turret.rs`, in the program that holds `skysling.rs`): the Warp In refused without a Fusion Core and going through with one; a finished turret's stats; 0529's Verification: a hit of 20 at the end of each Firing, every 20 frames, on the nearest ground unit within 6 grid units, never missing; no air target taken; it keeps its target while a nearer one comes.
- **The client:** the Warp In (Advanced) menu's Plasma Turret greyed without a Fusion Core and live with one; a selected Plasma Turret shows an empty command panel; its kind's shot style is `Streak`.
- **One golden,** `colonists_plasma_turret`, beside `colonists_skysling`: a Beacon warps in a Fusion Core, then a Plasma Turret, which kills an enemy ground unit walking into its range. Added to the goldens' list and count (`golden/main.rs`, `crates/game/tests/replay.rs`, `docs/architecture/replays-and-golden-hashes.md`) as `colonists_skysling` was. No other golden may move.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc, the panel snapshot, and the player's guide where it lists what is greyed or planned (`grep -rln 'Plasma Turret' docs/playtest`).
- **No QA shots:** the Director takes them.

## Checks
- **While you work:** `cargo test -p sc_sim --test <the program with plasma_turret.rs>` and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **M7a-3, then M7a-4** (Stasis, frozen in time) in the sim: `shields.rs`, `energy.rs`, `buffs`, `regeneration_field.rs`, `patches`, `hp_restoration`, `stasis.rs`, `sim/stasis/`, `sim/transform.rs`, `vehicle_deploy.rs`, `toggle.rs`, `stock.rs`. Keep out of those: a structure's def needs none of them.

## Commits
- **One commit:** `E5: the Plasma Turret (0529)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the Plasma Turret warps in. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers. Leave the refineries planned.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines: the def, its kind's place and its recipe; the attack; the Warp In menu; the client kind and its streak; the tests and the golden; the docs; the checks and anything left.
