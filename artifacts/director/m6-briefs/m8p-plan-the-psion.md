# Spike M8-P: plan M8, the Psion

**You plan; you don't build.** Read the design and the code, and write one plan file. Don't run cargo, don't edit anything in the repo, and don't commit. The Director watches your context: when told to wrap up, write the plan with what you have and mark what you didn't get to. Start no timers or sleeps.

The repo is `/home/iv/dev/space_crystals` (master). Read it in place, with absolute paths, `grep -n`, then `sed -n 'A,Bp'` for the lines you need. Never read a whole large file, a log, or the Director's plan files (`artifacts/director/*.md`) whole. Never `cd` into another directory.

## Why
The Designer published the Colonists' **Psion** (change entries 0567, 0568) and moved stasis into its own mechanic doc (0566). M7 built every other designed Colonists object, including **stasis** (the Shield Battery's Stasis Shield), **targeted unit casts** that work like a turret (`Sim::casts_at_once`, `crates/sim/src/sim/cast_on.rs`), the **Transporter's Transport** (a unit moved to another spot) and the **Psionic Amplifier**. M8 is the Psion: one unit, three new mechanics (Ability Cooldowns, Disable (tether), Anchored Teleport) and its Preserve (a self-cast stasis).

## How M8 will be built (the user's process; plan for it)
- **Mechanics first.** A new behaviour is a **mechanic** phase: in `crates/sim`, generic, driven by def data, unit-tested with test defs. The unit is an **entity** phase: its def, recipe, panel, the client, QA screenshots, a golden and the docs, assembled from mechanics that exist.
- **Phases are small:** one fresh agent each, paced by its context (it hands off at about 140k). Mechanics, refactors and client mechanics run on Opus; entity assembly, docs and small client UI on Sonnet. Split anything bigger.
- **One phase at a time per dependency chain;** two at once only when they share no files. **M9** (the game flow and menus: the main menu, the Custom Game screen, replays; client only) will run beside M8, so name the client files each M8 phase touches.
- **Thin vertical slice first:** prefer an order where the user can train a Psion and fight with it early (its def, melee attack and production), then add the abilities.
- **The computer players** (`crates/ai`) are not to be improved (the user). Plan no AI work beyond keeping them compiling.
- **Numbers** are the design's placeholders, kept in the defs (`crates/sim/src/defs/colonists/`).
- **A QA tail** as M7 had (MQ7): the Psion in the soak fight (`crates/sim/tests/pairings/soak/fight.rs`), soak invariants for the new mechanics (`crates/sim/src/testing/invariants/`; e.g. the I5 check's `teleported` set must learn the Phase Shift; a disabled vehicle doesn't move or fire), the seed sweep, `ai_games`, the perf A/B, the playtest guide's M8 section (`docs/playtest/`).

## Read
1. **The design** (`/home/iv/dev/space_crystals/artifacts/designer/design/`), short files:
   - `factions/colonists/units/psion.md`; `systems/mechanics/ability_cooldowns.md`, `disable.md`, `anchored_teleport.md`, `stasis.md`;
   - only the sections these cite: `systems/mechanics/energy_and_effects.md` (Targeted unit cast, Cast source, a targeted point cast), `factions/colonists/structures/bio_portal.md` (Produces), `psionic_amplifier.md`, `fusion_core.md > Research`, `systems/combat.md > Melee`, `systems/controls/interface.md > Pressing an unavailable command`, `systems/controls/selection.md > No smart-casting`, `factions/colonists/units/transporter.md > Transport` (the arrival Phase Shift copies).
2. **The change entries** 0566, 0567, 0568 in `/home/iv/dev/space_crystals/artifacts/designer/changes/`: their Implementation impact and Verification.
3. **The code,** to find what exists for each mechanic. Start from `/home/iv/dev/space_crystals/ARCHITECTURE.md` (the core sections) and grep `docs/architecture/*.md` and `docs/*.md` for a keyword before opening code. Find:
   - **cooldowns:** anything with an ability cooldown today (the GDO Radar Station's Scan? other energy-free casts?), as opposed to an attack's cooldown phase;
   - **stasis:** `crates/sim/src/stasis*` and how a unit's clocks pause in it (M7a), how a cast puts one in it, `Reject::TargetInStasis`; what a self-cast needs;
   - **a shut-down unit that still takes damage:** how stasis and the Transport's delay hold a unit (`stasis::holds`, `transport::in_delay`), held orders, killed momentum; the deploy, burrow, load and unload commands a disabled vehicle must refuse; which unit bases count as ground vehicles (Wheeled, Tracked, Hover, Mech, a DrillUnit on the surface);
   - **projectiles:** the sim's projectiles (`crates/sim/src/combat/`), and how a non-damaging projectile that flies over everything, seen by all, giving no vision, would fit; its client drawing;
   - **teleport arrival:** the Transport's placement at the nearest free walkable spot, and the movement invariants' teleport set;
   - **production:** the Bio Portal's recipes, the `Planned` buttons (`crates/game/src/command_ui/interface/templates/planned.rs`), unit prerequisites;
   - **melee:** the Legionnaire (Sabre)'s melee attack def and the Fusion Core's energy weapon upgrades;
   - **the client:** `crates/game/src/kinds/colonists/`, the panels (a button that becomes another ability while a projectile flies; a cooldown's time left shown on a button: does any button show one today?), a line between two units (the Laser Battery's held beam?), a unit's "disabled" look.

## What to write
One file, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m8-plan.md`, at most about 250 lines:
1. **Scope:** what exists and what is new, in one short table.
2. **Mechanics:** Ability Cooldowns, Disable (tether), Anchored Teleport, Preserve (a self-cast stasis, no early release), the cooldown pause in stasis. For each: the design sections; what exists in code (files, types, functions) and what is new; a sketch of its data (def fields, object state, where it runs in the tick); the save and hash impact; the built mechanics it meets (stasis, the Transport, crushing, deploy and burrow, the Laser Battery relay, detection); its tests (from the entries' Verification); its soak invariants; its risks.
3. **Phases:** each with an id (`M8-…`), a title, the model, what it does in 3 to 6 bullets, the files it touches, and what it comes after.
4. **Order:** the chains, the first point the user can train and fight with a Psion, and which phases' client files M9 must keep out of.
5. **Question drafts:** gaps, contradictions or ambiguities in the design that block or bend a phase, each with the options you see and what each means for the code. Purely technical choices are not questions: put them in 6.
6. **Technical decisions** for the Director, with your recommendation.

Say at the top the master commit you read (`git -C /home/iv/dev/space_crystals log -1 --format=%h`).

## Report
At most 10 lines: the plan's path, the phases by kind, the first playable point, the questions drafted, and the riskiest mechanic.
