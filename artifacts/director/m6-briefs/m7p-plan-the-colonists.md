# Spike M7-P: plan M7, the Colonists' remaining content

**You plan; you don't build.** Read the design and the code, and write one plan file. Don't run cargo, don't edit anything in the repo, and don't commit. **Your budget is 75 tool calls, a hard limit**: at about 60 of them, write the plan with what you have, and mark what you didn't get to.

The repo is `/home/iv/dev/space_crystals` (master). Read it in place, with absolute paths, `grep -n`, then `sed -n 'A,Bp'` for the lines you need. Never read a whole large file, a log, or the Director's plan files whole. Never `cd` into another directory.

## Why
The user (2026-12-07): "We completed most of the designs for colonist units (although not all, so you can begin working on them)". Every Cults object designed is built, so M7 is the Colonists' designed content that isn't built yet. The Colonists built so far: the Beacon, the Bio Portal, the Egress Node and the Robo Portal; the Drone and the Legionnaire's two forms (Weapon Conversion). The rest show as greyed `Planned` buttons (`crates/game/src/command_ui/interface/templates/planned.rs`).

## How M7 will be built (the user's process; plan for it)
- **Mechanics first.** A new behaviour is a **mechanic** phase: in `crates/sim`, generic, driven by def data, shaped for every unit the design gives it, unit-tested with test defs. A unit or structure is an **entity** phase: its def, recipe, panel, the client, QA screenshots, a golden and the docs, assembled from mechanics that exist. A unit with a new behaviour waits for that mechanic's phase.
- **Phases are small:** one fresh agent each, 45 to 80 tool calls. Mechanics, refactors and movement run on Opus; entity assembly, docs and small client work on Sonnet. Split anything bigger.
- **One phase at a time per dependency chain.** Two phases run at once only when they share no files.
- **Thin vertical slices first:** prefer an order where the user can play new Colonists content early (a portal and its first unit) over building every mechanic before any unit.
- **The computer players** (`crates/ai`) are not to be improved (the user). Plan no AI work beyond keeping them compiling.
- **Numbers** are the design's placeholders, kept in the defs (`crates/sim/src/defs/colonists/`), tunables in `crates/sim/src/tuning/`.

## Read
1. **The design** (`/home/iv/dev/space_crystals/artifacts/designer/design/`), all short files:
   - `factions/colonists/units/*.md` and `factions/colonists/structures/*.md`, their READMEs, and `factions/colonists/economy.md` (grep it for what you need: refined resources, Warp In);
   - the mechanics they use, in `systems/mechanics/`: `multi_hit_attacks.md`, `damage_by_distance.md`, `multiple_weapons.md`, `damage_ramp.md`, `stealth_and_detection.md`, and in `energy_and_effects.md` and `modes.md` only the sections the units cite;
   - `systems/combat.md`, `core/vision.md` and `core/tech_and_research.md`: only the sections the units cite.
2. **The change entries** in `/home/iv/dev/space_crystals/artifacts/designer/changes/`, for their Implementation impact and Verification: 0521, 0522, 0524 to 0526, 0528, 0529, 0531 to 0547. Skim; the design docs are the spec.
3. **The code,** to find what exists for each mechanic. Start from `/home/iv/dev/space_crystals/ARCHITECTURE.md` (the core, read it) and grep `docs/architecture/*.md` for a keyword before opening code. Likely places:
   - **combat:** `crates/sim/src/combat/` (phases, `attack_speed.rs`, targeting, projectiles, area), `crates/sim/src/defs/units/attack.rs` (`AttackAttrs`, one attack per unit today?), turrets;
   - **energy, casts, buffs, toggles, auras:** `crates/sim/src/pool.rs`, `energy*`, `buffs*`, `toggle.rs` (one `ModeToggle` for the Riot Shield and Weapon Conversion), the order queue and casts (`command*`, `orders*`);
   - **hidden objects:** `crates/sim/src/vision/hidden.rs` and wherever mines, Syndicate expansions, lowered Laser Turrets and burrowed units are hidden today;
   - **movement models:** hover vehicles, gliders, tracked vehicles (`crates/sim/src/movement/`); which built units use each;
   - **production:** portals, Warp In, upgrades in place (does any faction upgrade a building in place?), unit prerequisites, refined resources and refineries;
   - **the client:** `crates/game/src/kinds/colonists/`, the panels (`command_ui/interface/templates/`), beams drawn held on a target (the Laser Battery's).

## What to write
One file, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m7-plan.md`, at most about 350 lines:
1. **Scope:** one table of every Colonists unit, structure and research line in the design: built, or not; its design file; the mechanics it needs; and whether it can be built now or waits on the design (stats or costs TBD, a unit not designed yet, like the psionic unit, the large aircraft and the research levels).
2. **Mechanics:** each new mechanic or extension the content needs. For each: the design sections; what exists in code (files, types, functions) and what is new; a sketch of its data (def fields, object state, where it runs in the tick); the save and hash impact; the built objects it changes (stealth and detection reaches the mines, the expansions, the lowered turrets and the burrowed units); the tests (from the entries' Verification); risks.
3. **Phases:** mechanic, refactor and entity phases. Each with an id, a title, the model, a budget (45 to 80 calls), what it does in 3 to 6 bullets, the files it touches, and what it comes after.
4. **Order:** the chains, which phases could run side by side (no shared files), and the first point the user could play new Colonists content.
5. **Question drafts:** gaps, contradictions or ambiguities in the design that block or bend a phase, each with the options you see and what each means for the code. Purely technical choices are not questions: put them in 6.
6. **Technical decisions** for the Director, with your recommendation.

Say at the top the master commit you read (`git -C /home/iv/dev/space_crystals log -1 --format=%h`).

## Report
At most 12 lines: the plan's path, the phase count by kind, the first playable point, the questions drafted, and the riskiest mechanic.
