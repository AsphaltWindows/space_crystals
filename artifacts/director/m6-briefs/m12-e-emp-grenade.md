# Task M12-E: the Guard's EMP Grenade, on the Sonic Grenade's machinery made one thrown-grenade mechanic; both grenades need a finished Vault

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Phases that read before they build run out of context.** Start your first build at once; read only the lines each edit needs, from the map below; let the compiler find the rest. Commit after each step.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0b23dd6ab4594070/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Grenadier throws a Sonic Grenade (`crate::sonic_grenade`, M11): it carries one, the throw spends it, a Vault rearms it in the Tunnel Network, and its burst slows every infantry unit in its circle. The Guard now gets an **EMP Grenade** delivered the same way, whose burst **disables every ground vehicle** in its circle for a fixed time, whoever owns it, with no tether and no damage. The previous phase (M12-D) made Disabled a state any source can apply: its entry point for a timed source with no caster is `Sim::disable_for` (`crates/sim/src/sim/disabled.rs`; `crate::disabled::can_be` says which units can be disabled; a vehicle already disabled keeps the later end). And both grenades now need a **finished Vault**, checked continuously: with none, the button is greyed "Requires a Vault", even for a unit carrying its grenade.

## The design (cite locations, never quote)
- `factions/syndicate/units/guard.md > EMP Grenade (ability)` and its placeholders (radius 64 su, disabled 64 frames, projectile 8 su/frame, Vault rearm 80 frames, R, its Range) and `> ObjectInterfaceState`;
- `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)` (its Tech gate now the Vault);
- `factions/syndicate/structures/vault.md` (rearming both);
- `systems/mechanics/disabled.md` (who can be disabled; overlap);
- the change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0613-emp-grenade.md`, `0624-grenades-gated-by-vault.md`.

The design root is `/home/iv/dev/space_crystals/artifacts/designer/design/`.

## The map (line numbers on master, approximate)
- **The Sonic Grenade:** `crates/sim/src/sonic_grenade.rs` (its module docs list every piece: the charge `Object::grenade_thrown`, the rearm `rearms`/`rearm` and the Vault's queue in `network::services` with `Service::grenade`, the throw `orders::throw_grenade` and `Sim::step_throws`, the projectile `combat::Projectile::thrown`, the burst `burst` in phase 5e). The gate: `crates/sim/src/sim/throws.rs` (`check_throw`; line 38 the ability's `gate`, today a tech; line 53 `Reject::NoSonicGrenade`; line 89 the projectile, the Sonic named). The ability: `AreaAbility` in `crates/sim/src/defs/cults/abilities.rs` (line 41 the enum, line 71 its rules `factions.syndicate.sonic_grenade`), `AbilityArea::Thrown`. The Grenadier: `crates/sim/src/defs/syndicate/units/grenadier.rs` line 63 (`spells`). The Guard: `defs/syndicate/units/guard.rs`. `Reject::NoSonicGrenade`: `sim/gate/reject.rs` line 381 and 512.
- **The client** (only as far as it must follow): the R key `crates/game/src/command_ui/interface/templates/parts.rs` line 129, its label `command_ui/interface/commands/table.rs` line 337, the refusal's text `command_ui/feedback.rs` line 253 and 504, the burst's flash `combat_effects/casts.rs` (a thrown cast's colour), the slow's mark `combat_effects/buffs.rs` line 110.

## Goal, in this order (commit after the first passing step, amend after each)
1. **One thrown-grenade mechanic** (rename the module to fit, say `crate::grenades`): the charge, the throw, the Vault's rearm and the burst serve every thrown ability by its def's data (its radius, its projectile speed, its rearm time, its effect), the Sonic Grenade behaving exactly as before (its tests unchanged but for names).
2. **The EMP Grenade:** a new `AreaAbility` (at the enum's end: it is hashed by its index), the Guard's R, carried from creation, thrown at a spot within its Range, rearmed at a Vault in 80 frames; its burst disables, through `Sim::disable_for`, every unit `disabled::can_be` allows in its circle (hidden ones too, any owner, its thrower's side included) for 64 frames, and does nothing else. Remove `disable_for`'s `expect(dead_code)`.
3. **The Vault gate,** for both grenades: refused while the player owns no Vault in operation (`crate::tech`'s counting rule), whatever the unit carries, with a reject the client words "Requires a Vault"; a grenade already in flight still bursts; new Grenadiers and Guards still start carrying. Each grenade's own "no grenade" refusal stays its own, worded by the client ("No sonic grenade", "No EMP grenade").
4. **Tests** in `crates/sim/tests/` beside the Sonic Grenade's (grep `mod sonic_grenade`): a Guard's throw at an enemy tank group 3 grid units off stops every ground vehicle within 1 grid unit for 64 frames, turret held, a deploy under way paused, then released; its own vehicles in the circle too; infantry and aircraft untouched; a vehicle already disabled keeps the later end; R refused after the throw and rearmed after 80 frames inside with a Vault; without a Vault both grenades are refused, carried or not, then allowed once one finishes, then refused again once every Vault is lost.
5. **Goldens:** the Vault gate may change `syndicate_grenade` (and any golden throwing before a Vault stands): re-bless only a golden whose throws the gate now refuses, after checking that this is why; report each with its reason. Any other moving golden is a fault: find why.
6. **Docs:** `docs/architecture/combat.md` (grep `Sonic Grenade`) and `object-model-holding.md` (the Vault's rearm). Cite design locations; never quote them.

## Checks, once each at the end
- the grenades' tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M12-R1b** (finishing the Syndicate's research): `crates/sim/src/defs/research.rs`, `defs/syndicate/research.rs`, the five research buildings' defs (`defs/syndicate/structures/{optics_lab,chemical_plant,forge,null_chamber,orbital_command}.rs`), `sim/producers/research.rs`, `tech.rs`, a `Reject::RequiresTunnelTier` in `sim/gate/reject.rs`, the client's `command_ui/feedback.rs`, `command_ui/interface/commands/table.rs`, `templates/syndicate/`, `kinds/syndicate/`, the generated panels' snapshot and `docs/playtest/controls.md`, `crates/sim/tests/syndicate_research/` and `docs/architecture/production.md`. Where you both touch a file (`reject.rs`, `feedback.rs`, `table.rs`), keep your edits to your own lines: the Director merges them.

**Four tests fail on master** because the design renamed two Cults buildings, which a later phase renames in the code: `defs::cults::tests::the_construct_menus_follow_the_design`, `defs::cults::tests::the_cults_kinds_are_every_designed_one`, `design_citations::every_cited_design_path_exists`, `design_citations::copies::comments_quote_no_design_after_a_citation`. Don't fix them or touch the Cults' buildings; list them in your report as failing for that reason. Any other failure is yours.

## Commit
One commit, `M12-E: the Guard's EMP Grenade; one thrown-grenade mechanic; both grenades need a finished Vault`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Concussive Charges** (the grenades' larger radius) is a later phase: read each grenade's radius in one place, so that phase can add to it.
- **The client** beyond what the sim's changes make it change (keys, labels and texts above): the EMP's look, the disabled look and the red throw indicator are a later client phase.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the mechanic (module, what each grenade's data gives it), the EMP's burst, the Vault gate and its rejects;
- the tests (names), each with what it shows;
- any golden re-blessed, and why;
- anything found;
- the checks (each, green or not).
