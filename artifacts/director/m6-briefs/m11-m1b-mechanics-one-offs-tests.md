# Task M11-M1b: Advanced Mechanics' one-offs, finished: tests, kept research, docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**The phase before you ran out of context.** Its map is below: trust it, start from it, and read only the lines each edit needs.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (it compiles), seed your build cache, and build, in the background:
`git cherry-pick 5200a465 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab25268bb6f5e1407/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
Advanced Mechanics' two one-offs (150 Space Crystals + 4 Supplies, 960 frames, no requirement beyond Advanced Mechanics):
- **Reinforced Barrels**: Range +2 GU for the Artillery Rig (12 → 14; MinRange unchanged), +2 for the Twister's machine gun (6 → 8; not its mines), +1 for the Peacekeeper (4 → 5). A longer Range widens what a unit engages by itself (the acquisition reach's weapon part).
- **Advanced Minelaying**: the Twister's mines +4 / +4 armour (12 / 12 → 16 / 16), mines already laid included; its stop to lay a mine 16 → 8 frames.

## The design (cite locations, never quote)
`factions/gdo/structures/advanced_mechanics.md > Research` (`> Reinforced Barrels`, `> Advanced Minelaying`); `core/tech_and_research.md > Research > Shared Rules`; `systems/controls/behaviors.md > Acquisition reach`; `factions/gdo/units/twister.md > Mines`; `core/game_rules.md > On Defeat` (research is kept, frozen at the defeat, and keeps applying to the former units). The change entries: `/home/iv/dev/space_crystals/artifacts/designer/changes/0601-reinforced-barrels.md` and `0602-advanced-minelaying.md` beside it (their Verification).

## What the earlier commit holds (it compiles; no test has run)
- `defs/research.rs`: `Tech::ReinforcedBarrels` (index 22), `Tech::AdvancedMinelaying` (23), at the end; `ALL`, `Techs`, the `TECHS` table and the index/JSON-name test include them. `Effect::Range { kinds, gu }` (matched against the unit's form, `toggle::form`), `Effect::Armor { kinds, armor }`, `Job::LayMine` (its `done_by`: the unit's stock item has a `mine` def).
- `defs/gdo/mechanics_research.rs`: a `one_off()` helper; `REINFORCED_BARRELS` (Range +2 `ArtilleryRigDeployed` and `Twister`, +1 `Peacekeeper`; the mobile Rig has no attack and the Shielded Peacekeeper no weapon); `ADVANCED_MINELAYING` (`Armor` +4 / +4 on `Mine`, `Work { Twister, LayMine, 1/2 }`); the unit test `the_one_offs_follow_the_design`. `structures/advanced_mechanics.rs` offers both.
- `augmentation/levels.rs`: `Research::effects(owner)`, the owner's completed techs' effects (nothing for `Source::Everyone`).
- `tech_effects.rs`: `range(o, research) -> f32` (the owner's, or a defeated owner's kept research), `armor(o, research) -> Armor`, `time(research, owner, kind, job) -> Ratio`.
- `combat.rs` `weapons()`: adds `tech_effects::range` to every weapon's range after the Damage upgrades, so firing, the acquisition reach and approach, attack-ground and occupant fire read it (`orders/travel.rs` and `reach.rs` untouched).
- `popup.rs` `Object::armor_with`: adds `tech_effects::armor` (a fully lowered pop-up keeps its underground armour).
- `orders/lay_mine.rs`: `run(until, unit, tick, research)` takes `lay_frames` through `tech_effects::time(.., Job::LayMine)`.
- `ruleset/check.rs`: validates `Range` (armed kinds; `gu` finite, ≥ 0) and `Armor` (destructible kinds).
- The client: `tech_label` in `crates/game/src/command_ui/interface/commands/table.rs` has "RB" and "AM"; nothing else.

## Goal, in this order (amend after each)
1. **Run the lib tests** (`cargo test --workspace --lib -- mechanics_research:: research:: tech_effects:: ruleset::`), then the client's (`cargo test -p space_crystals --test game`): a test that lists every Effect or tech, or wants a panel key for every offered technology, may fail. For the panel: add E (Reinforced Barrels) and R (Advanced Minelaying) to `crates/game/src/command_ui/interface/templates/gdo/advanced_mechanics.rs`, as the one-offs are written in `career_campus.rs` beside it, and regenerate the panels' snapshot as its test says.
2. **Kept research** (`economy/defeat.rs`' `keeps_research`, line 232, and `to_neutral`): today a unit keeps its owner's research on defeat only for an Augmentation or a level line that raises its weapon or armour, so the one-offs' effects would be lost on the former units, against `core/game_rules.md > On Defeat`. Make a former unit keep its owner's completed techs' effects too (what is frozen, and where it is stored and hashed: only while non-empty, so that no golden moves). Test: a defeated player's mine keeps 16 / 16.
3. **End-to-end tests**, new modules `barrels.rs` and `minelaying.rs` in `crates/sim/tests/mechanics_research/` (declared in its `main.rs`; helpers there: `gdo()`, `started()` (auto-targeting off), `spawn`, `next_hit`, `armor`, `run_for`, `step_checked`; grant with `t.grant_at(tick, P1, tech)`, after the shooter is spawned, to show units already on the map get it):
   - **Range:** a P1 Field Engineer beside each target so P1 sees it; gaps measured with `kind.def().half_extents()`, in the middle of each band: a Peacekeeper at 4.5 GU, a Twister against a P2 Sparrow at 7 GU, a deployed Artillery Rig at 13 GU. An Attack order: a hit arrives with the shooter never moving only when the tech is granted;
   - **acquisition:** auto-targeting on, an idle researched Peacekeeper whose centre is 312 su from the target's edge acquires it (its reach 268 su before, 332 after);
   - **MinRange** unchanged (the Rig's);
   - **mine armour:** mines are hidden, so a P2 Bastion (detection 5 GU) beside the mine; `armor()` reads 12 / 12 before and 16 / 16 after the grant; `next_hit(Guard, mine)` does 6 before and 2 after (Guard damage 18);
   - **laying stop:** as `tests/mines/lay.rs` tracks the position: the trailing ticks at the final position are 8 fewer with the tech.
4. **Docs:** `docs/architecture/combat.md`'s upgrade paragraphs (about line 59-73) and `docs/architecture/production.md` (grep `Improved Communications`): the Range and Armor effects, the laying time, kept research. Cite design locations; never quote them.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_gdo_colonists mechanics_research::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M11-S1** (the Grenadier's Sonic Grenade), finishing: `crates/sim/src/buffs.rs`, `defs/cults/abilities.rs`, `defs/syndicate/`, `orders/throw_grenade.rs`, `orders/registry.rs`, `sim/gate/`, `sim/casts.rs`, `sim/throws.rs`, `combat/projectiles.rs`, `combat/step.rs`, a field in `object.rs`, the client's `templates/parts.rs`, and `crates/sim/tests/sonic_grenade/`.
- **M11-G** (a glider's leash, `orders/travel.rs`) is being merged.

Keep out of their files. If you regenerate the client's panels snapshot, say so: the Director regenerates it again at the merge.

## Commit
Amend the cherry-picked commit as you go; its subject becomes `M11-M1: Advanced Mechanics' one-offs: Reinforced Barrels (Range) and Advanced Minelaying (mine armour, laying time)` (no WIP once every check is green). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The design.** A gap goes in your report.
- **Goldens:** none may move (the computer players don't research). One that moves means a change reached unresearched units: find why.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the client: touched or not;
- kept research: how it is stored now;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
