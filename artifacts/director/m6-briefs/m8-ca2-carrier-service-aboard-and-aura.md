# Task M8-CA2: the Carrier's service aboard (repair, charging, the Overcharge on leaving) and its Shield Regeneration Aura

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The Carrier's phases fill 140k in 68 to 100 calls: work in the order below and amend after each step that works, so a stop leaves a whole step.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. Start no timers or sleeps of your own. **Write the tests with one shared setup helper.**

## Your first command
Your worktree starts at origin/master (the Carrier, Launch Talons merged). Bring in the Star Portal's rally into a Carrier (one commit, CA1C_COMMIT, its gate running) unless master has it by now, seed your build cache from an idle one (built at master's code but that commit), and build, in the background:
`(git log --format=%s -40 | grep -q "^M8-CA1c: the Star Portal's rally" || git cherry-pick CA1C_COMMIT) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6c91e97c57cfe5b3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md`: `> Service aboard` (`> Repair`, `> Charging`), `> Shield Regeneration Aura`, `> Destroyed` (Charged Talons thrown out gain their Overcharge), `> In stasis` (repair, charging and the aura pause), its Placeholder stats (repair 10 HP/s; charging 128 frames a Talon; the Overcharge at the Shield Battery's values; the aura's radius 6 grid units, +2 Shields a second); `systems/mechanics/carrying.md > Service aboard`; `systems/mechanics/shield_regeneration_aura.md`; `factions/colonists/units/shield_battery.md > Overcharge`; `systems/mechanics/energy_and_effects.md > Timed effects` (a recast restarts, no stacking). Design change 0586's Verification (Service, Launch, Aura, Destruction lines). In short:
- Both services are free, run every tick at once, each on one Talon aboard.
- **Repair** takes the damaged Talon longest aboard, until it is at full HP, then the next damaged one.
- **Charging** takes, among the Talons not yet Charged, those at full HP first, then the others, each group longest aboard first. A charge under way runs to the end even if a Talon of higher priority boards. A Talon that leaves mid-charge loses its progress. A Charged Talon stays Charged aboard, also when a launch stops before its turn (0590).
- **On leaving** (launched or thrown out), a Charged Talon gains the Battery's Overcharge for its full duration from that tick, and is no longer Charged. A Talon that boards overcharged keeps its Overcharge running, which ends at its time aboard; leaving Charged while still overcharged is a recast.
- **The same Talon for both services** (Q0256, open, non-blocking): build the Director's reading, **independent picks**: each service picks by its own rule, both may take the same Talon (a lone damaged Talon aboard is repaired and charged together). Keep each pick in one small function, easy to change.
- A Carrier can't be Disabled (the Psion's Disable takes ground vehicles only: `systems/mechanics/disable.md > Rules`), so stasis is the only pause; use the shared rule (`crate::acts::held`), as the aura's `gives` does.

## As built
- **The hold**: `crate::carry`'s docs, `CarrierArchetype::Hangar { launch_interval, passengers_survive }`, `carry::hangar`; passengers in `Sim::held` at `network::Place::Carrier`, each a `Held` with its `Object` and `since`; `Sim::passengers(carrier)`, longest aboard first (`sim/holding/carriers.rs`).
- **The way out**: `Sim::leave_hangar` (`sim/holding/hangar.rs`), through which both `throw_out` and Launch Talons' `launch_talon` (`sim/holding/launches.rs`) bring a passenger back; its doc reserves it for what a passenger gains as it leaves.
- **The Overcharge**: `crate::overcharge` (`give`, `cut`, `raise`, `holds`), `Sim::overcharge(target, amount, duration)` (`sim/overcharge.rs`); the Battery's values in its def (`OnUnitDef` amount and time: read them from there, one source, no copied numbers); timed effects on `Object::buffs` (`crate::buffs`, its `step`).
- **The aura**: `crate::regeneration_aura` (`RegenAuraDef { radius, bonus, affects }` on `UnitDef::regeneration_aura`, `gives`, `affects` by domain, `Auras::bonus` (one bonus at most)); the Battery's in `defs/colonists/units/shield_battery.rs` (`TargetDomain::Ground`).
- **A model for a free HP service**: the Healing area's docked service (`crate::hp_restoration`'s `docked`, stepped by the supply loop); the repairs' step (`sim/repairs.rs`).
- **The Carrier's def**: `defs/colonists/units/carrier.rs`.

## Goal, in this order (amend after each)
1. **The aura**: data only, `regeneration_aura` on the Carrier's def (6, 2.0, Air), if the aura's code covers it. Tests:
   - a damaged Talon near the Carrier regenerates at the natural rate + 2 a second (0586: 6 a second);
   - the Carrier's own Shields too;
   - a ground unit beside it gains nothing;
   - a Shield Battery beside it adds nothing more for air units;
   - nothing while the Carrier is in stasis;
   - Talons aboard gain nothing.
2. **Repair aboard**: the service's numbers on the Carrier's data (the Hangar archetype or a def beside it), the step once a tick in a fixed place in `sim/phase.rs` (each Carrier in id order; say where in the module's or phase's docs), paused while the Carrier is held. Tests:
   - two damaged Talons: the one longest aboard gains 10 HP a second until full, then the other;
   - nothing in stasis, resumed after.
3. **Charging and the Overcharge on leaving**: the charge under way (the Talon, its frames) and each Talon's Charged mark as state, hashed (under the next free tag of its namespace: say which) and saved; the gain in `leave_hangar`. Tests:
   - a full-HP Talon boarded after two damaged ones is Charged first, after 128 frames, then the next by the rule;
   - a charge under way finishes when a full-HP Talon boards meanwhile;
   - launched mid-charge, its progress is lost (back aboard, a full 128 frames again);
   - launched Charged: the Overcharge with the Battery's amount and its full duration from the launch tick, the mark gone;
   - not Charged: none;
   - thrown out Charged (the Carrier destroyed): the Overcharge;
   - a launch stopped mid-stream (0590): those aboard keep their mark, and the next launch gives it;
   - boarded overcharged: the Overcharge ends at its time aboard, so the Talon comes out with none and its Shields at most its normal maximum if launched uncharged after that time (check whether `buffs::step` reaches held units: if not, make it, or show the test right without it);
   - leaving Charged while overcharged: a recast (duration restarted, no stacking);
   - a lone damaged Talon repaired and charged together (Q0256's reading);
   - charge and repair paused in stasis;
   - a save/load round trip and the state hash mid-charge (the loop in `tests/transport/saves.rs`).
4. **A public read for M8-CA3** (the passenger pips show each Talon's HP and its Charged mark): e.g. `Sim::charged(unit)`, or the mark on what `Sim::passengers` returns.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-DT** (the detectors: `vision/detection.rs`, `vision/scans.rs`, `network/services.rs`, the Missile Turret's, Skysling's, Prism's, Garrison's and Bastion's defs, `testing/invariants/detection.rs`; perhaps `buffs.rs`' Null Chamber arms). Keep out of those; if you must change `buffs::step`, keep the change small.

## Commit
One commit, `M8-CA2: the Carrier's service aboard (repair, charging, the Overcharge on leaving) and its aura`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the goldens**, **Launch Talons** and **the portal's rally** (as built: only the gain in `leave_hangar`), **the client** (M8-CA3: if a client match needs a new arm to compile, the plainest), the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the aura (data only or code);
- the repair (where it steps);
- the charging state (its hash tag) and the gain on leaving;
- the Overcharge's expiry aboard (how);
- each test (green, or what it found);
- design gaps;
- the checks (each, green or not).

Then **Handoff**, at most 2 lines, for M8-CA3 (the client: the pips' read, the aura's look if any) and M8-CA4 (the golden, the soak).
