# Task M13-G2: the Gunworks' research: the client, the tests, the docs, the checks (finishing M13-G)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at that commit's code), and build the sim, in the background:
`git cherry-pick 07ad9301 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac67be59b4b7fcab1/target target && cargo build -p sc_sim --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The earlier phase (M13-G, commit `07ad9301`, now yours) gave the Cults' Gunworks its research in the sim; it ran out of context before any test ran. Done in it:
- **Techs** (`crates/sim/src/defs/research.rs`): `Tech::GunTuningL1`, `L2`, `L3`, `Tech::LongBarrels` (indices 53 to 56), `ResearchLine::GunTuning` (its enum's last), the table sized 57, the pinning test extended; their defs in `crates/sim/src/defs/cults/research.rs` (helper `gun_tuning()`), Long Barrels `Effect::Range { kinds: [Gunner], gu: 1.0 }`; `augmentation/levels.rs`' `Levels::line` covers the new line.
- **The Gunworks** (`crates/sim/src/defs/cults/structures/gunworks.rs`): as the Temple: a queue engine, research (queue 5), doors (B in, C out, 4 Recruits), its def test rewritten.
- **Amounts:** Gun Tuning on the Militant (+1), the Gunner (+2), the Seeker (+1), the Sparrow (+1); none on the Hand of Heaven or the Recruit's own attack.
- **The Garrison's and the Bastion's Recruits** now fire the Militant's attack raised by the owner's levels: `crates/sim/src/combat/occupants.rs` `weapon()` (about line 82, `super::upgrades::raised`). A Gunner inside gets its Damage and Range from research through `cycling_weapon` (5 + 1 + 1 = 7 with Long Barrels).
- **One test changed, not run:** `crates/sim/tests/cults_construction/tech.rs` `a_right_click_on_one_with_recruits_is_a_move` now expects Enter on the Gunworks.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/structures/gunworks.md > Research` (Gun Tuning, Long Barrels, Level requirements, Costs, Panel), its Placeholder stats; `factions/cults/units/{militant,gunner,seeker,sparrow,hand_of_heaven}.md` (Upgrades per level); `factions/cults/structures/garrison.md`, `factions/cults/units/bastion.md`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0637-cults-gun-tuning.md`, `0640-gun-tuning-requirements.md`, `0641-long-barrels.md`.

## Goal, in this order (amend the commit after each step)
1. **The client builds:** `crates/game/src/command_ui/interface/commands/table.rs` (about line 413): the `match tech` needs arms for the four new techs, as the other techs' (labels; the requirement reasons come from `Reject::Requires`).
2. **The client's panel:** the Gunworks' kind `crates/game/src/kinds/cults/gunworks.rs` gets the Temple's panel template (`crates/game/src/command_ui/interface/templates/cults/temple.rs`: the keys come from the def's parts, X renamed Cancel Upgrade) and its doc changes (it has research and staff now); a client test of its keys in `crates/game/src/command_ui/interface/tests/cults.rs` (Q Gun Tuning's next level, W Long Barrels, A/S/D/F, V Eject All, X Cancel Upgrade; Q greyed "Requires a Junkyard" at level 2 without one); the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) regenerated: check that only the Gunworks' lines moved.
3. **A def test** in `crates/sim/src/defs/cults/research.rs`: the four techs (names, costs, times, requirements, Long Barrels' effect) and the four units' amounts, the Hand of Heaven's none.
4. **Sim tests** in a new `crates/sim/tests/cults_research/`, wired into `crates/sim/tests/sim_construction.rs` beside `research/main.rs` (the Temple's), per the three entries' Verification. Models: the helpers of `tests/research/main.rs` and `staffing.rs`; hits in `tests/mechanics_research/main.rs` (`hits_on`, `next_hit`, `t.grant_at(tick, P1, tech)`); a range with a spotter `mechanics_research/barrels.rs`; a Recruit in a Garrison `garrison/fire.rs` (about line 127); a unit's raised weapon `sc_sim::combat::cycling_weapon(o, sim.research())`. Cults units have 0 armour and 40 HP: good targets. The tests:
   - Recruits ordered into an own Gunworks enter it; Gun Tuning 1 queued there progresses faster with more Recruits inside and pauses with none;
   - after level 1, a Militant hits a 0-armour target for 5 (4 before), a Recruit firing from a Garrison for 5, a Gunner, a Seeker and a Sparrow by their amounts, a Hand of Heaven unchanged;
   - level 2 refused (`Reject::Requires(Junkyard)`) until a Junkyard is finished, level 3 likewise with a Grease Pit;
   - after Long Barrels, a Gunner fires at an enemy 6 grid units off (edge to edge) that another unit spots, where before it had to close to 5; 7 from inside a Garrison.
5. **The tests already there:** run `cargo test -p sc_sim --lib -- defs:: holding:: combat::`, `cargo test -p sc_sim --test sim_construction tech::`, and the ones near `crates/sim/tests/robustness.rs` line 675 and `default_order.rs` line 374 (they may count techs or Enter targets); fix what the new techs or the enterable Gunworks broke, and say what.
6. **Docs:** where `docs/architecture/` describes the Cults' research (grep `Temple` and `staffed`): the Gunworks beside the Temple. Cite design locations; never quote them.
7. **The commit:** amend it, its subject without `WIP` (`M13-G: the Gunworks' research: Gun Tuning and Long Barrels, staffed by Recruits`), its message ending as it does.

**Goldens:** a Cults game with a Gunworks now holds the Gunworks' idle queue engine, which the state hash includes, so those goldens' hashes may move with nothing else (`golden/cults.rs`' and `cults_vs_syndicate` first). **Don't re-bless any:** list each one that fails, and the Director proves the move and re-blesses it.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it; list the goldens failing);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-R2** (the Syndicate units' upgrade amounts): `crates/sim/src/defs/syndicate/units/*.rs`, `defs/syndicate/structures/laser_turret.rs`, `crates/sim/tests/syndicate_research/`, the upgrade paragraph of `docs/architecture/combat.md`.
- **M12-E**, being merged by the Director (the Guard's EMP Grenade; a disabled vehicle's Attack resumed at its release): `crates/sim/src/{grenades.rs,sim/throws.rs,sim/disabled.rs,orders/engage.rs,orders/state.rs}`, the client's panel tests, the panels' snapshot and `docs/playtest/controls.md`. Regenerate the snapshot and the playtest docs for your own changes all the same: the Director merges the generated files.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The Grease Pit** (the next phase): it stays unenterable. **The computer player:** don't teach it to research or staff the Gunworks.
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the client's changes, and what the snapshot moved;
- the tests (names), each with what it shows; the existing tests changed, and why;
- the goldens failing;
- the checks (each, green or not).
