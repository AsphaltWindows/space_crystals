# Task M12-F1b: Refract: the client's build, the tests, the docs, the checks (finishing M12-F1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from its worktree, and build the sim, in the background:
`git cherry-pick a8ccb21b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7aa5a1105f840e0e/target target && cargo build -p sc_sim --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The earlier phase (M12-F1, commit `a8ccb21b`, now yours) built Refract in the sim for the Assault Bike and the Shadebringer; it ran out of context before any test ran. The sim compiles; the client doesn't. Done in it:
- **The ability:** a spell effect, `OnSelfEffect::Refract` (`crates/sim/src/defs/spells.rs`), cast through the existing `Ability::CastSelf` (self-cast, Shift-queueable as `OrderKind::CastSelf`, its cooldown, refused in stasis and while disabled); `OnSelfDef::gate: Option<Tech>` checked by `Sim::has_gate` (and `Sim::check_cast_self_gate` for a queued cast) in `crates/sim/src/sim/cast_self.rs`, wired in `orders/cast_self.rs`; both units' defs: time 80, cooldown 480, `gate: Some(Tech::Refract)`.
- **The state:** `Object::refract: Option<Tick>` (ticks left); `crates/sim/src/refract.rs`: `start` (switches the unit's toggles off), `end`, `step` (economy phase, paused in stasis), `RefractEnd { Time, Fired, Ability }`, `RefractCapability` (hash tag 49); events `SimEvent::Refracted` and `RefractEnded`, in the client's `viewer_events.rs` and `tests/robustness.rs`. Unit tests in `crates/sim/src/refract/tests.rs`.
- **Hidden:** `Hiding::own` (`crates/sim/src/vision/hidden.rs`) hides a refracted unit.
- **Ended by:** firing (`Volley::fired` in `combat/phases.rs`, each attack going from Aiming to Firing; `combat/step.rs` ends those units' Refract before the hits land); another ability (`Ability::ends_refract`, `use_ability` in `sim/modes.rs`: any press but Refract itself or a toggle switched off; `step_casts` in `sim/cast_on.rs` for queued casts).
- **Also:** the ruleset check refuses a Refract with time 0; the cooldown invariant knows Refract.
- **Inside the Tunnel Network** its time pauses, as the unit's cooldowns do there (units inside are off the map). The design is silent; a question to the Designer is open. Keep it as built.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `systems/mechanics/refract.md`; `factions/syndicate/units/assault_bike.md > Refract (ability)`, `factions/syndicate/units/shadebringer.md > Refract (ability)` and their placeholders; `systems/mechanics/stealth_and_detection.md > Hidden`, `> Detection`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0615-refract.md`.

## Goal, in this order (amend the commit after each step)
1. **The client builds:** `crates/game/src/command_ui/interface/commands/table.rs` (about lines 375 and 383): arms for `OnSelfEffect::Refract` as the other self-casts' (see what those matches return: its label, its name "Refract"). If the panels' snapshot or `docs/playtest/controls.md` then move (a D key on the two units), regenerate them (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`; `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) and check that only those units' lines moved. The client's look (the shimmer, the outline) is a later phase's.
2. **The unit tests** in `crates/sim/src/refract/tests.rs` pass (`cargo test -p sc_sim --lib refract`).
3. **Integration tests** in a new `crates/sim/tests/refract/main.rs`, wired into `crates/sim/tests/sim_syndicate.rs` as `sonic_grenade` is (its `#[path]` module; `crates/sim/tests/sonic_grenade/main.rs` the template). Helpers: `t.grant_at(tick, player, tech)`, `t.ability_at`, `t.debug_at`, `t.sim().validate(&PlayerCommand { .. })`, `t.sim().hidden_from(..)`. Timing: a cast in tick t hides the unit through tick t + 79 (visible at that tick's end); the cooldown refuses through t + 479 and allows a cast from t + 480. **Stasis** in a test: a Shield Battery's Stasis Shield, as `crates/sim/tests/sonic_grenade/spared.rs` lines 11 to 35 cast it (`OnUnitEffect::Stasis`, the Battery's 100 energy at tick 1100). **A disable:** a Guard's EMP Grenade, as `crates/sim/tests/emp_grenade/main.rs`' helpers throw it (`game`, `spawn`, `throw`; a finished Vault of the thrower's). **A detector:** an enemy Prism (detection 5 grid units). The tests, per the Verification:
   - an Assault Bike's Refract hides it from the enemy for 80 frames: not targetable (an enemy unit's Attack on it refused, auto-targeting passes it by), revealed while an enemy Prism is within detection range;
   - a Grenadier's grenade bursting on it still damages it;
   - its mortar's shot ends Refract at the Firing (aiming alone doesn't), and an Attack order given before the cast carries on through it;
   - refused without `Tech::Refract`; refused while cooling down until 480 frames from the cast, then allowed;
   - a Shadebringer laying Sludge casts it: the Sludge switches off and it hides; switching the Sludge on again ends Refract;
   - stasis pauses its time and cooldown; a unit disabled by an EMP can't cast it, and one refracted before the burst stays refracted;
   - two selected Assault Bikes each refract.
4. **Goldens:** none may move (no computer player researches Refract); if one does, find why and report it.
5. **Docs:** `docs/architecture/` where hidden objects and self-casts are described (grep `Hiding::own`, `CastSelf`, `ability_cooldown`): Refract's state, what hides it, what ends it. Check that the doc line edited in `crates/sim/src/economy.rs` (about line 55) keeps to 120 columns. Cite design locations; never quote them.
6. **The commit:** amend it, its subject `M12-F1: Refract for the Assault Bike and the Shadebringer` (without `(WIP)`), its message ending as it does.

## Checks, once each at the end
- your tests by name, and `cargo test -p sc_sim --lib refract`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-G2** (the Cults' Gunworks research): `Tech`'s new variants at the end of `crates/sim/src/defs/research.rs`, `defs/cults/`, `combat/occupants.rs`, the client's `commands/table.rs` (its research labels, near your lines), `kinds/cults/`, `templates/cults/`, the panels' snapshot and `docs/playtest/controls.md`. Regenerate the generated files for your own changes all the same: the Director merges them.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Phantom and the Specter** (the next phase), the client's look, the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the client's change, and what the snapshot moved;
- the tests (names), each with what it shows;
- anything found (a fault, with the test that shows it, and its fix);
- the checks (each, green or not).
