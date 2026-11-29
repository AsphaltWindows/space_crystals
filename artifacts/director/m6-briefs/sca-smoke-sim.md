# Task SCa: The Shadebringer's Cover, in the sim (smoke blocks sight)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist", "Goldens" and "X1's and X2's shapes". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 100 tool calls, a hard limit.** This is the sim's half of SC. **SCb** draws the smoke and the fog's smoke shadow after you, and a QA pass takes the shots: build no drawing and take no screenshot.

## Why
- **The old brief** `artifacts/director/m6-briefs/m6sc-cover.md` is your source for the design and its answers: its Goal, "The design: answers since the plan" (0425, 0433, the Prism), its Code (the occlusion, the Scan, the reveal, satellites) and its Acceptance.
  - **This brief wins where they differ.** Its 0468 step is done (R5), and its hash tags are void (below).
  - It cites `artifacts/director/m6-plan.md > §B > SC`, T93, D43 and D44: read those.
- **The design:** read as they stand:
  - `factions/syndicate/units/shadebringer.md`: `> Cover (toggle)`, `> Charges and recharging` and `> Placeholder stats`;
  - `core/vision.md`;
  - `systems/mechanics/energy_and_effects.md > Ground fields`;
  - `factions/syndicate/units/prism.md > Sight`.

## What's built
- **R5 (`957ee35a`): the pool and the fields table.** Read its Built entry in `artifacts/director/plan.md` ("R5 One drain pool…") and its handoff for SC:
  - add `ToggleDef { lays: Smoke, drain: 10.0 }` to the Shadebringer's `TANK.toggles` (`defs/syndicate/units/shadebringer.rs`);
  - smoke's effect is a new field of `FieldDef` (`defs/units/tanks.rs`), filled on the `SMOKE` row (radius 32, life 12, no linger);
  - both are structural (`ruleset/tests.rs`).

  The trail rules are the pool's for any toggle: a stationary unit lays where it stands, and entering the network or an empty tank switches every toggle off. Check them for Cover with a test; don't build them again.
- **Smoke patches** already share `Sim::patches` (Sim tag 4) with the sludge, by kind.
- **`UnitDef::satellite`** exists (`defs/units.rs`): true for the Prism.
- **Vision:** `vision/sight.rs` (the eyes), `vision/scans.rs` (GR's Scan), `vision/reveal.rs` (the attacker's reveal, read-only) and `vision/hidden.rs`.

## Goal
1. **Cover live:** the Shadebringer's F (`Ability::Cover`) switches its smoke toggle on and off, laying a wall of smoke from the shared pool.
   - Remove `Planned::Cover` from the client (`crates/game/src/command_ui/interface/templates/planned.rs`, and the Shadebringer's template), so F shows the live toggle.
   - Re-bless the panel snapshot (`SC_BLESS=1`), with only the Shadebringer's F changed.
   - Regenerate the controls doc, whose Shadebringer F row changes (m6-common's checklist gives the command).
   - That is all the client you touch.
2. **Smoke blocks sight** (the old brief's Goal; `core/vision.md`):
   - into the smoke and past it, for every unit and structure but satellites;
   - a unit or structure whose centre is in smoke sees nothing;
   - **the occlusion** in `vision/sight.rs`, as the old brief's Code says: an eye far from any smoke costs nothing new.
3. **0433:**
   - **the reveal:** an attacker in or behind smoke is still revealed after it hits, since the reveal isn't sight. A test; `reveal.rs` stays as it is;
   - **the Scan** reveals nothing inside smoke and everything else in its circle. If the occlusion can't give that, add the smoke check to the Scan's reveal, and say so.
4. **Hash tags:** smoke's state, if it needs any beyond the patches, hashes only while present. The next free tags are `Object` 41, `OrderKind` 48, `Behaviour` 36 and `Sim` 5. Name what you used.

## Tests
- **0468's and 0425's rules for Cover,** each a short test:
  - with both toggles on, a full tank lasts 10 s, then both switch off;
  - a stationary Shadebringer with Cover on lays where it stands;
  - entering the network switches Cover off.
- **0433's Verification:**
  1. a Laser Battery firing from smoke at your unit becomes visible to you for 1.5 s after each hit;
  2. a Scan over an area half covered by smoke: units in the smoke stay hidden, and units beyond it inside the circle are shown.
- **Sight:**
  - a unit behind a wall of smoke is not seen;
  - a unit inside smoke sees nothing;
  - the Prism sees through the wall, and into the smoke.
- **The golden** `syndicate_smoke`: a Shadebringer lays a wall that hides a unit behind it, which is seen again once the smoke clears. No other golden moves.
- **Perf:**
  - a new `smoke_perf`: four Shadebringers' walls and 200 sight sources. Its mean within 20% of `vision_perf`'s, with its p99 recorded;
  - `vision_perf` itself on your build against master's binary (`target/perf/<hash>`): it must not move.

  If you can't build master's binary within your budget, give your build's numbers and say so: the Director runs the A/B.
- **The ruleset:** `structural_diff` tests for the new toggle and the new `FieldDef` field.
- **Checks:**
  - `cargo test -p sc_sim --lib`, and the vision, sludge and golden test programs;
  - `cargo test -p space_crystals`: the client, with the snapshot;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **R6** (aircraft rearming in the network): `network/services.rs`, `orders/enter.rs`, the landing code.
- **OD** (one constructor for `Object`): every full `Object` literal, in `object.rs`, `sim/capabilities.rs`, `tunnel.rs`, `economy/stations.rs` and nine test helpers. **If you add an `Object` field, tell the Director in your report.** Keep out of those literals otherwise.
- **GMb** (the mines' client): the client's panels and selection.

## Don't
- **SCb's parts:** the smoke's look and the fog's smoke shadow.
- **Read-only:** `vision/reveal.rs` and R5's pool rules.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 10 lines:
- Cover live, and the snapshot's changed row;
- the occlusion: how an eye far from smoke costs nothing;
- the Scan and the reveal;
- the tags you used, the golden, and the perf numbers;
- **a handoff for SCb:** what the client reads to draw the smoke and the fog's smoke shadow;
- placeholders for the Director to file as questions.

Commit in your worktree: `Shadebringer: Cover; smoke blocks sight (the sim)`.
