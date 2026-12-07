# Task M3b-2: finish Multiple Weapons (design change 0544): one test, three tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments and budget apply. **Your budget is 45 tool calls, a hard limit.** Keep tool output short (head, grep, cut, `-q`).

## Your starting point
Your worktree starts at origin/master (bb6362b1). Bring in the work: `git merge --ff-only worktree-agent-adc1c8b346d15f5a9` (one WIP commit, `26630ac6`, on bb6362b1). It is M3b: a unit's second weapon. Its brief, for what it was to build: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m3b-multiple-weapons.md`. The design: `systems/mechanics/multiple_weapons.md` (16 lines).

## What the WIP commit has (its author's report)
- `UnitDef::second_attack`; `AttackState::weapon: u8` (left out of files while 0, hashed only while not 0, AttackState hash tag 6, `combat/hash.rs`); `Weapons` with `hand`, `slot(n)`, `slot_for_target`, `ground_slot`; `cycling()` the weapon in hand; `WeaponSlots` one copy per weapon.
- `combat::take_weapon(o, slot, Clock)` (`combat.rs`), the one function that changes the weapon in hand: refused during Firing and Cooldown; else it stashes the old weapon's reload, cancels the sequence, sets the slot, resumes the new weapon's reload (`kept_reloads::stash`/`resume` read their own slot's reload). Phase 5e (`combat/step.rs`, `wanted`) calls it; while a switch waits, `Shooter::holding`/`may_hold` keep the target, lock or location engaged.
- The turret (`orders/turret.rs`) and the scan (`World::pick`) judge each candidate by its own weapon.
- `combat::Threat`, a bitset of domains, in place of `Option<TargetDomain>` for threat and `Abilities::attack`.
- `Ruleset::check`'s refusals; the client's reads (offers.rs, templates.rs, resolution.rs, beams.rs, bomb_marks.rs); `raw_reads` counts `weapons_of(`.
- **Tests:** `crates/sim/src/combat/weapons/tests/two.rs` (a Guard-based two-weapon `TestDef` on the Warden's timings) and `ruleset/check/tests.rs`: all pass but one.

## Goal
1. **The failing test,** `a_save_keeps_the_weapon_in_hand_and_the_reload_kept` (two.rs, about line 292): its first assertion expects the first weapon in hand, but in `watched(3, 3)` the unit acquires a target at once and has switched to its second weapon before that snapshot (`{"phase":{"Aiming":{"target":3}},..,"weapon":1}`). Fix the test's setup, not the code (e.g. take the first snapshot of a unit with only an aircraft in reach, or before its first step), and make the rest of the test pass. If the rest fails for a reason in the code, find it and fix it.
2. **Three tests left** (in two.rs): each weapon its own research (`combat::weapons`: a bonus to one weapon's Damage leaves the other's alone); the torpedo, DoublyDisjointed, lands where its target stood at the end of its Aiming, so a target that drives away is missed; Attack Ground refused for a two-weapon unit neither of whose weapons can target the ground (e.g. Air missiles with a FullyConnected Ground weapon).
3. **No client test:** the client can't declare a two-weapon kind until the Warden exists; leave them.
4. **The docs:** `docs/architecture/combat.md` (its "The weapons in hand" entry: the second weapon, the weapon in hand and `take_weapon`, the turret and scan per weapon, `Threat`; and the attack sequence's entry, where a switch happens) and `docs/architecture/object-model-state.md` (`AttackState::weapon`).
5. **Review the WIP's comments** for the rule: comments cite design locations and never quote the design; fix any that quote it.
6. **The commit:** amend it into one commit named `M3b: Multiple Weapons (0544)` with a body of a few lines (what it adds, the tests), ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Checks
- **While you work:** `cargo test -p sc_sim --lib -- combat::weapons` and `cargo test -p sc_sim --lib -- ruleset::`.
- **At the end, once each** (start them by about 33 of your calls): `cargo test --workspace --no-fail-fast` to the end (no golden may move: a golden that moves is a finding, report it, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **E6** (the Observer) adds a Colonists unit: `crates/sim/src/defs/colonists/`, `kind_registry!`, the client's `kinds/` and `templates/colonists/`, the panel snapshot. Keep out of those.

## Don't
- Change no rule of the design or behaviour beyond a bug you find; re-bless no golden.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: the test fix (and any code bug found); the three tests; the docs; comments fixed; the checks; anything left.
