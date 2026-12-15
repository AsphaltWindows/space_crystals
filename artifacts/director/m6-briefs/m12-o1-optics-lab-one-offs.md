# Task M12-O1: the Optics Lab's one-offs (High-Density Batteries, Precision Collimators) and the relay's first link by the deployed Battery's weapon Range

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3f52cb5617eefe39/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Optics Lab's two one-offs exist in the research table (`Tech::HighDensityBatteries`, `Tech::PrecisionCollimators`, queueable, with the buildings they need) but do nothing yet. **High-Density Batteries** raises the Laser Battery's energy capacity by 20 (100 to 120): the Batteries already on the map get the extra 20 empty, charging as usual; new ones start full at 120; Amplify from full spends the whole 120. **Precision Collimators** raises the relay's Prism-to-Prism link range by 1 grid unit (8 to 9, centre to centre). And the relay's **first link**, from a deployed Battery to a Prism, is no longer a range of its own: it is the deployed Battery's weapon Range, measured as that weapon's range (edge to edge), so anything that changes that Range changes the link.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`.
- `factions/syndicate/structures/optics_lab.md > Research` (High-Density Batteries, Precision Collimators, Level requirements);
- `factions/syndicate/units/laser_battery.md > Relay` (Giving the order, The relay, Chain breaks), `> Research upgrades`, its Placeholder stats (Battery, Range, Relay); `factions/syndicate/units/prism.md`;
- `systems/combat.md > Range Measurement` (edge to edge).
The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0619-high-density-batteries-precision-collimators.md`, `0620-relay-battery-range-collimators.md` (0620 replaces part of 0619: follow 0620 where they differ).

## The map (on master)
- **The relay:** `crates/sim/src/relay.rs` (module docs first: the reach of a relaying unit, the link range, [`reachable`], [`step`], [`holds`]), `RelayingDef` and `RelayDef` (grep them in `crates/sim/src/defs/`), the defs `crates/sim/src/defs/syndicate/units/{laser_battery,prism}.rs`; tests `crates/sim/src/relay/tests.rs` and `crates/sim/tests/` (grep `Relay`).
- **The energy pool:** `crates/sim/src/energy.rs` (capacity, regeneration), the Battery's numbers in its def.
- **A pool's capacity from research is built** (M12-O4, merged): `Effect::Capacity { kinds, pool: PoolUse, points }` (`defs/research.rs`), read by `tech_effects::capacity`; `PoolUse::Tank` only so far, its room stored on the tank (`patches::Tank::raised`), raised empty at completion in `Sim::give_tech` (`sim/producers/research.rs`) and at the raised maximum for new objects in `Sim::new_object`. **Add `PoolUse::Energy`** the same way for High-Density Batteries: `energy::max(kind)` doesn't know the owner, so the energy pool needs its room stored or its owner's research read where its maximum is; a later phase (the Cults' Fervor: the Disciple, the Prayer-mobile, the Shrine, a structure) uses the same variant, so build it for any object with an energy pool.
- **The Battery's surges** (M12-R3, merged): `surge::next(o, def, base)` works each surge out from the charge it uses and the weapon's base damage: Amplify from full spending 120 must still give the surge its design says (`crate::surge` module docs).
- **Research effects:** `Effect` in `crates/sim/src/defs/research.rs`, read through `crates/sim/src/tech_effects.rs` (`Effect::Range` the model of a per-kind effect); the two techs in `crates/sim/src/defs/syndicate/research.rs`. A weapon's Range from research: `tech_effects.rs` (the GDO's Reinforced Barrels).
- **The client** shows the relay's targets highlighted (grep `relay` in `crates/game/src`): it must ask the sim's reach, not hold its own number.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The first link:** a deployed Battery reaches a Prism within its deployed weapon's Range, edge to edge, as that weapon's range is measured (research raising that Range raises the link); Prism to Prism stays centre to centre. Remove the separate reach number if nothing else uses it.
2. **Precision Collimators:** the Prism-to-Prism link range +1 for its researcher's chains, at once on completion (highlighting, locking and the chain-break checks alike).
3. **High-Density Batteries:** the Laser Battery's capacity +20 for its researcher, the existing Batteries' extra 20 empty at completion, new Batteries full at 120; Amplify from full spends 120. Both forms (mobile and deployed) if the pool is on both.
4. **Tests**, per the two entries' Verification: a Prism whose shape is within 8 grid units (the gap) of a deployed Battery is reachable though their centres are a little over 8 apart; after Precision Collimators two Prisms 9 apart (centres) chain, at 9.5 they don't, and a Prism 9 (gap) from a Battery is still out of reach; after High-Density Batteries a full Battery reads 100 of 120 and charges to 120, a new one starts at 120, Amplify from full spends 120; the other player's Batteries and Prisms unchanged.
5. **Goldens:** the first link's measure may move a golden where a relay was given or held near its edge (`syndicate_lasers` first): find each move's cause; re-bless (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`) only a golden whose move you have traced to the first link's new measure, and report it with the trace. Any other move is a fault: report it, don't re-bless it.
6. **Docs:** `relay.rs`'s module docs and `docs/architecture/` where the relay and the energy pool are described: the first link, the two one-offs. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name, and `cargo test -p sc_sim --lib relay`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-Ab** (finishing the Cults' augmentation Level 3 and the infantry's MaxHP 45): some 45 test files in `crates/sim/tests/` and the client's tests, `defs/cults/`, `augmentation/`, the panels' snapshot, `docs/playtest/controls.md`, and the Cults' and the GDO's goldens, `cults_vs_syndicate` among them: if that one moves for you too, report it; the Director re-blesses it after both merge.
- **Merged since this brief was written:** M12-O3 (`be8d87586`): `Effect::Thrusts` is now `Effect`'s last variant (yours go after it), `Fresh.players` (`crate::sim::capabilities`) gives a capability its owner's research as an object is made, and `Thrust.extra` took the capabilities' hash tag 50 (the next free one is 51; `tags_are_unique_and_in_hash_order`).

## Commit
One commit, `M12-O1: High-Density Batteries, Precision Collimators, and the relay's first link by the Battery's weapon Range`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Laser Weapons line's surge damage** (done before you, M12-R3): keep it as it is.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the first link's measure, and where the two one-offs apply;
- the tests (names), each with what it shows;
- any golden re-blessed, with its trace;
- the checks (each, green or not).
