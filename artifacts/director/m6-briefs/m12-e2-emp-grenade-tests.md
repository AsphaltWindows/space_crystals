# Task M12-E2: the EMP Grenade and the Vault gate: the tests, the goldens, the docs, the checks (finishing M12-E)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at that commit's code), and build, in the background:
`git cherry-pick b1798fd4 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3836b36875af50b3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The earlier phase (M12-E, commit `b1798fd4`, now yours) built the Guard's EMP Grenade and wrote its code; it ran out of context before any test ran:
- **One thrown-grenade mechanic**, `crates/sim/src/grenades.rs` (was `sonic_grenade.rs`): `thrown(o)`, `carries`, `throws`, `spent(ability)` (`Reject::NoSonicGrenade` / `Reject::NoEmpGrenade`), `rearms`, `rearm` (the def's rearm time), `burst(store, tick, objects, disabling, events)`; an EMP's disabling is applied after phase 5e's dead are removed (`phase.rs`), by `Sim::disable_round` in `crates/sim/src/sim/throws.rs` (`disabled::can_be` and `buffs::in_circle`, then `Sim::disable_for`).
- **Def data:** `AbilityDef::requires: Option<ObjectKind>` and `AbilityDef::projectile_speed`; `AreaAbility::EmpGrenade` (last in `ALL`), `BuffEffect::Disable`, `Affects::Vehicles`; `EMP_GRENADE` in `crates/sim/src/defs/syndicate/units/guard.rs` (the Guard's `spells`, its def test `the_emp_grenade_follows_the_design`); `SyndicateRules::emp_grenade` in `defs/syndicate.rs`. Both grenades have `requires: Some(Vault)`.
- **The gate**, `sim/throws.rs` (`can_throw`, `check_throw`, `Option<AreaAbility>`: None for a `ThrowGrenade` order, each unit throwing its own grenade): LacksAbility, then `Reject::Requires(Vault)` (`check_requires`), then RequiresTech, InStasis, then `spent`; `step_throws` checks again at the throw and drops one the gate refuses.
- **The client:** the EMP on R (`templates/parts.rs`), its label (`commands/table.rs`), `NO_EMP_GRENADE_TEXT` (`feedback.rs`), no mark yet (`combat_effects/buffs.rs`). The soak's tally of casts counts 7 abilities.

## The design (cite locations, never quote)
`factions/syndicate/units/guard.md > EMP Grenade (ability)` and its placeholders; `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)` (its gate the Vault); `factions/syndicate/structures/vault.md`; `systems/mechanics/disabled.md`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0613-emp-grenade.md`, `0624-grenades-gated-by-vault.md`. Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`.

## Goal, in this order (amend the commit after each step)
1. **The existing tests get their Vault** (the Sonic Grenade now needs one; nothing else about it changed):
   - `crates/sim/tests/sonic_grenade/main.rs` `game()`: spawn a Vault of player 1's after the units (`t.debug_at(1, DebugCommand::Spawn { kind: Vault, .. })`, a free tile), so the units' ids don't shift;
   - `sonic_grenade/vault.rs` `inside(false, ..)`: spawn the Vault anyway and remove it at tick 3 (`DebugCommand::Remove`);
   - `crates/sim/tests/rules/sonic_grenade.rs` (the gate's test), the client's `crates/game/src/command_ui/interface/tests/syndicate.rs` (about line 508) and `crates/game/tests/commands/queued_casts.rs`;
   - check that `crates/sim/tests/golden/grenade.rs` and the soak's `crates/sim/tests/pairings/soak/grenades.rs` have a Vault standing before their first throw.
2. **The EMP's tests** in a new `crates/sim/tests/emp_grenade/main.rs`, wired into `crates/sim/tests/sim_syndicate.rs` beside `mod sonic_grenade` (model: `sonic_grenade/`; for the turret and the deploy, `sc_sim::combat::turret::turret_facing`, `sc_sim::vehicle_deploy::under_way` and an Artillery Rig's deploy, as `crates/sim/src/disable/tests/paused.rs` line 98 does): a Guard's throw at an enemy tank group 3 grid units off stops every ground vehicle within 1 grid unit for 64 frames, turret held, a deploy under way paused, then released; its own side's vehicles in the circle too; infantry and aircraft untouched; a vehicle already disabled keeps the later end; R refused (`NoEmpGrenade`) after the throw, rearmed after 80 frames inside the network with a Vault; without a finished Vault both grenades are refused (`Requires(Vault)`), carried or not, then allowed once one finishes, then refused again once every Vault is lost; a grenade in flight when the last Vault is lost still bursts.
3. **Goldens:** a golden may move only where the Vault gate now refuses a throw it made: check `syndicate_grenade` first. Re-bless (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`) only a golden whose move you have traced to that, and report each with its reason. Any other moving golden is a fault: report it, don't re-bless it.
4. **Docs:** `docs/architecture/combat.md` and `object-model-holding.md` (grep `sonic_grenade` and `Sonic Grenade` in `docs/`): one thrown-grenade mechanic, the EMP, the Vault gate. Cite design locations; never quote them.
5. **The commit:** amend it, its subject without `WIP` (`M12-E: the Guard's EMP Grenade; one thrown-grenade mechanic; both grenades need a finished Vault`), its message ending as it does.

A test that fails because the code is wrong: fix the code if the fix is small and plainly what the design says, and report it.

**Four tests fail on master** because the design renamed two Cults buildings, which a later phase renames in the code: `defs::cults::tests::the_construct_menus_follow_the_design`, `defs::cults::tests::the_cults_kinds_are_every_designed_one`, `design_citations::every_cited_design_path_exists`, `design_citations::copies::comments_quote_no_design_after_a_citation`. Don't fix them or touch the Cults' buildings; list them in your report as failing for that reason.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_syndicate -- sonic_grenade emp_grenade`, and the rules' and the client's grenade tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
The Director is merging **M12-R1** (the Syndicate's research: `defs/research.rs`, `defs/syndicate/research.rs`, the research buildings' defs, `sim/producers/research.rs`, `tech.rs`, `Reject::RequiresTunnelTier`, the client's `feedback.rs`, `commands/table.rs`, `templates/syndicate/`, `kinds/syndicate/`, eight Syndicate goldens re-blessed for the research buildings' new production state). Keep out of its files beyond your own lines.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Concussive Charges** (a later phase), the EMP's look, the disabled look, the red throw indicator (a later client phase).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the tests (names), each with what it shows; the existing tests changed;
- any golden re-blessed, and why;
- anything found (a code fault, with the test that shows it, and its fix);
- the checks (each, green or not).
