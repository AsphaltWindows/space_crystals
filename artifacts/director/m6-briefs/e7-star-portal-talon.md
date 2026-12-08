# Task E7: the Star Portal (the Heavy Portal's upgrade) and the Talon, the Colonists' combat glider (design changes 0543, 0549)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **This is an entity phase**: you assemble a structure and a unit from what exists; no new mechanic. Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need: copy from the models below instead of reading widely.

## Your starting point
Your worktree starts at origin/master. Bring in E5 (the Plasma Turret and its golden `colonists_plasma_turret`), which the Director is gating now: `git merge --ff-only worktree-agent-a82592515a5f613cc`. Your golden comes after its golden in every list and count. If the gate finds something, the Director tells you.

## The design
- **The structure:** `factions/colonists/structures/star_portal.md` (28 lines, all of it) and `factions/colonists/structures/README.md > Portal Upgrade Line` (`> Upgrading a portal`) and `> Portals` (`> Portal Exits`).
- **The unit:** `factions/colonists/units/talon.md` (36 lines, all of it): a glider, its turret, its attack, its placeholder stats (cite the heading above them: the design-citation test checks headings).
- **The change entries** `artifacts/designer/changes/0543-talon.md` and `0549-portal-upgrade.md` (its Star Portal numbers): their Verification is your acceptance.

## As built (your models)
- **A portal upgraded in place:** the Heavy Portal (E3, `git show d0c456d1 --stat`): `crates/sim/src/defs/colonists/structures/heavy_portal.rs` (its `upgrade: None` becomes the Star Portal's recipe) and the Bio Portal's `upgrade: Some(Recipe {..})` (`bio_portal.rs`), the mechanic `StructureDef::upgrade` (M9), the client's Heavy Portal panel (`crates/game/src/command_ui/interface/templates/colonists/heavy_portal.rs`: `(11, Planned::StarPortal)` becomes the live Upgrade button, as the Bio Portal's is).
- **A glider:** the Cults Sparrow (`crates/sim/src/defs/cults/units/sparrow.rs`; its turret, Stop and Hold Position as the Talon's) and the GDO Dragonfly (`crates/sim/src/defs/gdo/units/dragonfly.rs`). Their client kinds: `crates/game/src/kinds/cults/sparrow.rs`.
- **An air unit out of a portal's energy doorway:** the Observer (E6, `crates/sim/src/defs/colonists/units/observer.rs`, from the Robo Portal).
- **A FullyConnected turret attack:** the Lancer (E4, `crates/sim/src/defs/colonists/units/lancer.rs`) and the Plasma Turret (E5, `plasma_turret.rs`): its shot drawn as `ShotStyle::Streak`, as the Talon's bolt is.
- **The Talon's energy-weapon upgrade** (`fusion_core.md > Research`) isn't in the game: the Fusion Core's research isn't built. Leave it out and say so.

## Goal
1. **The Star Portal,** `crates/sim/src/defs/colonists/structures/star_portal.rs`, `StarPortal` appended to `kind_registry!` (`crates/sim/src/defs.rs`): its placeholder stats; obtained only by upgrading a Heavy Portal in place (200 Space Crystals, 640 frames), never warped in; it produces the Talon (Q) and nothing else; its exits are the portals' energy doorway.
2. **The Talon,** `crates/sim/src/defs/colonists/units/talon.rs`, `Talon` appended after it: a glider with the design's placeholder stats (IdleSpeed 5, MaxSpeed 11, MaxCentripetalAcceleration 0.4, idle circle 1.5 grid units, SeparationRadius 56); a turret of ±30° turning 8°/frame; a FullyConnected attack at air and ground, Damage 8, Range 5 grid units, Aim 2, Firing 1, Cooldown 2, Reload 5; unlimited ammo (it never rearms); trained at the Star Portal for 175 Space Crystals over 400 frames, BeaconCapacityCost 3; out of the doorway already flying, never landing.
3. **The client:** the Star Portal's kind (label `SP`, a portal's look) and panel (Q Talon, X Cancel Production, C Set Rally Point; no upgrade); the Heavy Portal's Upgrade button live; the Talon's kind (label `TA`, a glider's look, its bolt drawn as `ShotStyle::Streak`) and its panel (BasicCombatUnitInterfaceState, as the Sparrow's).
4. **The computer players** (`crates/ai`): only what no longer compiles.

## Tests
- **The sim** (`crates/sim/tests/talon.rs` beside the Lancer's `lancer.rs`): a Heavy Portal upgraded to a Star Portal (cost and time; the Heavy Portal's production stopped during the upgrade, as M9 built); the Star Portal can't be warped in; a Talon trained there leaves the doorway flying; its stats; 0543's Verification (its attack on an aircraft and on a ground unit, a bolt every 10 frames, never missing; its turn radius at full speed about 300 su; it circles when idle; Hold Position).
- **The client:** the Heavy Portal's Upgrade button live; the Star Portal's panel; the Talon's panel.
- **One golden,** `colonists_star_portal`, beside the other Colonists goldens: a Heavy Portal upgraded to a Star Portal trains a Talon, which shoots down an enemy aircraft. Added to the goldens' list and count (`golden/main.rs`, `crates/game/tests/replay.rs`, `docs/architecture/replays-and-golden-hashes.md`) after the latest. No other golden may move.
- **The docs:** `docs/architecture/sim-scenarios-and-tests-factions.md` (the Colonists' part), the regenerated controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`), the panel snapshot (`SC_BLESS=1`), and the player's guide where it lists what is planned (`grep -rln 'Star Portal' docs/playtest`).
- **No QA shots:** the Director takes them.

## Checks
- **While you work:** `cargo test -p sc_sim --test <the program with talon.rs>` and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (it refuses quoted design text after a citation in comments: cite, don't quote) and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **M7b's finisher**, then the relay's rerouting (Stasis's interactions; 0563, 0564) in the sim: `stasis.rs`, `sim/stasis/`, `orders.rs`, `transport.rs`, `carry.rs`, `movement/` (`crush`, `yielding`, `air`, `glider`, `separate`, `collide`), `buffs`, `sim/cast_on.rs`, `sim/gate/reject.rs`, `relay.rs`. Keep out of those: an entity needs none of them.

## Commits
- **One commit:** `E7: the Star Portal and the Talon (0543, 0549)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once a Heavy Portal upgrades into a Star Portal. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design:** don't change its numbers. Leave the further air units and the Navigation Spire's requirement unbuilt (not designed).
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the Star Portal (its place, its upgrade recipe); the Talon (glider, turret, attack); the client kinds and panels; the tests and the golden; the docs; the checks and anything left.
