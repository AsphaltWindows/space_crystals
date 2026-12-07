# Task R2: the ruleset's tables on the heap

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a technical refactor: no behaviour changes.** **Your budget is 35 tool calls, a hard limit.**

## Why
A `Ruleset` (`crates/sim/src/ruleset.rs`) holds its tables inline: `Table<K, V, N>` (`crates/sim/src/ruleset/table.rs`, 107 lines) stores `values: [V; N]`, and `Defs = Table<ObjectKind, ObjectDef, { ObjectKind::COUNT }>`. An `ObjectDef` is 1304 bytes, so with 95 kinds a `Ruleset` is 125 KB, and it grows with every kind added (about a dozen more are coming).

Debug builds (`[profile.dev] opt-level = 1`) keep several copies of it on the stack wherever one is built, deserialized or moved by value. The client's F8 restart with the tuning directory (`crates/game/src/data/live.rs`, `restart_with_data` and `read_and_send`) now overflows a 2 MiB thread once six more kinds are added: `cargo test -p space_crystals --test tuning`, `f8_restarts_the_game_with_the_directory_read_again`, aborts with a stack overflow. A sim test already works round it (`crates/sim/tests/rules.rs`, `rules_that_change_more_than_numbers_are_refused`, run on a 16 MiB thread because "its rulesets, held side by side, outgrow a test thread's default stack"). The game's own threads have the same limits, so the fix is to keep the tables off the stack, not to raise limits.

## Goal
1. **`Table` keeps its values on the heap** (a `Box<[V; N]>` or the like), with the same API: `new`, `from_fn`, `iter`, `get_mut`, `Index`, and the same serde form (a map by key, every key required). `new` may stop being `const`: adapt its callers (`Ruleset::builtin` and any table built as a `const`).
2. **The deserializer builds the values on the heap**, with no `[Option<V>; N]` on the stack.
3. **Look for other by-value copies** of a `Ruleset` or a defs array on the tuning path: the client's `TuningData` and `read_and_send`, the sim's rules check and `Sim::set_rules`. Fix any that still put a table-sized value on the stack; leave the rest alone.
4. **A guard:** a test that `size_of::<Ruleset>()` stays small (a bound like 1 KiB), its doc saying in your own words why: a ruleset moved by value must not grow with the kinds.
5. **The workaround:** drop the 16 MiB thread in `rules.rs` if the test passes on the default stack; keep it, and say so, if not.
6. **The docs:** where the architecture docs describe `Table` or the ruleset's layout (grep `Table` in `docs/architecture/tunables.md` and `ARCHITECTURE.md`), one sentence.

## Behaviour, goldens, perf
- **Unchanged:** every save, replay, data file and hash. No golden may move; if one does, stop and report it.
- **Perf:** indexing a table gains one pointer load, at most. The Director runs the perf A/B; don't.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- ruleset::`, `cargo test -p sc_sim --test sim_game rules` (find the program that holds `rules.rs` in `crates/sim/Cargo.toml`) and `cargo test -p space_crystals --test tuning`.
- **At the end, once each** (by about 28 of your calls):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**M9** builds a building's upgrade in place: `crates/sim/src/defs/structures.rs` (`StructureDef`), `sim/transform.rs`, the production and gate modules, `command.rs`, the events, and the command arms in the client and `crates/ai`. Keep out of those.

## Commits
- **One commit:** `R2: the ruleset's tables on the heap`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, commit what you have, marked WIP, and list what is left.

## Don't
- **Defs:** don't change any def, number or kind.
- **Stack sizes:** don't raise any thread's stack size or set `RUST_MIN_STACK` to make a test pass.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: the storage; the deserializer; other copies you fixed; `size_of::<Ruleset>()` before and after, and the guard; the `rules.rs` workaround; the checks.
