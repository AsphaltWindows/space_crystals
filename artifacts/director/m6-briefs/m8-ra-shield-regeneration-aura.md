# Task M8-RA: the Shield Regeneration Aura, a shared mechanic; the Shield Battery's field covers its owner's ground units and buildings only (design change 0585)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, the sections "How you work" and "M6 in the ruleset's form (T101): your checklist": their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Keep your context tight**: read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in M8-ST (the stasis drops orders; its gate running; it edits `stasis.rs`' docs, which name the field) unless master has it by now, seed your build cache from an idle one, and build, in the background:
`(git log --format=%s -40 | grep -q '^M8-ST:' || git cherry-pick 2faf85a2) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af223022a611cbd36/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
- **`systems/mechanics/shield_regeneration_aura.md`** (new): passive, free, always on; an object's centre inside the radius; a flat bonus; off while its source is disabled or in stasis; **auras don't stack**, across sources too (the largest bonus once); per source: who it affects, the bonus, the radius. A second source is coming (a Colonists carrier's aura for its owner's air units: not designed yet, don't build it).
- `factions/colonists/units/shield_battery.md > Regeneration Field` and its placeholder stats (+2/s, radius 5 GU, unchanged): **its owner's ground units and buildings only** (no aircraft; replaces "all units, ground and air, and buildings").
- `systems/combat.md > ShieldRegenRate`; `systems/mechanics/stasis.md` (auras stop in stasis).
- 0585's verification: `artifacts/designer/changes/0585-shield-regeneration-aura-mechanic-battery-ground-only.md` (its Verification section only).

## As built
- `crates/sim/src/regeneration_field.rs` (75 lines): who gives (`gives`: owned, on the map, not held, in stasis or disabled), the aura (`Fields`, gathered once a tick before `crate::shields::step`): an object of the owner's with Shields whose centre is within the radius regenerates at its rate plus the bonus, the highest bonus once, never a sum; every such object today, **aircraft included**. No state saved or hashed.
- Its numbers: `RegenFieldDef` (`defs.rs`; `UnitDef::regeneration_field` in `defs/units.rs`; the Battery's in `defs/colonists/units/shield_battery.rs`); checked by the ruleset (`ruleset/check/tests.rs`). Named in `sim/stasis/tests/frozen.rs` and `stasis.rs`' docs; in the client: `combat_effects/stasis_looks.rs` (and its tests), `kinds/colonists/shield_battery.rs`, `command_ui/interface/tests/shield_battery.rs`; `docs/playtest/m7.md`.
- Tests: `crates/sim/tests/shield_battery/` (grep its field tests: an aircraft getting the bonus must change).

## Goal
1. **The shared aura**: `regeneration_field` becomes the Shield Regeneration Aura's module, its source's def saying **who it affects** (for the Battery: its owner's ground units and buildings; a kind of target set the carrier's "its owner's air units" can join later), the bonus and the radius. Rename the module and the def to the mechanic's name if it reads better (update every use, the client's included, but change no look); the rules as built otherwise (who gives, the centre test, the highest bonus once, off in stasis or disabled).
2. **The Battery's field: no aircraft**: an own aircraft by a Battery regenerates at its own rate.
3. **Docs**: the module docs, `docs/architecture` (grep "Regeneration Field", "regeneration_field"), `docs/playtest/m7.md` if it says aircraft get the bonus (re-bless the playtest docs only if a test needs it; revert `docs/playtest/placeholders.md` if it changes). Cite locations only.

## Tests (sim, in `crates/sim/tests/shield_battery/`)
From 0585's verification: a damaged own Talon parked by a Battery regenerates at its own 4/s; a damaged own ground unit and an own building by it at 6/s; two Batteries together still +2/s; existing tests that gave an aircraft the bonus changed (each named in your report).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (**none may move without the Director**: if one does, report which and why, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs`.

## Running beside you
- **M9-Qe2** (the QA harness: `crates/game/src/qa*`, `crates/game/src/input*`, `crates/game/src/cli*`, `qa/menus/`, `docs/architecture/qa-mode.md`). Keep out of those.

## Commit
One commit, `M8-RA: the Shield Regeneration Aura, a shared mechanic; the Shield Battery's field covers its owner's ground units and buildings only (0585)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The carrier** (not designed), **the looks**, **the AI**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the aura's shape (module, def, who it affects); the Battery's change; the tests added and changed; the checks (each, green or not); anything left. Then **Handoff**, at most 4 lines, for the carrier's aura later and MQ8 (invariants).
