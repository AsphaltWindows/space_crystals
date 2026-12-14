# Task M11-M1: Advanced Mechanics' one-offs: Reinforced Barrels and Advanced Minelaying (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acaf15ca474cd6b62/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 built the GDO's research: the Arsenal's lines, the Career Campus's one-offs (Shield Training, Mechanical Expertise, Improved Communications) and Advanced Mechanics' two armour lines. The design now gives Advanced Mechanics two one-offs:
- **Reinforced Barrels**: longer Range for barrel weapons: Artillery Rig +2 GU (12 → 14; its MinRange unchanged), Twister +2 (6 → 8; its machine gun, not its mines), Peacekeeper +1 (4 → 5, both forms);
- **Advanced Minelaying**: the Twister's mines get +4 / +4 armour (12 / 12 → 16 / 16), mines already laid included, and its stop to lay a mine goes from 16 frames to 8.

Each costs 150 Space Crystals and 4 Supplies and takes 960 frames, with no requirement beyond Advanced Mechanics. Research applies at once to every unit on the map. A longer Range widens what a unit engages by itself, since the acquisition reach's weapon part follows the current Range; its sight part keeps the type's unresearched SightRange (that is how Improved Communications is built already).

This phase is the sim. The client's panel (E and R) comes in a later phase, unless a client test demands a key for every offered technology (see Goal 4).

## The design (cite locations, never quote)
`factions/gdo/structures/advanced_mechanics.md > Research` (`> Reinforced Barrels`, `> Advanced Minelaying`, `> Panel`); `core/tech_and_research.md > Research > Shared Rules`; `systems/controls/behaviors.md > Acquisition reach`; `factions/gdo/units/twister.md > Mines`; the `> Research upgrades` sections of `factions/gdo/units/{artillery_rig,twister,peacekeeper}.md`. The change entries: `/home/iv/dev/space_crystals/artifacts/designer/changes/0601-reinforced-barrels.md` and `0602-advanced-minelaying.md` beside it (their Verification).

## The map (line numbers on master, approximate)
- **Techs:** `pub enum Tech` (`defs/research.rs` line 22), its `ALL` list (around line 65 and 117-125), and a test pinning each tech's index and JSON name (line 428). **New variants go at the end of the enum:** the state hash hashes a fieldless enum by its declaration index, so a variant inserted before others changes every hash after it.
- **One-off defs:** `defs/gdo/campus_research.rs` (`one_off(...)`: `SHIELD_TRAINING` line 30, `MECHANICAL_EXPERTISE` 37, `IMPROVED_COMMUNICATIONS` 66) is the model; Advanced Mechanics' lines and its offers are in `defs/gdo/mechanics_research.rs`.
- **Effects:** `pub enum Effect` (`defs/research.rs` line 252: `Work`, `RepairPrice`, `Sight`, `Leash`), looked up through `TechEffects` (`crates/sim/src/tech_effects.rs`: `time`, `repair_price`, `sight`, `leash` at lines 65-92). A new effect is a new variant and a new query, as `Sight` is.
- **Range:** `AttackAttrs::range` (`defs/units/attack.rs` line 76). `combat::weapons(o, research, slots)` (`combat.rs` line 196) already applies research (the weapon lines' Damage) to an object's weapons; `combat::weapons_in_hand` (line 232) doesn't. Find where Range is read for firing, for the acquisition reach and for the gate's range checks (a deployed Artillery Rig can't move to a target: grep `range` in `crates/sim/src/sim/gate/` and `orders/reach.rs`), and route them through one place that knows the research. Leave MinRange as it is.
- **Mines:** the mine's def (`defs/gdo/mine.rs`: `armor` line 22, `lay_frames: 16` line 28); the stop (`orders/lay_mine.rs` line 28-34, `mines::carried(unit.kind)...lay_frames`). Armour with research: `Object::armor_with(research)` (described in `docs/architecture/combat.md` line 71-73).
- **Tests to copy:** `crates/sim/tests/campus_research/` (a module of the `sim_gdo_colonists` test program) tests the Career Campus's one-offs end to end; `crates/sim/tests/mechanics_research/` tests Advanced Mechanics' lines.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The two techs**, offered by Advanced Mechanics, with their costs, frames and no extra requirement. A unit test of their data.
2. **Reinforced Barrels**: the Range effect on the Artillery Rig (+2), the Twister's machine gun (+2) and the Peacekeeper (+1, both its kinds), read wherever Range decides firing, acquisition and the gate's range checks. Tests (end to end, the tech granted with `TestSim::grant_at(tick, player, tech)` where the research itself isn't the subject):
   - a Peacekeeper opens fire on an enemy 5 GU away (edge to edge) only after the research, and a unit already on the map gets it at once;
   - a deployed Artillery Rig fires at (or is allowed to target) a spot or an enemy 14 GU away after the research, not before; its MinRange unchanged;
   - a Twister shoots a seen aircraft at 8 GU after it; its mines unaffected;
   - an idle researched Peacekeeper acquires an enemy at its new Range by itself.
3. **Advanced Minelaying**: mine armour +4 / +4 for mines laid before and after, and the stop 16 → 8 frames. Tests:
   - after the research, an existing mine takes 4 less damage from a single-target hit (a 20-damage hit does 4, not 8);
   - a Twister laying a mine stops for 8 frames, not 16. If Mechanical Expertise also changes this stop, say how they combine in your report, and test what the design says.
4. **The client**, only if the workspace tests fail for want of a key: then add E (Reinforced Barrels) and R (Advanced Minelaying) to `crates/game/src/command_ui/interface/templates/gdo/advanced_mechanics.rs`, as the Career Campus's one-offs are written in `career_campus.rs` beside it, and regenerate the panels' snapshot as its test says. Otherwise leave the client alone and say so.
5. **Research completed, the whole suite.** The soak's GDO side researches at random (`crates/sim/tests/pairings/soak/labs.rs`): leave it; if a soak or invariant test fails because of the new techs, report it.
6. **Docs:** `docs/architecture/combat.md` (the upgrade paragraphs, line 59-73) and the research doc (`docs/architecture/production.md`, grep `Improved Communications`). Cite design locations; never quote them.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_gdo_colonists mechanics_research::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M11-S1** (the Grenadier's Sonic Grenade): `crates/sim/src/buffs.rs`, `crates/sim/src/defs/cults/abilities.rs`, `crates/sim/src/defs/syndicate/`, the cast orders under `crates/sim/src/orders/` and `orders/registry.rs`, `crates/sim/src/sim/gate/`, `crates/sim/tests/` modules of `sim_syndicate`.
- **M11-G** (a glider's Attack-move leash, in `crates/sim/src/orders/travel.rs`'s `acquire` and `pursue`) is being merged.

Keep out of their files. If Range must be read in `orders/travel.rs` or `orders/reach.rs`, prefer giving it to them through the weapons they already receive (`combat::weapons`), so that those files don't change.

## Commit
One commit, `M11-M1: Advanced Mechanics' one-offs: Reinforced Barrels (Range) and Advanced Minelaying (mine armour, laying time)`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Goldens:** none may move (the computer players don't research). One that moves means a change reached unresearched units: find why.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the techs and effects, and where Range is now read with research;
- the tests (names), each with what it shows;
- the client: touched or not;
- anything found;
- the checks (each, green or not).
