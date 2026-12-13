# Task M10-D2: finish M10-D (sight and leash): compile, the sight and check tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M10-D's work in progress (one commit, `61135c20`, **not yet compiling**), seed your build cache from its worktree (idle), format and build, in the background:
`git cherry-pick 61135c20 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a11ffe115c395d47e/target target && cargo fmt --all && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -80`

## Why
M10 builds the GDO's research. M10-D adds two one-off effect kinds: **sight** (a listed kind's SightRange longer by some grid units) and **leash** (a drone's leash longer), for the researching player's units, at once, drones in flight included. The data (Improved Communications) comes in M10-J2: here, test values only. Design locations to cite (never quote): `factions/gdo/structures/career_campus.md > Improved Communications`, `factions/gdo/units/drone_operator.md` (the leash, edge to edge), `core/tech_and_research.md > Research > Shared Rules`, change entry 0598. Open question Q0259: target scans keep reading the type's SightRange (vision only).

## Where M10-D stopped (written, not compiling)
- **Effects:** `Effect::Sight { kinds, gu: f32 }` and `Effect::Leash { kinds, gu: f32 }`. `Eq` dropped from `Effect` and `TechDef` (the f32).
- **The lookup, renamed mechanically:** `work_speed.rs` → `tech_effects.rs`, `WorkSpeeds` → `TechEffects`, `Sim::tech_effects()`. New queries `sight(owner, kind)` and `leash(owner, kind)`, returning 0 at once with no effects or no owner.
- **Sight:** `sight::range(o, effects)` adds the bonus only when the type's SightRange is above 0. `Vision::update`, `Vision::check` and `vision::load` take `effects: &TechEffects` last. Their callers pass it: phase 5f (built once a tick), `navigation.rs`, `load.rs` (`TechEffects::of(&players)`), invariant V1, tests (`&TechEffects::NONE` or `&sim.tech_effects()`).
- **Leash:** `tether::leash(drone, effects)`; `past_leash` and `ends` take `effects`. Callers: `sim/drones.rs`, `invariants/tethers.rs`, and the client's `leash::ring(sim, leash, alpha, effects)` (`draw.rs` passes `sim.tech_effects()`).
- **Checks** (`tech_bounds`, with a `grid_units` helper): a negative, NaN or infinite `gu`; Sight on a kind with SightRange 0; Leash on a kind without a tether.
- **The last build:** 8 errors in `crates/sim/src/vision/tests.rs` (the `load(...)` calls lacked the new argument), fixed by a `sed` but not rebuilt. More errors may follow.
- **Tests written, never compiled:**
  - `tech_effects::tests::grid_units_add_up_for_the_owner_s_listed_kinds`;
  - `tether::tests::a_researched_leash_is_longer_by_its_grid_units` (a neutral drone gets no bonus);
  - `tether::tests::a_drone_beyond_its_old_leash_keeps_flying_when_the_effect_completes`;
  - the client's `indicators::tests::the_leash_ring_follows_a_researched_leash` (a new `launched()` helper, which the existing ring test now uses too).

## Goal, in this order (amend after each)
1. **Compile** and fix what fails, keeping M10-D's design. Then run its four tests.
2. **The sight tests**, in a new `crates/sim/src/vision/sight/tests.rs` (`#[cfg(test)] mod tests;` in `sight.rs`), through `Vision::update` with `TechEffects::from_effects` and a Sight effect of 2 GU. Each shows one thing:
   - a listed kind sees a tile 2 GU farther, and an unlisted kind doesn't;
   - an enemy's or a neutral unit's sight is unchanged;
   - a second update with the effect grows an existing eye at once;
   - a vision saved (`saved()`) and loaded with the effects (`load(..., &effects)`) has the running one's state hash and the same state on every tile, while one loaded with `NONE` sees fewer tiles.
3. **The check tests** in `ruleset/check/tests.rs` (its `with_effects(tech, effects)` helper), one per refusal: "must add a finite count of grid units, 0 or more", "must name kinds that see", "must name kinds on a leash".
4. **Docs** (cite design locations, never quote):
   - `docs/architecture/vision.md` (Sources: sight with research; scans read the type's SightRange, Q0259; the load passes the effects);
   - `object-model-types.md` (about line 116: `past_leash`, `tether::leash`);
   - `production.md` (about line 316: Sight and Leash in the effects list);
   - every doc still naming `work_speed` or `WorkSpeeds` (grep).
5. **The checks**, below. No golden may move (the bonus is 0 when nothing applies): if one does, stop and report its name and the first tick it differs.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-H1c** (finishing the Arsenal's content): `defs/research.rs` (`Tech` and `ResearchLine`; keep to `Effect`), `defs/gdo/`, the client's `command_ui/interface/` and `hud/info_panel/hint.rs`, `crates/sim/tests/arsenal_research/`, the goldens `gdo_defense` and `gdo_anti_air`. Keep out of those.

## Commit
Amend M10-D's commit. Its subject at the end: `M10-D: sight and leash: research that lets a unit see farther and a drone fly farther`, with ` WIP` dropped only when every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report. Don't widen the target scans (Q0259 is open).
- **Scope.** No GDO technologies or unit data (M10-J2), no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only M10-D's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the compile fixes;
- the tests (names), each green or not;
- the docs changed;
- the checks (each, green or not);
- anything left.
