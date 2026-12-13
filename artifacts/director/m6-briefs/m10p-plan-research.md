# Spike M10-P: plan M10, research

**You plan; you don't build.** Read the design and the code, and write one plan file. Don't run cargo, don't edit anything in the repo, and don't commit. The Director watches your context: when told to wrap up, write the plan with what you have and mark what you didn't get to. Start no timers or sleeps.

The repo is `/home/iv/dev/space_crystals` (master). Read it in place, with absolute paths, `grep -n`, then `sed -n 'A,Bp'` for the lines you need (40 lines at most at a time; cut long lines with `| cut -c1-200`). Never read a whole large file, a log, a golden's `.json`, or the Director's plan files (`artifacts/director/*.md`) whole. Never `cd` into another directory. Write only the one plan file named below.

## Why
The Designer published the **GDO's research** (change entries 0594 to 0598): the **Arsenal**'s three level lines (Missile Weapons, Barrel Weapons, Field Armor; three levels each) and the **Career Campus**'s three one-off technologies (Shield Training, which gates the Peacekeeper's Riot Shield; Mechanical Expertise, faster and cheaper Field Engineer work, mines and drones; Improved Communications, more sight and a longer drone leash). Each GDO unit doc lists its upgrades under "Research upgrades".

Research already exists, built for the **Cults' Temple** only (M4): four technologies in two lines that raise the Augmentations' amounts. `crates/sim/src/defs/cults/research.rs` (`Tech`, `ResearchLine`, `TechDef`), `crates/sim/src/defs/structures/research.rs` (`ResearchDef`, on `StructureDef::research`), the research queue on the production queue (`QueueEntry::Research`), `crates/sim/src/sim/producers/research.rs`, `Player::techs`, `augmentation::Levels::of` and its `Research` view, the invariant `crates/sim/src/testing/invariants/research.rs`, and the Temple's panel in the client. M10 makes research general: any faction's structure, effects of many kinds, and tech gates.

The rest of the design's research is **TBD** (no techs, numbers or times): the Cults' Gunworks and Machine Shop, the Colonists' Structural Analyzer, Exophysics Engine, Fusion Core (0540: the Lancer's beam upgrade, levels TBD), Psionic Amplifier, Navigation Spire and Relay Array. Plan no content for them, but shape the system so that adding a faction's line later is data plus, at most, a new effect kind.

## How M10 will be built (the user's process; plan for it)
- **Mechanics first.** A new behaviour is a **mechanic** phase: in `crates/sim`, generic, driven by def data, unit-tested with test defs. Content (the GDO's techs, their numbers, the panels) comes in **entity** phases assembled from mechanics that exist.
- **Phases are small:** one fresh agent each, paced by its context (it hands off at about 140k; a phase of 30+ files doesn't fit one agent). Mechanics, refactors and client mechanics run on Opus; content, docs and small client UI on Sonnet. Split anything bigger.
- **One phase at a time per dependency chain;** two at once only when they share no files: name the files each phase touches.
- **Thin vertical slice first:** prefer an order where the user can research one Arsenal level early and see a unit hit harder, then widen.
- **Refactors preserve behaviour:** no golden re-blessed by a refactor. Mind the save format and the state hash (a technology is hashed by its place in a list today: adding techs must not move the Cults' hashes).
- **Changed behaviour:** Shield Training takes the Riot Shield away until researched (0595). Find the tests, goldens, soak fights and QA scenes that raise a shield today, and plan for each.
- **The computer players** (`crates/ai`) are not to be improved (the user). Plan no AI work beyond keeping them compiling and not stuck (e.g. on a greyed Raise Shield).
- **Numbers** are the design's placeholders, kept in the defs modules (data files come at the playtest).
- **A QA tail** as M8 had (MQ8): research in the soak fight (`crates/sim/tests/pairings/soak/fight.rs`) with counters, soak invariants for research's rules (`crates/sim/src/testing/invariants/`), a golden of the GDO researching and the effects landing, QA screenshot scenes of the panels (`qa/walkthrough/`), the playtest guide's M10 section (`docs/playtest/`), and the Director's runs (`ai_games`, the full soak, the perf A/B).

## Read
1. **The design** (`/home/iv/dev/space_crystals/artifacts/designer/design/`), short files and sections:
   - `core/tech_and_research.md` (all of it, 67 lines);
   - `factions/gdo/structures/arsenal.md > Research` and its panel section, `factions/gdo/structures/career_campus.md > Research` and its panel;
   - the "Research upgrades" section of each GDO unit and structure that has one (`grep -ln 'Research upgrades' factions/gdo -r`);
   - only the sections those cite: `systems/combat.md` (where a flat damage bonus applies, area damage totals, armor), `systems/controls/interface.md` (a research panel, Cancel Upgrade, greyed buttons and their reasons, "Requires <tech>"), the Peacekeeper's Riot Shield, the Field Engineer's construction and repair, the Twister's Buy Mine, the Drone Operator's Build Drone and the drone's leash;
   - `factions/cults/structures/temple.md > Research (first set)` and `factions/cults/augmentation.md > Research applies to everyone`, for what exists.
2. **The change entries** 0594, 0595, 0596, 0597, 0598 and 0540 in `/home/iv/dev/space_crystals/artifacts/designer/changes/`: their Implementation impact and Verification. 0467 (its part 3, Tech Gates) if it bears on gates.
3. **The code,** to find what exists. Start from `/home/iv/dev/space_crystals/ARCHITECTURE.md` (the core sections only) and grep `docs/architecture/*.md` for "research" and "tech" before opening code. Find:
   - **research today:** the files above; how a tech is queued, refunded, cancelled and completed; what checks run at queueing (prerequisites, no duplicates across structures); what is saved and hashed; how the client's Temple panel is built (`crates/game/src/command_ui/`, its templates);
   - **effects:** where a hit's damage is computed (and the distance falloff, area damage), armor, SightRange, construction time and repair rate and cost (Field Engineer), the Twister's mine purchase and the Drone Operator's drone build times, the drone's leash; for each, how a per-player modifier read at use time would fit, versus changing the unit's stats, and what "applies at once to work in progress" needs;
   - **tech gates:** how unmet TechPrerequisites grey a production button today, and how the Peacekeeper's Raise Shield (a mode toggle, `ModeToggle`) would be refused and greyed with "Requires Shield Training";
   - **the client:** what shows a unit's upgrade levels or a structure's research queue today, if anything.

## What to write
One file, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m10-plan.md`, at most about 250 lines:
1. **Scope:** what exists and what is new, in one short table.
2. **Mechanics:** general technologies across factions; research structures beyond the Temple; the effect kinds (a flat damage bonus by weapon line, armor, sight, work speed and cost multipliers, a leash, a tech gate); retroactivity and work in progress. For each: the design sections; what exists in code (files, types, functions) and what is new; a sketch of its data (def fields, player state, where it is read); the save and hash impact; the tests that would show it.
3. **Phases:** each with an id (`M10-…`, the QA tail `MQ10…`), a title, the model, what it does in 3 to 6 bullets, the files it touches, and what it comes after.
4. **Order:** the chains, which phases can run two at once (no shared files), and the first point the user can research something and see it work.
5. **Question drafts:** gaps, contradictions or ambiguities in the design that block or bend a phase, each with the options you see and what each means for the code. Purely technical choices are not questions: put them in 6.
6. **Technical decisions** for the Director, with your recommendation.

Say at the top the master commit you read (`git -C /home/iv/dev/space_crystals log -1 --format=%h`).

## Report
At most 10 lines: the plan's path, the phases by kind, the first playable point, the questions drafted, and the riskiest part.
