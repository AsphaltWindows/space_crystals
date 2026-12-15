# Task M12-O1b: High-Density Batteries, Precision Collimators and the relay's first link: the build, the tests, the goldens, the docs, the checks (finishing M12-O1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase spent its whole context reading: you have the map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from its worktree, and build, in the background:
`git cherry-pick ebcb5d489 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a157ed50b441c93d1/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
The earlier phase (M12-O1, commit `ebcb5d489`, now yours) wrote the Optics Lab's two one-offs and the relay's new first link; **none of it has been compiled**. The design: a deployed Laser Battery reaches a Prism within its deployed weapon's Range, measured edge to edge as that weapon's range is (research raising the Range raises the link); Prism to Prism stays centre to centre; **Precision Collimators** gives its researcher's Prism-to-Prism links +1 grid unit, at once on completion; **High-Density Batteries** raises its researcher's Laser Batteries' energy capacity by 20 (100 to 120): those on the map get the 20 empty, new ones start full at 120, Amplify from full spends 120. What it wrote:
- **The first link** (`crates/sim/src/relay.rs`): a `Reach` built by `Reach::of(o, research)` from the Battery's weapon with research applied (`combat::cycling_weapon`), checking `targeting::within_range` on the gap between the two shapes, both elevations Exempt (the Prism flies); the nearest Prism picked by that gap; `Node.shape`; `link` adding `tech_effects::link`. `Research` passed to `prisms`, `node`, `holds`, `reachable`, `check`; their callers in `crates/sim/src/sim.rs` (about line 269) and `crates/sim/src/sim/gate/orders.rs` (about 174). `RelayingDef {}` now empty (`crates/sim/src/defs/units.rs`), with `defs/syndicate/units/laser_battery.rs` and its def test.
- **Precision Collimators:** `Effect::Link { kinds, gu }` (`Effect`'s last variant, `crates/sim/src/defs/research.rs`), read by `tech_effects::link`, checked in `crates/sim/src/ruleset/check.rs`; `PRECISION_COLLIMATORS` gives the Prism +1.
- **High-Density Batteries:** `PoolUse::Energy`; `Object::energy_raised: u32` (`crates/sim/src/object.rs`), hashed under tag 51 only when not 0 (`HASHED` in `crates/sim/src/sim/capabilities.rs` puts 51 after 7). In `crates/sim/src/energy.rs`: `max_of`, `start_raised`, `raised`; `of` and the regeneration use the raised maximum; `fresh` takes the owner's research and starts full at 120; `on_change_kind` keeps the room. `give_tech` (`crates/sim/src/sim/producers/research.rs`) adds the room empty at completion. `max_of` is used in `sim/rules.rs` (`follow`) and `testing/invariants/energy.rs`. `HIGH_DENSITY_BATTERIES` names `LaserBattery` and `LaserBatteryDeployed`, +20; `the_one_offs_follow_the_design` lists both effects.
- **Tests, never run:** in `crates/sim/tests/relay/main.rs`, `a_prism_within_8_gu_of_the_battery_edge_to_edge_is_in_reach_though_their_centres_are_farther` (replacing the old 8 / 8.1 centre-to-centre test) and `precision_collimators_link_prisms_at_9_gu_and_leave_the_battery_s_reach`; in `crates/sim/tests/laser_battery/capacity.rs`, `high_density_batteries_raise_the_battery_to_120_empty_and_new_ones_start_full` and `amplify_from_full_spends_the_whole_120`.

**Risks it named:** `crate::combat::targeting` may not be visible from `relay.rs`; `libm` may not be a dev-dependency of the `laser_battery` test program; a change of kind (deploying, packing up) builds a capability's start with no players' research (`Fresh.players` is empty in `capabilities::of_kind`), so the room must come across the change as `on_change_kind` means it to; its tests assume a Battery spawns axis-aligned (edge distances +42 su east, +58 su south) and that `grant_at` gives the tech to the player whose Prisms the test links. **A client test will fail:** `crates/game/src/command_ui/interface/tests/relay.rs` (about lines 36 to 55): its Prism 3 at `Y + 8.1 * gu` (centre) is now within reach.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/syndicate/structures/optics_lab.md > Research`; `factions/syndicate/units/laser_battery.md > Relay` and `> Research upgrades`, its Placeholder stats; `factions/syndicate/units/prism.md`; `systems/combat.md > Range Measurement`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0619-high-density-batteries-precision-collimators.md`, `0620-relay-battery-range-collimators.md` (0620 replaces part of 0619).

## Goal, in this order (amend the commit after each step)
1. **The build passes**, then `cargo test -p sc_sim --lib -- relay energy tech_effects ruleset capabilities`. In the capabilities' `tags_are_unique_and_in_hash_order`, turn the inline exception for tags 50 and 51 into a named list with its doc (the tags of hashed parts numbered after the unhashed ones: each took the next free number, hashed where its capability's order puts it).
2. **The four tests pass**, each showing what its name says. Where a test is wrong (a distance, a facing, the player granted), fix the test; where the code is wrong, fix the code and say so.
3. **The rest of the Verification:** a Prism whose shape is within 8 grid units (the gap) of a deployed Battery is reachable though their centres are a little over 8 apart; after Precision Collimators two Prisms 9 apart (centres) chain, at 9.5 they don't, and a Prism 9 from a Battery (the gap) is still out of reach; after High-Density Batteries a full Battery reads 100 of 120 and charges to 120, a new one starts at 120, Amplify from full spends 120; a researched Battery deployed and packed up keeps its 120 maximum and its charge; the other player's Batteries and Prisms unchanged. Add a test for each not covered.
4. **The client test:** move its Prism 3 out of reach by the new measure (edge to edge), rename the test to what it shows, fix its doc; it must ask the sim's reach, not hold its own number.
5. **Goldens** (`cargo test -p sc_sim --test sim_golden`): no computer player researches the two one-offs, so only the first link's measure can move one (`syndicate_lasers` first). For a golden that moves, prove the cause: with a throwaway edit making `Reach` measure centre to centre within 8 grid units again, it must pass; undo the edit, then re-bless it (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`). Any other move: report it, don't re-bless it.
6. **Docs:** `relay.rs`'s module docs (its bullet saying ranges are measured centre to centre, about line 33), `energy.rs`'s module docs, and `docs/architecture/` where the relay and the energy pool are described (`grep -rln -E 'relay|energy pool' docs/architecture`): the first link and the two one-offs. Cite design locations; never quote them.
7. **The commit:** amend it, its subject `M12-O1: High-Density Batteries, Precision Collimators, and the relay's first link by the deployed Battery's weapon Range` (without `WIP`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-Ab** (finishing the Cults' augmentation Level 3 and the infantry's MaxHP 45): some 45 test files in `crates/sim/tests/` and the client's tests, `defs/cults/`, `augmentation/`, the panels' snapshot, `docs/playtest/controls.md`, and the Cults' and the GDO's goldens, `cults_vs_syndicate` among them: if that one moves for you too, report it; the Director re-blesses it after both merge.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other buildings' one-offs** (other phases), the client beyond its relay test, the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- what the build needed, and any fault the tests found in the code (with its fix);
- the tests (names), each with what it shows; the client test's change;
- the goldens re-blessed, with the proof (or none moved);
- the checks (each, green or not).
