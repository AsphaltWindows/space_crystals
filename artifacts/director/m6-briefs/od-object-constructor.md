# Task OD: One constructor for `Object`, so a new field is set in one place

**Your budget is 35 tool calls, a hard limit.** This is a mechanical refactor of `crates/sim` with no behaviour change: no test's expectation and no golden moves.

## Why
- `Object` (`crates/sim/src/object.rs`) has about 51 fields. Twelve places build one with a full struct literal that names every field:
  - the spawn path in `crates/sim/src/sim/capabilities.rs` (the function near line 126 that returns an `Object`);
  - `crates/sim/src/tunnel.rs` and `crates/sim/src/economy/stations.rs`;
  - nine test helpers: `combat/area/tests.rs`, `combat/damage/tests.rs`, `combat/phases/tests.rs`, `conversion/tests.rs`, `riot_shield/tests.rs`, `sim/tests.rs`, `transform/tests.rs`, `vision/memory/tests.rs` and `vision/tests.rs` (all under `crates/sim/src/`).
- **The cost:** each new piece of object state (a capability's `Option<…>` field) means editing all twelve. The last one, the mine's `fuse`, did.
- Find them with `grep -rn 'fuse: None' crates --include=*.rs`: every full literal names the newest field.

## Goal
1. **One constructor** in `object.rs`, for example `Object::new(id, kind, owner, pos)`. It gives every other field its empty value: `None`, zero, default, and no capability state. Pick the parameters the twelve places actually share.
2. **Every one of the twelve** starts from it, with struct-update syntax for what it sets differently: `Object { hp: …, ..Object::new(…) }`.
   - The spawn path keeps exactly the state it builds today, including what the capability rows' `fresh` give.
   - A test helper keeps exactly the values it sets today.
3. **After this, no full `Object` literal remains outside `object.rs`.** Check with the grep above: `fuse: None` should then appear only in the constructor.
4. **A guard,** if it's cheap: a unit test in `object.rs` (or beside the capability registry's tests) that fails when a full `Object` literal appears outside `object.rs`, by scanning `crates/` for a line `fuse: None` (or whatever marker the newest field gives). Skip it if it would be fragile, and say so.
5. **The doc of `Object`** says in one line that new fields are set in the constructor.

## Checks
- `cargo build --workspace --all-targets`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo test -p sc_sim --lib`, and `cargo test --workspace --test sim_golden` (no golden moves).
- Don't run the full test suite: the Director runs the gate at the merge.

## Don't
- Don't change any field, its type, its serde attributes, or the hash.
- Don't touch the client (`crates/game`) or the AI, unless one of them builds a full `Object` literal too. Then treat it the same way.
- Don't edit anything under `artifacts/`.

## Report
At most 5 lines: the constructor's signature, how many sites changed, the guard (or why not), and the checks' results.

Commit in your worktree: `Object: one constructor; a new field is set in one place`.
