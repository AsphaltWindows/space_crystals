# Task MQ7a: M7's soak invariants, and M7's kinds in the soak fight

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read module docs and the functions you need, not whole files. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next: a foreground command that times out keeps running, and a retry queues another behind it; pipe its output through `grep -E '^error|panicked|FAILED|test result' | head -30`.

## Your starting point
Your worktree starts at origin/master. Bring in E11a (the Shield Battery), which the Director is gating: `git merge --ff-only worktree-agent-aadaef7dc42008536`. M7's mechanics are all merged: stealth and detection (`crate::vision::hidden`), targeted unit casts (`sim/cast_on.rs`), Transport (`crate::transport`), Overcharge (`crate::overcharge`), the Regeneration Field (`crate::regeneration_field`), stasis (`crate::stasis`), the weapons' own reload clocks and multiple weapons (`crate::combat`), damage by distance and the damage ramp, the relay's reroute round a Prism in stasis (`crate::relay`), the portal upgrade in place, every caster's cast arc and the aimed Suppress (`sim/casts.rs`, `orders/cast_toward.rs`).

## Why
The soak invariants are checked after every tick of every test sim, the golden games, the fuzz and the seed sweep (`crates/sim/src/testing/invariants.rs`: read its module doc first; it names each invariant, I1 to Z1, and where it lives). M6's tail added its mechanics' invariants (U1, U2, J1, Q1, Y1, Z1, ...). M7's mechanics have none yet, but what their own tests check.

## Goal
1. **M7's invariants.** For each item, first check what the existing invariants and the mechanic's own module already guarantee (H1 bounds the Shields by the MaxShields an Overcharge raises; F1 bounds every buff's time; E1 the energy), and add only what is missing:
   - **stasis:** only units are ever in stasis, never a structure; its time left is within the longest Stasis Shield's (as `overcharge::longest()` does for Overcharge); a unit in stasis at the start and the end of a tick kept its position, facing, HP, Shields and energy, and gained no buff (`factions/colonists/units/shield_battery.md > Stasis Shield`: frozen in time, nothing affects it); it is aboard no carrier;
   - **Transport:** a unit in a Transport's delay doesn't move, and its delay is within the longest Transport's (`crate::transport`);
   - **the Regeneration Field:** on only on a type that has one, and never on with no energy (`regeneration_field.rs`' module doc: the tick that empties the energy switches it off);
   - **detection:** an enemy's hidden unit that none of a player's detectors covers is not in that player's sight (`crate::vision::hidden`; V1 checks the vision is a fresh build's, not this);
   - **the reload clocks:** each weapon's own clock within 0 and its reload (`crate::combat`);
   - **the damage ramp:** its level within its bounds, and back at its start on a new target (`systems/mechanics/` the ramp's file, `crate::combat`);
   - **the relay:** J1 with stasis: no Prism in stasis is a link or the target of a live chain (`factions/syndicate/units/laser_battery.md > Relay > A Prism in stasis`).
2. **For each new or extended check:** a letter-and-number name in the module doc's scheme; a line in the module doc; a negative test; a decision whether it is a rule of the game (`check_rules`, run by the fuzz) or of the state only, as its neighbours decide.
3. **The soak fight** (`crates/sim/tests/pairings/soak/fight.rs`): the Colonists' extras are only the Legionnaires. Add M7's units with their abilities used, as the Cults' casters are (`fn cast`, `fn mirage`): Slingers (converting now and then), a Skysling, a Lancer, a Warden, a Demolisher, a Talon, an Observer, a Transporter (Transporting an own unit), a Shield Battery (Overcharge on a hurt own unit, the field on, a Stasis Shield on an enemy); keep each addition small. Run the soaks (`grep -n 'soak' crates/sim/tests/pairings*.rs | head` for how they run) and the seed sweep, `cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`.
4. **The computer players' games** (`crates/ai/tests/games.rs`, `games/colonists.rs`): run them once; they build no M7 kind (the user asked for no AI work): only report a failure.
5. **An open note:** a Missile Turret fires at a Demolisher within its 6 GU (E9's probes saw it never fire, but they may have stood beyond it): a test beside the Demolisher's (`crates/sim/tests/demolisher.rs`). If it doesn't fire, find why and report it; don't fix the sim.

## Checks
- `cargo test -p sc_sim --lib` (the invariants' tests), `cargo test -p sc_sim --test sim_game`, the seed sweep (above), `cargo test --workspace --test sim_golden` (no golden may move: an invariant a golden breaks is a bug report, not a re-bless);
- `cargo test --workspace --no-fail-fast` to the end, once at the end;
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the perf programs (the Director runs them on a quiet machine).

## Running beside you
- **E11b** (the stasis shell and the field's ring): the client only (`crates/game/src/combat_effects/`, `docs/playtest/m7.md`). Keep out of those.

## Commits
- **One commit:** `MQ7a: M7's soak invariants; M7's kinds in the soak fight`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the first invariant and its negative test pass, and amend after each part that passes. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim's rules:** change none. An invariant a rule breaks, a soak that panics, a seed that fails: find which (a wrong invariant or a real bug); fix a wrong invariant; report a real bug with its seed and tick, and don't fix the sim.
- **The design:** don't change its rules or numbers.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 10 lines: each invariant (its name, what it checks, a rule or the state's); what already covered the others; the soak's additions; the soaks', the seed sweep's and the AI games' results; the Missile Turret's test; real bugs found (seed, tick, what); the checks; anything left.
