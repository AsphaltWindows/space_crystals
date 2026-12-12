# Task M8-2: Ability Cooldowns, and casts that cost no energy (design changes 0566, 0567; a mechanic phase)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Then the M8 plan, `/home/iv/dev/space_crystals/artifacts/director/m8-plan.md`: the adoption note, sections 1, 2.1 and 6, and M8-2 in 3. Don't read `ARCHITECTURE.md` whole (grep it) or other briefs. **This is a mechanic phase**: generic, driven by def data, tested with test defs; no unit gets it yet (M8-3, M8-5 and M8-7 give it to the Psion's abilities). Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. Start no timers or sleeps of your own.

## Your first command
Bring in M8-1 (the Psion's def; the Director is gating it now: if the gate finds something, the Director tells you), seed your build cache, then build, in the background:
`git merge --ff-only worktree-agent-ab6245e5cb1ff018d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab6245e5cb1ff018d/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `systems/mechanics/ability_cooldowns.md` (15 lines, all of it): each ability its own cooldown, started when it is used (not pressed; a cast refused or dropped starts nothing), refused while cooling down with the unavailable-command feedback, ready at birth, paused in stasis.
- `systems/mechanics/stasis.md`: the line on cooldowns pausing.
- The change entries `artifacts/designer/changes/0566-stasis-mechanic-split.md` and `0567-psion.md` (the Psion has no energy: every ability on its own cooldown).

## As built (from the plan; check before you build on it)
- **The one cooldown today:** `crate::cooldown` and `Object::cooldown: Option<Progress>` (capability tag 10), the GDO Radar Station's Scan, stepped in the economy phase at its owner's Power speed; `Reject::CoolingDown` and the client's `COOLING_DOWN_TEXT`. **Leave it as it is** (the plan's decision 1).
- **Casts:** `SpellDef` (`defs/spells.rs`), `SpellDef::OnUnit(OnUnitDef)`; `sim/cast_on.rs` (`check_cast_on`, `may_cast_on`, `casts_at_once`, `cast_on`, `step_casts`), `OrderKind::CastOn`. Today a cast without an energy pool fails.
- **Stasis:** `crate::stasis::holds`.

## Goal
1. **A cooldown per ability** (a new module, e.g. `crate::ability_cooldown`): a `cooldown` (ticks; 0 = none) on a spell's def, exported as data and checked by `Ruleset::check` (the checklist); the timers on the unit (`Object`, a new capability: the next tag above the highest in `sim/capabilities.rs`, saved and hashed only while set, so no golden moves; name the tag in your report). Key each timer by something that stays right when the rules are replaced between ticks (`SetRules`), not by a position in a list that a patch can reorder; say what you chose.
2. **The rules:** started when the cast happens, at once or when an order reaches it; never at the press, on a refused cast or a dropped step; a unit is born with every cooldown ready; refused with `Reject::CoolingDown` while running (each ability its own timer, using one touches no other); stepped once a tick, beside `cooldown::step`, **not stepped while the unit is in stasis**, so that a stasis of n ticks delays readiness by exactly n.
3. **Casts that cost no energy:** a spell whose cost is nothing is cast by a unit with no energy pool (e.g. `CastCost::Free`, or what fits the code); no energy is spent or checked for it.
4. **A query for the client** (M8-6a shows the time left on a button): e.g. `Sim::ability_cooldown(unit, spell) -> Option<(left, total)>`.
5. **The client** compiles; show nothing new yet (M8-6a).

## Tests
Unit tests beside the module, with test defs (a free targeted unit cast with a cooldown; two such spells on one unit):
- cast at tick t: refused until t + N, castable at t + N;
- a refused cast (out of range, bad target) starts nothing; a dropped queued step starts nothing;
- two abilities: using one leaves the other ready;
- a unit just trained has every cooldown ready;
- in stasis from t to t + s: ready at t + N + s exactly;
- a free cast by a unit with no energy pool works, and spends nothing;
- the save round trip and the hash: a unit with a running timer saves and loads equal; with none, the hash is as before.
- **The docs:** `docs/architecture/combat.md` (or where spells and casts are described: grep), and the stasis doc's list of what pauses.

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- <your module>::` and the cast tests (`cargo test -p sc_sim --lib -- cast_on`).
- **At the end, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::` and the tuning test program (the checklist).
- **Not run by you:** the seed sweep, `ai_games`, the perf A/Bs.

## Running beside you
- **M9-A2** (the client's launch and teardown): `crates/game/src/{front_end*, playtest_menu*, ai_players.rs, replay/, lib.rs, hud/minimap*, fog*, camera*}`. Keep out of those.

## Commits
- **One commit:** `M8-2: ability cooldowns; casts that cost no energy (0566, 0567)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Amend after each part that compiles. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Radar Station's cooldown:** leave it.
- **The Psion's def:** give it no ability (M8-7 does).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the timers' data, key and tag; where they start, are refused and step; the stasis pause; free casts; the query; the tests and checks; anything left. Then **Handoff**, at most 8 lines, for M8-3 (Preserve, a self-cast stasis) and M8-5 (Anchored Teleport), which give abilities cooldowns.
