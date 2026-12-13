# Task MQ8a3: M8's invariants, part 2 (E2 energy, O2 around-caster casts, U3 underground, the aura's negative test), the Psion in the soak fight, the docs' invariant list, 0566's stale citations

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **The invariant phases before you filled 140k+ in 55 to 110 calls: keep your context tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. **Compile after each step; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in MQ8a's two commits (the fix `40f6c68e`, the invariants C2, V3, A2, X2 `9ec2cbb9`; their gate running) unless master has them by now, seed your build cache from an idle one, and build, in the background:
`(git log --format=%s -40 | grep -q '^MQ8a: the invariants' || git cherry-pick 40f6c68e 9ec2cbb9) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab4c2d172a8121a67/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
`systems/mechanics/energy_and_effects.md > Queueing` and its energy rules; `systems/mechanics/stasis.md` (cited by `> Rules`, never `shield_battery.md > Stasis Shield`, for a stasis rule); `systems/mechanics/shield_regeneration_aura.md`; underground surfacing as 0580 left it (`underground::reserves`, `below_ground`); `factions/colonists/units/psion.md`.

## As built (MQ8a and MQ8a2's notes)
- The invariants: `crates/sim/src/testing/invariants.rs` (each checked from `rules()`), modules in `testing/invariants/`; C2, V3, A2 and X2 are new (MQ8a2), with a shared test harness `invariants/edits.rs` (`a_tick_on`, `psions()`) for negative tests by editing a saved state. The phase order matters for tick-to-tick rules: commands and casts before the economy phase, `economy::step` before `step_falls` (stasis release).
- Put a unit in stasis in a test through `Sim::stasis`, never by setting `Object::stasis` by hand (X2 then fails on what it was engaging). A bike meeting a stopped vehicle head-on waits ~55 ticks before steering round it: mind it in timing tests.
- `Unit::dropped` is a scratch value in `orders/world.rs`, never saved: no invariant can see it.
- N2 (`fields.rs`) builds its auras from `sim.objects()`, which skips units in stasis, disabled ones and passengers.

## Goal
1. **E2, energy** (in `energy.rs`' family): for a unit on the map at both checks, energy falls only with a cause that tick: an event from it (`CastOn`, `Cast`, `AnchorLaunched`, `Mirage`, `ShroudStarted`), a `KindChanged` of it, a `RulesChanged`, a stasis started now (a self-cast), a Shroud as its current order at either check, or a surge (`surge::has`). A negative test.
2. **O2**: a `CastToward` whose ability is cast round its caster (`AbilityArea` not `Toward`) is never in `Behaviour::Approach`. A negative test.
3. **U3, underground** (in `detection.rs` or `reservations.rs`' family): a `below_ground` unit is hidden from everyone but its owner (`Hiding::own`), has no record in a non-owner's vision, no Disable, and is no unit's `attack.target` for a player it is hidden from; a unit that `reserves` its spot is hidden from no one and its domain is Ground (`combat::targeting::object_domain`); a unit disabled at both checks that reserved its spot at the earlier one still reserves it. "An obstacle from the same tick": a targeted test instead, beside the surfacing tests. A negative test for the invariant.
4. **The aura**: extend `fields.rs`' negative test: a Battery in stasis gives no bonus; add a test that a Battery carried as a passenger gives none (where a carrier can hold it; if none can, say so).
5. **The Psion in the soak fight** (`crates/sim/tests/pairings/soak/fight.rs`): `(Psion, 2)` in the Colonists' extras, with commands: a Disable on the nearest enemy ground vehicle (`cast_on`), a Phase Anchor and later its Phase Shift, a Preserve, some of them Shift-queued behind Moves (`queue: true`). Run the soak's fight once (release, `--ignored`; its filter, if it has one, to the Colonists' pairings) and report its summary lines.
6. **0566's stale citations**: the comments that cite `factions/colonists/units/shield_battery.md > Stasis Shield` for a general stasis rule (frozen in time, nothing affects or moves it, no new effects) re-pointed to `systems/mechanics/stasis.md > Rules`: grep the citation in `crates/`; keep the ones about the Stasis Shield itself (the spell, its targets, its looks).
7. **Docs**: the invariants' list in `docs/architecture` (grep `X1` or `N2`): C2, V3, A2, X2 (MQ8a2's) and yours, citing locations only.

## When an invariant fails on master's behaviour
Check the clause against the design first. A sim fix of up to about 20 lines goes in its own commit `MQ8a3 fix: …` with a test; anything larger, or a clause the design doesn't settle: report it with its reproduction and leave that clause out with a note. A test that sets state by hand outside the rules: fix the test, not the invariant. Never weaken a clause silently.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move without the Director); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Commit
One commit, `MQ8a3: the invariants E2 (energy), O2, U3 (underground), the aura's tests; the Psion in the soak fight; 0566's citations`, amended as you go (fixes in their own commits before it), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the client**, **the AI**, **the goldens**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commits.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each invariant (id, module, negative test, clauses left out and why); the targeted tests; the soak fight (the Psions' casts, its summary); 0566's citations (how many re-pointed); fixes and failures; the checks (each, green or not). Then **Handoff**, at most 4 lines, for MQ8b (seed sweep, `ai_games`, perf A/B).
