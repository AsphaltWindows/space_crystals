# Task RG: one model for the ground fields in the sim (a refactor, after M6)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

## Why
- **The design** treats Shroud's cloud and the sludge and smoke trails as one kind of thing (`systems/mechanics/energy_and_effects.md > Ground fields`):
  - an object is in a field by its centre;
  - each piece lasts a set time, and a field may linger after its source stops;
  - who sees it and who it affects are the field's parameters.
- **The audit:** `artifacts/director/x4-mechanics-audit.md > The Drain toggle and Ground fields`, and its list "After M6": one sim model for the ground fields.
- **Already shared:**
  - the field def table, `FieldDef` by `PatchKind` (`crates/sim/src/defs/units/tanks.rs`, `Ruleset::fields`), for sludge and smoke;
  - the client's one rule for who sees a field, `Sight::shows_field` (`crates/game/src/fog/sight.rs`), used by `patches_view.rs` and `shroud_view.rs`.
- **Still separate:**
  - **Three disc types,** each with its own test for a point in it: `patches::Patch::covers`, `shroud::Member::covers` (and `touches`), and the vision's `vision::smoke::Disc` (`covers`, and `meets` for a line of sight).
  - **Two coarse grids of discs by cell,** both 128 su: `patches::Patches` (`patches::CELL`, its `reach`), and the vision's derived copy of the smoke, `vision::smoke::Smoke` (its own `CELL`, with its revisions).
  - **The cloud's numbers come from elsewhere:**
    - its radius is `ShroudDef::radius` (`crates/sim/src/defs/spells.rs`, grid units);
    - its linger is `tuning::spells::Spells::linger` (24 ticks).
    - Meanwhile `FieldDef::linger` exists for a field that lingers, and is `None` in every row.

## Goal
1. **One disc:** one type with the one rule for a point in it (its edge counts) and the line-of-sight test. The patches, Shroud's circles and the vision's smoke all use it.
2. **One grid:** one type for discs kept by cell, with the lookup round a point within a reach. `Patches` uses it, and so does the vision's smoke copy, which keeps its revisions over it.
3. **The cloud as a field:** Shroud's cloud takes its radius and linger from a field def, so that `FieldDef::linger` is the one linger parameter.
   - Its numbers stay with the Disciple's, not in the Shadebringer's file.
   - What only the cloud does stays in `shroud.rs`: following the channels, the components, the buffer, the release and the matching.
   - If a def field means nothing for the cloud (a piece's life), say how you resolved it.
   - If the hash tags of the existing patch kinds would change, don't do this step, and say why.
4. **Each field's effect stays its own:** sludge's slow, smoke's sight and the cloud's buffer. Don't merge them.
5. **One small check, apart from the fields:** since RP (`crates/sim/src/pool.rs`), a tank's def says how it refills (`defs::Refill`), but only the Vault's service refills a tank (`network/services.rs`, `refill_tanks`). So a tank def with another refill, from a data file, is taken and does nothing. Refuse it in `crates/sim/src/ruleset/check.rs` with a message that names the def, and add a test beside the check's others (`ruleset/check/tests.rs`).
6. **The client:** no change but renames. `Sight::shows_field` stays the one rule for who sees a field. An open design question (Q0228) may change that rule later, so keep it in one place.

## Behaviour unchanged
- **The hash:** every golden passes without re-blessing. `Patch`, `Patches` and `Clouds` hash the same bytes as today.
- **The files:** saves and replays read and write `Patch` and `Clouds` in the same shape as today. Check with their round-trip tests (`grep -rln 'round_trip\|roundtrip' crates/sim/tests crates/sim/src`).
- **The cost:** the vision's smoke copy sits on a hot path, phase 5f. Keep its work per tick as it is: no new allocation per eye or per tick. The Director A/Bs `smoke_perf`, `vision_perf` and `shroud_perf` at the merge.
- **The tests:** the existing tests pass, moved or renamed only where a name changed. `sc_ai`'s tests pass too.

## Checks
- **While you work:** the programs with the patches', the smoke's and Shroud's tests (`grep -l 'Patch\|smoke\|Shroud\|Cloud' crates/sim/tests/sim_*.rs`), and `cargo test -q -p sc_sim --lib`.
- **At the end:**
  - `cargo test -q -p sc_sim --test sim_golden`, `cargo test -q -p sc_ai`, `cargo test -q -p space_crystals --lib`;
  - the `game` target's `patches_view` and `shroud_view` tests, if any (`cargo test -q -p space_crystals --test game <module path>`);
  - `cargo test -q -p sc_sim --test sim_game design_citations`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Not run by you:** the full suite and the perf benches. The Director gates at the merge.
- One cargo command at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## The docs
- The architecture docs on the fields, the vision's smoke and Shroud's cloud (`grep -ln 'patches\|Patches\|smoke\|Clouds' docs/architecture/*.md`).
- The module docs of `patches.rs`, `shroud.rs` and `vision/smoke.rs` where they name what moved.

## Commits
- **One commit:** `RG: one model for the ground fields in the sim`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit at each green step, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **RT** may still be running: one ModeToggle for the Riot Shield and Weapon Conversion. Its files are `toggle.rs`, `riot_shield.rs`, `conversion.rs`, their `Object` fields and the client's reads of them. Keep out of them.

## Don't
- **Behaviour:** don't change it, nor the design's rules. A behaviour change you find needed is a report, not an edit.
- **Goldens:** don't re-bless any.
- Don't edit anything under `artifacts/`.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the shape: the disc, the grid, the cloud's def;
- what stays with each field, and why;
- the hash and the files: unchanged, and how you checked;
- the tests and docs moved;
- the checks;
- anything left.
