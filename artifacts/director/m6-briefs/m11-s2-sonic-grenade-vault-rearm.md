# Task M11-S2: the Sonic Grenade is rearmed at a Vault (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Phases that read before they build run out of context.** This one is small: read the map's functions only, and build early.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ababfe0a2f17f4246/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Grenadier's Sonic Grenade is built (M11-S1): it carries one, held from its creation and spent by the throw (`Object::grenade_thrown`, `crate::sonic_grenade::carries`); without it R is refused (`Reject::NoSonicGrenade`). The design rearms it at a **Vault**: while the Grenadier is inside the Tunnel Network and its owner has a Vault, network-wide, taking one of the Vault's places like any re-arming (2 units at a time per Vault, first come first served), free, in 80 frames (5 s).

## The design (cite locations, never quote)
`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)` and its placeholders (Vault rearm 80 frames); `factions/syndicate/structures/vault.md` (its Throughput, network-wide service). The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0610-sonic-grenade.md`.

## The map (line numbers on master, approximate)
- **The Vault's service:** `crates/sim/src/network/services.rs`: the module doc (line 18: 2 units at a time per Vault, the others waiting); `has_vault` (209), `vault_slots` (215), `waits_for_vault(held)` (238), `rearms(o) -> Option<AmmoDef>` (249: the Specter's ammo, `Rearm::Network`), `rearm(held)` (261), `vaults(objects, held)` (283: who takes a slot this tick, the tanks' refills). The held units are `Held` records (the units inside the network, off the map's objects).
- **The grenade:** `crates/sim/src/sonic_grenade.rs` (`carries`, `throws`, `GrenadeCapability`, tag 47, hashed only while `grenade_thrown`); the placeholder's 80 frames belong in the grenade's def (`SONIC_GRENADE`, `defs/syndicate/units/grenadier.rs`) or the Vault's (`VaultDef`), as the Specter's rearm time is in its `AmmoDef`.
- **Tests to copy:** the Specter's rearm at a Vault and the Shadebringer's recharge (grep `has_vault\|Vault` in `crates/sim/tests/` for their modules); the grenade's tests (`crates/sim/tests/sonic_grenade/`, in `sim_syndicate`).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The rearm:** a held Grenadier without its grenade waits for a Vault slot of its owner's like the Specter does, and after 80 frames in the slot it carries its grenade again; any progress state is hashed and saved only while it runs, so that no golden moves. Decide, as the Specter's rearm does, what a Grenadier that leaves the network mid-rearm keeps, and say which in your report.
2. **Tests** (in `crates/sim/tests/sonic_grenade/`, a new file):
   - after its throw, a Grenadier that enters a Tunnel with a Vault in the network carries its grenade again 80 frames later, and R works again;
   - without a Vault, it stays empty;
   - with both of a Vault's places taken (two others being served), it waits its turn;
   - a Grenadier that still carries its grenade takes no place.
3. **Docs:** where the Vault's service is described in `docs/architecture/` (grep `has_vault\|vault_slots`), and the Sonic Grenade paragraph in `combat.md`. Cite design locations; never quote them.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_syndicate sonic_grenade::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M11-P1b** (the Propulsion Labs' research): `crates/sim/src/defs/research.rs`, `defs/gdo/`, `tech_effects.rs`, `carry.rs`, `sim/holding/`, `sim/network/entries.rs`, `sim/producers/release.rs`, `orders/resolution.rs`, `landing.rs`, `economy.rs`, `crates/sim/tests/labs_research/`, `docs/architecture/production.md` and `combat.md`'s armour paragraph. Keep out of their files.

## Commit
One commit, `M11-S2: the Sonic Grenade is rearmed at a Vault`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The client** (a later phase).
- **The design.** A gap goes in your report.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- how the rearm is built (state, where it steps), and what a Grenadier leaving mid-rearm keeps;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
