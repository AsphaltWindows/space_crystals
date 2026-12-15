# Task M12-C2: Refract in the client: its key on the Shadebringer and the Phantom, its reasons, its looks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; let the compiler and the tests tell you what is wrong; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a436887304d3a8aae/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The sim's Refract is done and tested (`crates/sim/src/refract.rs`; `crates/sim/tests/refract/`): an instant self-cast on a cooldown, gated by the Refract research, that makes the unit invisible for a short time (`OnSelfEffect::Refract` through `Ability::CastSelf`; refused in stasis, disabled, without the research, and for the aircraft while descending or rising at the air doors, `Reject::AtAirDoor`). In the client, nothing shows it: no key on any panel (its label exists, `commands/table.rs`), and a refracting enemy isn't shown as a refraction.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `systems/mechanics/refract.md > Rules` (the owner's outline; the cast's shimmer, then the refraction); `systems/mechanics/stealth_and_detection.md` (an invisible unit shows to enemies as a refraction); the ObjectInterfaceState lines of `factions/syndicate/units/shadebringer.md` and `phantom.md` (D: Refract, instant); `core/tech_and_research.md > Research buttons` (a tech-gated key greyed with its reason).

## The map
- **The key:** `crates/game/src/command_ui/interface/templates/parts.rs`, `casts_self` (today it places only `OnSelfEffect::Stasis`, the Psion's Preservation in D): add Refract in D for the units whose def carries it (the Shadebringer, the Phantom; the Assault Bike and the Specter **not yet**: their D is Attack Ground's, a question to the Designer is open: leave them as they are). The press issues the sim's self-cast at once, as Preservation's does.
- **Its reasons:** greyed by the sim's refusal (`interface/conditions/probes.rs`: `InStasis`, `Disabled` are handled; `RequiresTech(Refract)` gives `Requires Refract`; `AtAirDoor` has no text yet: add one in the reasons' table, `command_ui/feedback.rs`, its wording a **Placeholder (not in the design: ...)**).
- **The looks:** `crates/game/src/fog/sight.rs`, `Sight::refracts` (today only for `always_invisible` defs): an enemy's refracting unit (`sc_sim::refract::holds`) that the player doesn't see is shown as a refraction too, by the same rule. The owner's look (`crates/game/src/object_render.rs`, where an `always_invisible` unit is drawn to its owner): a refracting unit drawn outlined to its owner. The cast's shimmer: `crates/game/src/combat_effects/shimmers.rs` (find what it draws today and whether the `Refracted` event, `viewer_events.rs`, reaches it), seen by everyone who sees the unit.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The key and its reasons**, with client tests in a new module `command_ui/interface/tests/refract.rs` (registered in `tests.rs`): D on the Shadebringer and the Phantom; greyed `Requires Refract` before the research and ready after; greyed in stasis and disabled; the Phantom's greyed at the air doors with its reason; a press casting at once for every selected unit that can (as the sim's `two_selected_bikes_each_refract` shows for the sim).
2. **The looks**, with tests beside the refraction's (`object_render/burrowed_tests.rs`, `only_an_enemys_undetected_invisible_unit_refracts`): a refracting enemy refracts to a player with vision and no detection; its owner sees it outlined; a detector's owner sees it as it is; the shimmer at the cast.
3. **Generated files:** `SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot` and `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`; only the Shadebringer's and the Phantom's D lines, their offers, the controls' rows and the new placeholder marks may move. Never edit them by hand.
4. **Docs:** `docs/architecture/` where the panels' self-casts, the refraction and the shimmers are described (`grep -rln -E 'refracts|casts_self|shimmer' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-C1**, finishing: the Syndicate labs' reasons and the Guard's grey (`command_ui/interface/tests/syndicate.rs`), the grenade throw's indicator (`command_ui/orders.rs`, `command_ui/indicators/tests.rs`); it regenerates the placeholders list. None of your files; if both of you move the placeholders list, the Director merges it.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M12-C2: Refract in the client: the Shadebringer's and the Phantom's key, its reasons, its looks`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Assault Bike's and the Specter's key** (a question is open), **the sim** (done and tested: change it only if a client test shows a fault, and say so), **the disabled look and its timer**, **sounds**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the key (where, its press); its reasons (each, tested); the looks (the enemy's, the owner's, the shimmer; tested); the generated files (what moved); the docs; the checks (each, green or not).
