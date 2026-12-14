# Task M12-R1: the Syndicate's research: Tunnel-tier prerequisites, five lines, nine one-offs, five research buildings

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Phases that read before they build run out of context.** Start your first build at once; read only the lines each edit needs, from the map below; let the compiler find the rest. Commit after each step.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adef2728c5cd76dbd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The GDO and the Cults research; the Syndicate doesn't yet. The design now gives it research at five of its expansions, and a rule of its own for level lines: level 2 needs a Tier 2+ Tunnel, level 3 a Tier 3 Tunnel, owned anywhere, a Tunnel still upgrading counting at the tier it has. This phase builds the research itself: the technologies, their costs and requirements, the buildings that research them, their panels. What each technology changes comes in later phases: **no effects in this one**, so researching changes no unit yet.

## The design (cite locations, never quote)
- `factions/syndicate/overview.md > Research` (the Tunnel-tier rule);
- `factions/syndicate/structures/optics_lab.md > Research` (Laser Weapons, Refract, High-Density Batteries, Precision Collimators; `> Level requirements`, `> Costs`, `> Panel`);
- `factions/syndicate/structures/chemical_plant.md > Research` (Explosive Weapons, Pressurized Tanks, Concussive Charges);
- `factions/syndicate/structures/forge.md > Research` (Combat Suits, Armored Chassis, Hardened Fuselages);
- `factions/syndicate/structures/null_chamber.md > Research` (Premonition, Urgency);
- `factions/syndicate/structures/orbital_command.md > Research` (Reserve Boosters, Wide-Field Optics);
- `core/tech_and_research.md > Research > Shared Rules`, `> Tech Prerequisites > Research Prerequisites`, `> Counting Rule`.

The design root is `/home/iv/dev/space_crystals/artifacts/designer/design/`. Each building's `> Level requirements`, `> Costs` and `> Panel` tables are the spec for its numbers and keys; read them, they are short.

## The map (line numbers on master, approximate)
- **Techs and lines:** `crates/sim/src/defs/research.rs`: `pub enum Tech` (line 22), `Tech::ALL` (line 57, `[Tech; 29]`), `Techs = Table<Tech, TechDef, 29>` (line 118), `TECHS` (line 121, by faction module), `pub enum ResearchLine` (line 178) and its `ALL`, `TechDef` (line 249: `requires`, `requires_structures`, `effects`). **New variants go at the end of each enum**: the state hash hashes a fieldless enum by its declaration index. The pinning test of each tech's index and JSON name: grep `fn ` in `crates/sim/src/defs/tests/research.rs` and the `research.rs` tests.
- **Models to copy:** `defs/gdo/research.rs` (the `level(name, line, level, price, requires, structure)` builder, line 16-35), `defs/gdo/labs_research.rs` (`one_off`, and its def test asserting the table), `defs/gdo/structures/propulsion_labs.rs` line 42 (`research: Some(ResearchDef { techs, queue: 5 })`). Put the Syndicate's in a new `defs/syndicate/research.rs`.
- **The gate:** `crates/sim/src/sim/producers/research.rs` line 92-105: `Reject::RequiresTech(previous)`, then `self.check_requires(player, def.requires_structures…)`. Add the tier check beside them. `Reject` is in `crates/sim/src/sim/gate/reject.rs`.
- **The tier:** `crate::tunnel` (`tunnel.rs`): `TunnelState::tier` is the tier a Tunnel has finished (an upgrade sets it at its completion, `set_tier`); `reserved_tier` is the target during an upgrade and must not count. `crate::tech::counts(object, player)` is the counting rule (the player's, in operation: a site doesn't count).
- **The labs:** `crates/sim/src/defs/syndicate/structures/{optics_lab,chemical_plant,forge,null_chamber,orbital_command}.rs` (no research yet).
- **The client:** the greyed reason's text, `crates/game/src/command_ui/feedback.rs` line 468 (`Reject::Requires(kind) => requires_text(kind)`; write "Requires a Tier 2 Tunnel"). Panels: copy `crates/game/src/command_ui/interface/templates/gdo/propulsion_labs.rs` (X: Cancel Upgrade) into `templates/syndicate/` for each lab, add them to `templates/syndicate.rs`, and point each lab's `crates/game/src/kinds/syndicate/<lab>.rs` at its template (as `kinds/gdo/propulsion_labs.rs` does). Check that the panel's keys come out as each `> Panel` gives them (the techs' order in `ResearchDef::techs` sets them, as for the GDO).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The tier prerequisite:** a `TechDef` field for the Tunnel tier its player must own (0 for none, every existing tech 0), checked when queued only, refused with a new `Reject` variant carrying the tier; the client's text. Losing the Tunnel later cancels nothing (as the other prerequisites: `crate::tech`'s module docs).
2. **The technologies:** the five lines (three levels each) and the nine one-offs, with each table's costs, Supplies, frames and requirements (level 2: the previous level and Tier 2; level 3: the previous level and Tier 3; each one-off its buildings, Premonition a Tier 3 Tunnel). No `effects`, no unit amounts.
3. **The five labs research them,** queue 5, in their panels' key order.
4. **The client's five panels,** then regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and `docs/playtest/controls.md` (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); keep what they write.
5. **Tests** in a new `crates/sim/tests/syndicate_research/` module of the `sim_syndicate` test program (model: `crates/sim/tests/labs_research/`): each lab queues each of its techs, paid, and a cancel refunds in full; Laser Weapons 2 is refused with the new reject while only Tier 1 Tunnels stand, still refused while a Tunnel upgrades to Tier 2, queueable once it finishes; level 3 needs a finished Tier 3 Tunnel; an armour line likewise; each one-off refused (`Reject::Requires`) without each building it needs and queueable with them; Premonition refused without a Tier 3 Tunnel; Urgency, Reserve Boosters and Wide-Field Optics need nothing beyond their lab; losing the Tier 2 Tunnel after queueing level 2 cancels nothing.
6. **Docs:** `docs/architecture/production.md`'s research paragraphs (grep `Propulsion Labs` there): the Syndicate's buildings and the tier prerequisite. Cite design locations; never quote them.

## Checks, once each at the end
- `cargo test -p sc_sim --test sim_syndicate syndicate_research::`;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M12-D** (the Disabled state made its own mechanic): `crates/sim/src/disable.rs`, `disable/`, a new `disabled` module, `sim/disable.rs`, `sim/cast_on.rs`, the `disabled` field of `object.rs` and its readers (`acts.rs`, `movement/`, `combat/step.rs`, `relay.rs`, `vehicle_deploy.rs`, `sim/holding/`, `sim/network/`), `testing/invariants/disables.rs`, and the client where it reads `disabled`. It may add a `Reject` variant too: if you both do, the Director merges them. Keep out of its files.

## Commit
One commit, `M12-R1: the Syndicate's research: Tunnel-tier prerequisites, five lines, nine one-offs, five research buildings`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Effects:** no `Effect`, no `WeaponUpgrade` or `ArmorUpgrade` on any unit (later phases).
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** none may move (no computer player researches, and research changes nothing yet).
- **The soak** (`crates/sim/tests/pairings/`) and **the computer players** (`crates/ai/`).
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the tier prerequisite (field, reject, text) and where the gate checks it;
- the techs and labs, and the panels' keys as they came out;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
