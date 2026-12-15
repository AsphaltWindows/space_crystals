# Task M13-L: Last Resort: the Seeker's and the Sparrow's suicide charge, researched at the Grease Pit

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Phases before you spent their context reading before their first edit: this brief's map is enough to start writing.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a832d1e5e58fd5b41/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Grease Pit researches **Last Resort** (a one-off, 150 SC, 960 frames, nothing required beyond it), which gives the Seeker and the Sparrow a **suicide charge**: F on their panels, then a left-click on an object (never a location), greyed "Requires Last Resort" until researched.
- **An order, as an Attack is:** it replaces the unit's orders (Shift queues it) and sends it to its target, following it as it moves. The Seeker charges ground objects, units and buildings; the Sparrow charges air units. A valid target is one an Attack could take: seen, not hidden unless detected, not the unit itself.
- **The detonation:** the moment the unit's shape touches its target's, the unit is destroyed in an **area hit** centred on **the target's point nearest the unit** (the contact point), not on its centre: the Seeker's a Ground hit (300 damage in all over a 64 su radius), the Sparrow's an Air hit (300 over 48 su). Friendly fire as every area hit: everything of the blast's domain in the circle takes its share, whoever owns it.
- **Target lost:** if it dies, or leaves its player's vision (and isn't a remembered structure), the order ends and the unit stops, idle, without detonating.
- **Groupable:** every selected Seeker (or Sparrow) charges the clicked target.
- **Stasis and disabling:** a charger in stasis or disabled can't move, so its charge waits; a target in stasis can't be affected, so the charge waits too.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `systems/mechanics/suicide_charge.md > Rules` (the whole mechanic, 11 lines); `factions/cults/units/seeker.md > Last Resort (ability)` and `factions/cults/units/sparrow.md > Last Resort (ability)` (each with its Placeholder stats and panel line); `factions/cults/structures/grease_pit.md > Research` (`Last Resort`) and its panel line; `systems/combat.md > AoEDamage`; `systems/controls/command_behaviors.md > MovingToObject`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0645-last-resort.md`.

## The map (on master)
- **The tech:** `Tech::LastResort` after `Tech`'s last variant (`crates/sim/src/defs/research.rs`: a fieldless enum hashed by declaration index; the research table's size; the pinning test of saved names and hashes; the latest commit that added techs is the model of every place a new one goes: `git log --oneline -5 -- crates/sim/src/defs/research.rs`, then `git show --stat` of it). `LAST_RESORT` beside `LONG_BARRELS` (`crates/sim/src/defs/cults/research.rs`). The Grease Pit's list: `crates/sim/src/defs/cults/structures/grease_pit.rs`. **Its key:** the panel's research part (`research` in `crates/game/src/command_ui/interface/templates/parts.rs`) gives each first level or one-off the next of Q, W, E, R in the list's order, so Last Resort takes **E** until Blight Payload (a later phase) goes before it. `tech_label` (`crates/game/src/command_ui/interface/commands/table.rs`) matches every `Tech`: give yours a short label.
- **The order's model:** the targeted unit cast as an order, `crates/sim/src/orders/cast_on.rs` (module docs: its approach closes in edge to edge as an Attack does, `orders::engage::close_in`, following a moving target with `MoveGoal::Object`; the step after phase 5a, `Sim::step_casts` in `crates/sim/src/sim/cast_on.rs`, ends it, or drops it when its target is gone or out of sight). Order kinds: `crates/sim/src/orders/registry.rs`. Whether Last Resort is a gated on-unit ability whose cast is the detonation (its `gate`, as the Peacekeeper's and the Syndicate's gated abilities have, refused as `Reject::RequiresTech`) or an order kind of its own is yours to choose: say why in your report.
- **The blast:** `crates/sim/src/combat/area.rs` (`Blast`, `strike`, `hits_domain`: the one path of every area attack, friendly fire included); a mine's blast is the model of one no weapon fires (`crates/sim/src/combat/mines.rs`, phase 5e). **The contact point:** `Shape::gap` (`crates/sim/src/shape.rs`) measures edge to edge; no helper gives a shape's point nearest another: add one there, with a unit test.
- **The units:** `crates/sim/src/defs/cults/units/{seeker,sparrow}.rs`; their panels: find where the client builds them (`grep -rn -E 'Seeker|Sparrow' crates/game/src/command_ui | grep -v tests`); the client's targeted casts: `crates/game/src/command_ui/{resolution,orders,feedback}.rs`, `templates/parts.rs`. A sim event you add needs its row in `crates/game/src/viewer_events/tests/table.rs` and its handling beside its kin's.
- **Risks:** a ground unit's approach may stop short of its target's shape (arrival, collision with a building's footprint), so "touching" needs a tolerance you choose and name; the Sparrow is an aircraft (its turning and speed: `grep -rn Sparrow crates/sim/src/defs/cults/units/sparrow.rs`), so its chase of a moving air unit must close in, not circle.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The tech** (its doc comment naming its design location), the Grease Pit's list, `tech_label`.
2. **The charge:** the order or ability, its gate, its targets by domain, the approach and following, the detonation at the contact point (the unit destroyed, its blast by `combat::area`), the ending without a blast, stasis and disabling.
3. **Sim tests** (a program beside the Cults' research tests: `grep -rln LongBarrels crates/sim/tests`), per the Verification: without the research the order is refused; after it, three Seekers charging an enemy building each explode on touching its wall, each blast centred on the wall point it touched, an own unit next to the wall damaged too; a Sparrow chasing an enemy aircraft explodes on contact, damaging air units only (a ground unit below untouched); the target killed first: the chargers stop, idle, alive; the target leaving vision likewise; a Seeker can't take an air target nor a Sparrow a ground one; Shift queues a charge after a move.
4. **The client:** F on the Seeker's and the Sparrow's panels (greyed "Requires Last Resort" until researched), then a left-click on a valid object; the Grease Pit's new key; their tests beside the Cults' panel tests (`crates/game/src/command_ui/interface/tests/cults.rs`). Regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); check with `git diff --stat` and a grep of the diff that only these panels' lines moved.
5. **Goldens:** none may move (no computer player researches Last Resort); if one does, find why and report it.
6. **Docs:** `docs/architecture/` where orders, targeted casts and area hits are described (`grep -rln -E 'CastOn|combat::area|AoEDamage' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M14-E1b**, finishing the Colonists' Power Cells, Wideband Sensors and Stasis Shield's gate. It adds **`OnUnitDef::gate: Option<Tech>`** (`crates/sim/src/defs/spells.rs`; `gate: None` on every other `OnUnitDef`), checked in `may_cast_on` (`crates/sim/src/sim/cast_on.rs`: the press, the queueing and a queued cast's turn, refused as `Reject::RequiresTech`), and the client greys such a button with its reason. **If you make Last Resort a gated on-unit ability, use that gate, never one of your own.** Until it reaches master, write the rest; the Director messages you when it lands. Then `git rebase master` (non-interactive; on a conflict keep both sides' changes, then `GIT_EDITOR=true git rebase --continue`), rebuild, and add the gate. If you make it an order kind of its own, refuse it the same way (`Reject::RequiresTech`).
- The panels' snapshot and `docs/playtest/controls.md` merge when each phase regenerates its own lines: regenerate yours after that rebase, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M13-L: Last Resort: the Seeker's and the Sparrow's suicide charge`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other research** (Blight Payload, the Temple's and the Scrap Hangar's one-offs), **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the charge: order or ability (and why), the contact rule and its tolerance, what it reuses;
- the tests (names), each with what it shows; the client's;
- anything found (a gap in the design, with its location);
- the checks (each, green or not).
