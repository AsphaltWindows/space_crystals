# Task M12-R1b: the Syndicate's research: its tests, its docs, its checks (finishing M12-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at that commit's code), and build, in the background:
`git cherry-pick 3a820f8b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a534dc8b0a640c7ff/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The earlier phase (M12-R1, its commit `3a820f8b`, now yours) gave the Syndicate its research, and all of it builds and passes its unit tests:
- a Tunnel-tier prerequisite: `TechDef::requires_tunnel_tier` (0 for none), `Sim::owns_tunnel_tier(player, tier)` in `crates/sim/src/tech.rs` (a Tunnel counting at the tier it has finished), `Reject::RequiresTunnelTier(u8)`, checked by `plan_research` in `crates/sim/src/sim/producers/research.rs`, worded "Requires a Tier 2 Tunnel" by the client;
- 24 technologies in `crates/sim/src/defs/syndicate/research.rs`: five lines of three levels (Laser Weapons, Explosive Weapons, Combat Suits, Armored Chassis, Hardened Fuselages) and nine one-offs, with no effects yet;
- research (queue 5) at the Optics Lab, the Chemical Plant, the Forge, the Null Chamber and the Orbital Command, and their panels.

It ran out of context before its sim tests: `crates/sim/tests/syndicate_research/main.rs` holds the helpers (`game(kinds, tier)`, `everything`, `of_kind`, `research`, `validate`, `next`, `grant`, `set_tier`, `tier`, `upgrade_t2(check_during)`, `bank`, `completed`) and, in its module docs, the plan of the three test files. It was never compiled.

## The design (cite locations, never quote)
`factions/syndicate/overview.md > Research`; each building's `> Research` (`> Level requirements`, `> Costs`) in `factions/syndicate/structures/{optics_lab,chemical_plant,forge,null_chamber,orbital_command}.md`; `core/tech_and_research.md > Research > Shared Rules`, `> Tech Prerequisites > Research Prerequisites`, `> Counting Rule`. The design root is `/home/iv/dev/space_crystals/artifacts/designer/design/`.

## Goal, in this order (amend the commit after each step)
1. **Wire the module:** `#[path = "syndicate_research/main.rs"] mod syndicate_research;` in `crates/sim/tests/sim_syndicate.rs`, beside its other modules; make `main.rs` compile.
2. **`queue.rs`:** each of the five buildings queues each of its technologies, paid (Space Crystals and Supplies as its building's `> Costs`), and a cancel refunds it in full.
3. **`tiers.rs`:** Laser Weapons 2 refused with `Reject::RequiresTunnelTier(2)` while only Tier 1 Tunnels stand, still refused while a Tunnel upgrades to Tier 2, queueable once it finishes, and with a Tier 3 Tunnel; level 3 needs a finished Tier 3 Tunnel; an armour line likewise (Combat Suits); Premonition refused without a Tier 3 Tunnel; losing the Tier 2 Tunnel after level 2 is queued cancels nothing (the research completes).
4. **`one_offs.rs`:** each one-off refused (`Reject::Requires(kind)`) without each building it needs and queueable with them (Refract and High-Density Batteries: a Vehicle Assembly; Precision Collimators: an Aerospace Assembly and an Orbital Command; Pressurized Tanks: a Vehicle Assembly and a Vault; Concussive Charges: a Vault); Urgency, Reserve Boosters and Wide-Field Optics need nothing beyond their building.
5. **Docs:** `docs/architecture/production.md`'s research paragraphs (grep `Propulsion Labs` there): the Syndicate's five buildings and the Tunnel-tier prerequisite. Cite design locations; never quote them.
6. **The commit:** amend it, its subject without `WIP` (`M12-R1: the Syndicate's research: Tunnel-tier prerequisites, five lines, nine one-offs, five research buildings`), its message ending as it does.

A test that fails because the code is wrong (not the test): report it with what you saw; fix the code only if the fix is small and plainly what the design says.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_syndicate syndicate_research::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
The Director is merging **M12-D** (the Disabled state: `crates/sim/src/disable*`, `disabled*`, `sim/disable*`, the readers of `Object::disabled`, `docs/architecture/combat.md`, `movement-and-collision.md`). Keep out of its files.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Effects:** no `Effect`, no `WeaponUpgrade` or `ArmorUpgrade` on any unit (later phases).
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the tests (names), each with what it shows;
- anything found (a code fault, with the test that shows it);
- the docs;
- the checks (each, green or not).
