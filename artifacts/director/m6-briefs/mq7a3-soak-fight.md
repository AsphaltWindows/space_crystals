# Task MQ7a-3: M7's kinds in the soak fight; the AI games; a Missile Turret against a Demolisher

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read the functions you need, not whole files (`grep -n` then `sed -n 'a,bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output piped through `grep -E '^error|panicked|FAILED|test result' -A5 | head -40`.

## Your starting point
Your worktree starts at origin/master: all of M7 but the Shield Battery's looks (in the Director's gate) and M7's new soak invariants (MQ7a-2, beside you).

## Why
The soak fight (`crates/sim/tests/pairings/soak/fight.rs`) puts each faction's units into a long fight with their abilities used, with every soak invariant checked after every tick. The Colonists' extras there are only the Legionnaires: none of M7's units, mechanics or casts are soaked.

## Goal
1. **The soak fight:** add to the Colonists' extras (`EXTRAS`) and their behaviour (as the Cults' casters are driven: `fn cast`, `fn mirage`, the per-tick `commands`), keeping each addition small:
   - a Slinger (Missile) and a Slinger (Rifle), converting now and then (`factions/colonists/units/weapon_conversion.md`);
   - a Skysling, a Lancer, a Warden, a Demolisher, a Talon (a glider), an Observer;
   - a Transporter, Transporting an own unit now and then (`Command::CastOn` with the Transport spell: grep how the Transporter's tests send it);
   - a Shield Battery: Overcharge on a hurt own unit, its Regeneration Field on (and off now and then), a Stasis Shield on an enemy unit (each only when it has the energy; the gate refuses it otherwise, and that's fine);
   - the M7 structures the fight's home needs for these, if any (spawn them, as the fight spawns its units: a debug spawn; no build chain).
2. **Run the soaks** (`grep -n soak crates/sim/tests/pairings*.rs | head` for their test names; some may be ignored: run them as their docs say) and the seed sweep (`cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`). A failing invariant or a panic: find which (a scene's mistake, e.g. a spawn on a blocked spot: fix your scene; or a real bug: report its test, seed and tick, and what broke, and don't fix the sim).
3. **The AI games** (`crates/ai/tests/games.rs`, `games/colonists.rs`): run them once, as their docs say; the computer players build no M7 kind (the user asked for no AI work): only report a failure.
4. **A Missile Turret against a Demolisher** (an open note: E9's probes saw a Missile Turret never fire at a Demolisher, maybe because it stood beyond the turret's 6 GU): a test beside the Demolisher's (`crates/sim/tests/demolisher.rs`): a Demolisher within 5 GU of an enemy Missile Turret on level ground is fired at (`SimEvent::ProjectileLaunched` from the turret, or the Demolisher's HP falling). If it isn't, find why and report it; don't fix the sim.

## Checks
- **At the end, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the perf programs.

## Running beside you
- **MQ7a-2** (M7's soak invariants): `crates/sim/src/testing/`, `kept_reloads.rs`, `regeneration_field.rs`. Keep out of those. Its invariants will run in your soak once both are merged: the Director runs that.

## Commits
- **One commit:** `MQ7a-3: M7's kinds in the soak fight; a Missile Turret against a Demolisher`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the soak fight builds with the first additions, and amend after each part that passes. When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim's rules:** change none. **The design:** don't change its rules or numbers. **Goldens:** re-bless none.
- **The AI:** change none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: the soak's additions; the soaks', the seed sweep's and the AI games' results; the Missile Turret's test (fired or not, and why); any real bug (test, seed, tick, what); the checks; anything left.
