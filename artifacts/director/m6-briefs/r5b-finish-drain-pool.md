# Task R5b: Finish the drain pool and the fields table

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

R5 built the Shadebringer's one drain pool (0468), the table of ground fields and the client's one rule for who sees a field (0483), and stopped at its budget before its checks were done. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/r5-drain-pool-and-fields.md`: read its Goal and Tests, which still stand. You finish it.

## Start
Your worktree is fresh from master. Take R5's work first: `git reset --hard worktree-agent-a3a0a4d8f2bec36f7`. That branch is R5's one commit, marked WIP, rebased on master.

## What R5 built
- **The pool:**
  - `UnitDef::tank: Option<TankDef { capacity, starts_full, refill, min, toggles: &[ToggleDef { lays, drain }] }>`;
  - `Object::tanks: Option<patches::Tank { used, sludge: Toggle, smoke: Toggle }>`, in `crates/sim/src/patches/tank.rs`, with its tests in `patches/tank/tests.rs`.
- **The fields:** `Ruleset::fields`, a table of `FieldDef { radius, life, linger, slow }` by `PatchKind`, read through `PatchKind::def()`. Its rows are SLUDGE and SMOKE, and they export as `defs/fields/<kind>.json`.
- **The client:**
  - `Sight::shows_field(tile)` in `fog/sight.rs`, used by `shroud_view` and by `patches_view`, whose discs are now clipped per tile;
  - one gauge bar, `HpBar::tank`.
- **The numbers changed by 0468:** in `tests/sludge/main.rs`, the client's `interface/tests/shadebringer.rs` and the golden `syndicate_sludge.rs`.

## Goal
1. **The golden `syndicate_sludge` fails** at `crates/sim/tests/golden/syndicate_sludge.rs:192` (`seen.both_filling > 100`).
   - **Why:** at 0468's refill of 10/s, B's partly used tank fills in about 130 ticks, so the two Shadebringers seldom refill at the same time.
   - **Retime the scenario** so that both refill together for a good while again, keeping what it shows: two Shadebringers sharing a Vault's slots side by side. For example, B uses more of its tank before it goes in, or the two enter within a few ticks of each other.
   - Don't just lower the threshold.
   - Then re-bless it alone: `SC_BLESS=1 cargo test --workspace --test sim_golden`.
2. **Run what R5 didn't, and fix what they find:**
   - the sludge and shroud test programs (`grep -lE 'sludge|shroud' crates/sim/tests/sim_*.rs`);
   - `cargo test -p space_crystals`: the client, with R5's two new tests, the panel snapshot (it must not change) and the data layout's tests;
   - `cargo test -p sc_sim --lib`;
   - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check`.
3. **Docs:** rewrap lines 12–16 of `docs/architecture/tunables.md` to 120 columns, and check the new `defs/fields` row in `docs/tuning.md`.
4. **Smoke's `linger: None` is the design,** not a placeholder: `factions/syndicate/units/shadebringer.md` says each piece lasts its time and then clears. Leave it unmarked.

## Commits
- **Amend R5's WIP commit with your fixes** (`git commit --amend`), and give it the message `Shadebringer: one drain pool (0468); a table of ground fields; one rule for who sees a field (0483)`, without the WIP note, keeping its trailer lines.
- **Then commit the golden's re-bless on its own:** `Golden: syndicate_sludge re-blessed for 0468's pool`. Its message gives the old and new hashes, and why it moved.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **SC's parts:** the Cover toggle on the Shadebringer's def, and smoke's effect.
- **Other goldens:** none moves (`cargo test --workspace --test sim_golden`).
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 8 lines:
- how you retimed the golden, and its old and new hashes;
- what the test programs, the client tests and clippy found, and your fixes;
- anything left.
