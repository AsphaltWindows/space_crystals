# Task M13-B2: the Blight Payload in the client: R Payload, the patch's look, the poisoned mark

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; let the compiler and the tests tell you what is wrong; read only the design sections named below; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0e951abfeca5345f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The sim side of the Cults' **Blight Payload** is done and tested: the Hand of Heaven toggles its next missile's payload between Smite and Blight (a one-off researched at the Grease Pit); a Blight missile does no blast damage and lays a **patch** of Blight over its circle (96 su), which ground units pick up by walking over it (the ground they pick up is **cleaned**), and a poisoned object loses HP while its **timer** runs. The client shows none of it yet.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight` and its ObjectInterfaceState line (grep `R: Payload`); `systems/mechanics/blight.md > The patch` and `> Poisoned` (their "Shown" lines); `systems/mechanics/energy_and_effects.md > Ground fields`.

## The map
- **The sim's side** (`sc_sim`): the toggle `Ability::Payload { blight: bool }` (a switch that keeps orders, not queueable; refused with `Reject::RequiresTech(Tech::BlightPayload)` before the research); a unit's payload `Object::payload`; the patches `Sim::blights()` (`sc_sim::blight::Blights`, each `Patch` a set of 8 su world-aligned cells, the cleaned ones gone); a poisoned object's timer `Object::blight` (`sc_sim::blight::Poisoned`).
- **R Payload** (`crates/game/src/command_ui/`): a toggle on R as the Peacekeeper's Riot Shield is (`grep -rn RiotShield crates/game/src/command_ui | head`: its part in `interface/templates/parts.rs`, its group rule: a press flips every selected Hand of Heaven to the payload the active group's first unit wasn't using). The button shows the current payload; greyed "Requires Blight Payload" until researched (the reason from the sim's refusal, as other tech-gated buttons: `interface/conditions/probes.rs`).
- **The patch's look:** `crates/game/src/patches_view.rs` draws the Syndicate's sludge trail, a ground field, in the ground decals layer, shown to the local player over the tiles Visible to them (`crate::fog::Sight::shows_field`): model the Blight patches on it, a new view module beside it, drawing each live patch's uncleaned cells (so a walked strip shows as cleaned). Its colour and outline: yours, marked **Placeholder (not in the design: the patch's look)**.
- **The poisoned mark:** `crates/game/src/combat_effects/buffs.rs` draws the buffs' marks beside a unit's HP bar, seen by every player who sees the unit: add a blight mark for a poisoned object (`Object::blight` set), buildings included, as the design's Poisoned section shows it. Its owner also sees the timer: where (a short bar under the mark, or the selected unit's info panel), yours, marked Placeholder.
- **The landing** sends no event: the patch appearing is the landing's look. Don't add one.

## Goal, in this order (commit after the first passing step, amend after each)
1. **R Payload**: the button, its label per payload, its greying, the group flip; client tests beside the Riot Shield's (greyed before the research and ready after; a press on two Hand of Heaven with different payloads flips both to the one the first wasn't using; the label follows the payload).
2. **The patch's look**: the view, with a unit test as `patches_view/tests.rs` has (cells drawn for a patch; a cleaned cell not drawn; a patch over a tile the player doesn't see not drawn).
3. **The poisoned mark** and the owner's timer, with a test beside the buffs' marks' tests.
4. **Generated files:** regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); check with `git diff --stat` and a grep of the diff that only the Hand of Heaven's lines and the new placeholder marks moved. Never edit them by hand.
5. **Docs:** `docs/architecture/` where the client's views, the ground fields and the buffs' marks are described (`grep -rln -E 'patches_view|combat_effects::buffs|ground decals' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M14-E4a**, the Colonists' Drone mining and two research effects in the sim (`crates/sim/src/economy/gathering.rs`, `crates/sim/src/defs/`, `crates/sim/tests/colonists_research/`); none of your files. If you both touch a docs file, keep to your own paragraphs.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M13-B2: the Blight Payload in the client: R Payload, the patch, the poisoned mark`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (done and tested: change it only if a client test shows a fault, and say so), **sounds**, **the computer player**, **other units' panels**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: R Payload (the button, its label, the flip); the patch's look and who sees it; the mark and the timer; the tests (names); the generated files (what moved); the docs; the checks (each, green or not).
