# Task GMa2: Finish the mines in the sim

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

GMa built most of the Twister's mines in the sim and stopped at its budget. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/gma-mines-sim.md`: read its Goal and Tests, which still stand except where this brief says otherwise. You finish it.

## Start
Your worktree is fresh from master. Take GMa's work first: `git reset --hard worktree-agent-accc783de3cf31fc7` (its one commit, `Mines: the Twister lays them; triggered, they blast (the sim)`, rebased on master). Build on it, and commit your work on top.

## What GMa built
- **The stock:** the Twister has item Mine, 3 max, 3 at the start, 25 SC and 80 frames, and `PurchaseRule::Queued`.
- **Laying:** `OrderKind::LayMine(Vec2)` (tag 45), in `crates/sim/src/orders/lay_mine.rs`, with `Behaviour::LayMine { until }` (tag 33). `Sim::step_lays` (`sim/mines.rs`) lays after the stop; the gate's check is `check_lay_mine`.
- **The mine:** `ObjectDef::mine: Option<MineDef>`, which holds `lay_frames`, `trigger_radius`, `delay`, `damage`, `radius` and `passed_by` (the hover bases). It is hidden through `Hiding::of_kind`, and its fuse is `Object::fuse` (`FuseCapability`, Object tag 38).
- **The trigger and the blast** (`combat/mines.rs`, `sets_off`): after the fuse, the mine is removed (`Died`) and its blast lands through `area::strike` in that tick's 5e. A mine destroyed by damage is removed with no blast.
- **Its tests** pass: `crates/sim/tests/mines/` in `sim_gdo_colonists`, and the lib's `combat::mines` tests.

## Goal
1. **The three failing tests:**
   - `orders::tests::every_kind_checks_by_its_own_steps` and `every_kind_starts_by_its_own_steps` (`crates/sim/src/orders/tests.rs`): `LayMine` needs its rows;
   - `design_citations::rule::every_citation_names_its_file`: a relative `> Section` citation in a module that cites more than one file. Run it to see which; GMa suspected `defs/gdo/mine.rs`, `twister.rs` and `orders/registry.rs`.
2. **The workspace builds:** `cargo build --workspace --all-targets`. GMa added `fuse: None` to 11 `Object` literals after its last full build.
3. **The trigger, by the unit's centre:**
   - **Today** `sets_off` measures from the unit's shape. The game's rule for being in an area is that the object's centre is inside (`systems/mechanics/energy_and_effects.md > Ground fields`, which names Rugged terrain, the Shrine and the First Aid Tent too).
   - **Change it:** a unit sets a mine off when its centre comes within the trigger radius of the mine's centre. Mark it `Placeholder (Q0210 point 2)`: the Director has asked the Designer.
   - **Keep the rest of the filter:** an enemy unit, its base not in `passed_by`, and both `kind_domain` and `object_domain` Ground. A unit falling from a Drop never sets one off.
4. **Who lays, in a group:** GMa made every Twister of the group lay one. Keep it, and mark it `Placeholder (Q0210 point 1)`.
5. **The golden `gdo_vehicles` moved,** because its game has a Twister, which now starts with a stock of 3 hashed under Object tag 11. That move is expected.
   - **Prove it's the stock alone:** a temporary local edit that leaves the Twister's stock out of the hash gives the old blessed hash. Then revert the edit.
   - Re-bless `gdo_vehicles` in a commit of its own, and give its old and new hashes in your report.
6. **What GMa left:**
   - **the golden `gdo_mines`:** a Twister lays a mine, an enemy Recruit sets it off, and it explodes. Register it, with the goldens' count;
   - **`mines_perf`:** 100 mines under a crowd of 200 units. Give its mean and p99 beside `movement_perf`'s, both measured on your build and on master's binary (`target/perf/<hash>`, as `crates/sim/tests/` perf tests do);
   - **the Grenadier's test:** a mine killed by area fire (a Grenadier's Attack Ground on its point) disappears without a blast. GMa worked out 80 grenades at armour 12/12 (each does the minimum, 0.5). Use as many Grenadiers as keep the test short, and assert the count;
   - **0457's vision test:** the owner sees a 1 GU circle around a laid mine, and the enemy's vision never shows or records it;
   - **the Transport:** a burrowed Subterranean Transport passes over a mine without setting it off, and a surfaced one sets it off.

## Checks
- `cargo test -p sc_sim --lib`, `cargo test --workspace --test sim_golden`, and the test programs that hold the mines, the Drone Operator and the orders' tests.
- `cargo build --workspace --all-targets`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Goldens:** only `gdo_vehicles` (re-blessed, as above) and the new `gdo_mines` change.
- Don't run the full test suite: the Director runs the gate at the merge.

## Don't
- The client is GMb's. Don't edit anything under `artifacts/`.

## Report
At most 10 lines:
- the three tests fixed, and the build;
- the trigger by the centre;
- `gdo_vehicles`: the proof, and its old and new hashes;
- `gdo_mines`, the perf numbers (both builds), the Grenadier's count, and the vision and Transport tests;
- anything else for the Director.

Commit in your worktree (the re-bless in a commit of its own): `Mines: finish the sim (tests, the golden, perf; the trigger by the centre)`.
