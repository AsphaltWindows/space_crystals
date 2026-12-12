# Task M8-SU: a surfacing DrillUnit counts as on the surface for visibility and targeting (design change 0580)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one built on master's code, then build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-abdace51f66bd2bae/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design (read these, cite them, never quote them in comments)
- `systems/units.md > Underground Collision > Reserved while surfacing`: once a unit has started surfacing, it is on the surface for visibility and targeting: visible to every player who sees the spot, targetable by Ground attacks, from the start of surfacing.
- `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing work like vehicle deploy` ("Surfacing counts as on the surface"): Ground attacks and the Disable take it; its mode changes only at completion (it can't unload until then); burrowing mirrors it (on the surface, visible and targetable, until burrowing completes).
- `systems/combat.md > ValidTarget` (3, the domain check) and the damage domain rule (`> SingleTargetDamage`): Ground attacks target Ground and surfaced Underground units, one surfacing included.
- `systems/mechanics/disable.md > Rules > Which targets` (a DrillUnit on the surface, one surfacing or burrowing included) and its "A process under way pauses".
- `systems/mechanics/stealth_and_detection.md > Hidden` (a DrillUnit that has started surfacing is no longer hidden).

## As built
- **Surfacing:** `crates/sim/src/underground.rs`: `reserves(o)` / `reserved_as(o)`: surfacing with its spot reserved, from the frame its Surface's check passes (its first frame done) until it is up. The ground layer's obstacle and the placement already go by it: it is "has started surfacing". The unit's kind stays the underground type until it is up (the Deploy archetype, `crate::vehicle_deploy`).
- **Hiding:** `crates/sim/src/vision/hidden.rs`: `Hiding::own(object)` (reads the object's state, e.g. a lowered pop-up turret) and `Hiding::of_kind(kind, owner)` (by kind: a unit whose type's Domain is Underground is hidden from all but its owner). Who asks: `PlayerVision::object_box_state`, `orders::world::World::sees`, `combat::phases` (see the module doc).
- **Domain:** `crates/sim/src/combat/targeting.rs`: `object_domain(o)` (every reader of an object's targeted domain asks it: a landed aircraft is Ground, a falling unit Air; else `kind_domain`), `domain_allows` (a Ground attack never takes Underground), `Sim::known_domain` (a remembered object's: its recorded type's). Area damage already hits underground units (`combat/area.rs`).
- **The Disable:** `crates/sim/src/disable.rs` ~line 83: its target check refuses `underground::is_underground(t.kind)`; its module doc (lines ~6-7, ~32: "a surfacing DrillUnit is underground, no target"). The pause of a surfacing target is built (`crate::acts::held` in `vehicle_deploy::step`), unreachable until now.

## Goal
1. **From the frame a DrillUnit has started surfacing (`underground::reserves`) until it is up:** hidden from no one: every player who sees its spot sees it as any surface unit (its hiding by its type ends then); targeted in the **Ground** domain (`object_domain`), so Ground single-target attacks, auto-acquire, the Attack order, the right-click and the gate (`Reject::CannotHit`) take it, and an Air-only attack doesn't. One predicate for all of it, so visibility, targeting and the reserved spot start on the same frame. If a remembered record (`known_domain`) can disagree with what is seen, make the gate agree with the seen state and report the edge.
2. **The Disable takes it** while surfacing: it lands, the surfacing pauses (built), and finishes on release.
3. **Unchanged:** its mode (Unload and the surface-mode orders still wait until it is up, as built); burrowing (its kind is the surface type until burrowing completes, so it is already seen and targetable then: a test confirms); a burrowed unit not surfacing stays hidden and untargetable.
4. **Comments and docs:** `underground.rs`' module doc ("Hidden"), `vision/hidden.rs`' module doc, `combat/targeting.rs` (`domain_allows`' comment, `object_domain`'s doc), `disable.rs`' doc lines; `crates/sim/src/sim/abandon.rs`' module doc still says "Placeholder (Q0250)": the Designer answered it (as built), so drop the placeholder wording and keep its citation of `core/game_rules.md > End of Game`; `docs/architecture` where the underground's hiding or targeting is described (grep "underground", "surfacing"). Cite locations only.
5. **The client:** check that an enemy who sees a surfacing transport gets it drawn (if the client draws what the sim's vision says, it follows; if it hides underground types itself, make it follow the sim). Change no looks; report how it is drawn for the enemy.

## Tests
Beside the transport's surfacing tests (grep `crates/sim/tests` and `crates/sim/src/**/tests*` for "Surface"):
- an enemy unit with sight of the spot doesn't see the burrowed transport, sees it from the frame its surfacing starts, and a Ground attacker beside it acquires it, fires and damages it before it is up; an enemy without sight of the spot doesn't see it; an Air-only attacker can't target it;
- an Attack order on it while it surfaces is accepted (the gate), and refused while it is burrowed and not surfacing;
- a Disable on it mid-surfacing lands, the surfacing pauses, resumes on release, and it comes up;
- an Unload given while it surfaces waits until it is up (as built);
- while burrowing it stays seen and targetable until burrowing completes, and is hidden from the frame it is underground;
- the existing hidden-object tests and any invariant asserting that an underground unit is never seen (grep `crates/sim/src` and `crates/sim/tests` for `is_underground`, `Hiding`, `hidden_from`): they hold, or follow the new rule.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`: none should move unless a game surfaces a transport in an enemy's sight; if one moves, find its first diverging tick and check it involves a surfacing transport before re-blessing it (list each in your report); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`. Not the seed sweep or `ai_games`.

## Running beside you
- **M8-6a1b** (the Psion's buttons: `crates/game/src/command_ui/`, `hud/command_panel.rs`, `crates/game/tests/commands/`, `crates/sim/src/defs/colonists/units/psion.rs`) and **M9-R3b** (`crates/game/src/front_end*`, `replay*`, `hud/outcome.rs`, `hud/results.rs`). Keep out of those.

## Commit
One commit, `M8-SU: a surfacing DrillUnit counts as on the surface for visibility and targeting (0580)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The mode change** (still at completion), **looks**, **the AI**.
- **The design:** don't change its rules; a gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the predicate and where visibility, targeting and the Disable use it; the remembered-record edge, if any; the client's drawing for the enemy; the tests and checks; goldens moved, if any, and why; anything left. Then **Handoff**, at most 5 lines, for MQ8a (the invariants this rule should get).
