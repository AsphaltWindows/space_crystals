# Task M13-B1: the Blight Payload, the sim: the Hand of Heaven's toggle, blight patches, pickup and poisoning

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Phases before you spent their context reading before their first edit: this brief's map is enough to start writing.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aee642a624759b101/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Grease Pit researches **Blight Payload** (a one-off, 150 SC, 960 frames, nothing required beyond it). It lets the Hand of Heaven toggle between two missile payloads, **Smite** (today's missile, which every Hand of Heaven starts with) and **Blight**:
- **The toggle** is instant and not an order: orders are kept and it isn't queueable. The gate refuses it until the research completes. It sets the payload of the **next missile launched**: a missile takes its payload at its launch, so one in flight keeps its own, and a press during Aiming changes the missile about to go.
- **A Blight missile** does no blast damage: where it lands it lays a **blight patch** over its circle (the missile's AoERadius, 96 su), with one lifetime X (12 s) from its landing. Patches may overlap, each with its own lifetime.
- **Pickup by whole shape:** at the landing, every object the patch takes that is inside it picks up the patch under its whole shape (a unit's Silhouette, a building's footprint) at once. Afterwards a ground unit moving over the patch picks up whatever its shape newly covers. Picked-up ground is **cleaned**. Amount: one tile's area (64 x 64 su) gives the patch's **remaining lifetime** of blight time, less area proportionally less.
- **Who:** every ground unit and building, any owner's; never aircraft; nothing underground; nothing inside a carrier, a building or the Tunnel Network; nothing in stasis.
- **Poisoned:** one **blight timer** per object, and every pickup adds to it. While it runs, the object takes a constant **3 HP a second straight to its HP**, past its Shields and its armour. The timer counts down in real time. Stasis pauses the timer and the damage. An object inside a carrier, building or the network keeps its timer running.
- **Reveal:** the landing reveals the Hand of Heaven to the players whose objects pick up Blight at the landing, as a damaging hit would.

**The Director's choices** (technical, the design leaves them to us): a patch is a grid of **8 su cells**, aligned to the world (a tile is 8 x 8 of them), holding those whose centres lie in its circle. An object picks up each uncleaned cell whose centre its shape covers, and the cell is cleaned. Each cell picked up gives remaining / 64 of blight time. Every cell expires with its patch. A Militant's 24 x 24 su Silhouette covers 9 cells: 9/64 of 12 s, about 1.7 s, as the Verification says.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `systems/mechanics/blight.md` (`> The patch`, `> Picking it up`, `> Poisoned`); `factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight`, its Placeholder stats (X, the damage a second, the radius); `factions/cults/structures/grease_pit.md > Research` (`Blight Payload`); `systems/combat.md > Shields` (Blight's exception). The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0644-blight-payload.md`.

## The map (on master)
- **The tech:** `Tech::BlightPayload` after `Tech`'s last variant (`crates/sim/src/defs/research.rs`: a fieldless enum hashed by declaration index; the research table's size; the pinning test of saved names and hashes; the latest commit that added techs is the model of every place a new one goes: `git log --oneline -5 -- crates/sim/src/defs/research.rs`, then `git show --stat` of it). `BLIGHT_PAYLOAD` beside `LONG_BARRELS` (`crates/sim/src/defs/cults/research.rs`). The Grease Pit's list (`crates/sim/src/defs/cults/structures/grease_pit.rs`): Blight Payload goes after its two lines and before Last Resort if Last Resort is there (the panel's keys follow the list: E, then R). `tech_label` (`crates/game/src/command_ui/interface/commands/table.rs`) matches every `Tech`: give yours a short label.
- **The toggle's models:** `Ability::Sludge { on }` (`crates/sim/src/command.rs`: a switch that keeps orders, isn't queueable, and says which state so that it means the same to every unit of a group) and `Ability::Amplify` (it sets the next surge, `crate::surge`). The gate on a unit's ability by a technology: `Reject::RequiresTech` (grep `gate: Some(Tech::` for the others').
- **The missile:** `crates/sim/src/defs/cults/units/hand_of_heaven.rs` (its area attack, as the Grenadier's grenade); a projectile carries what its launch fixed (`crates/sim/src/combat/projectiles.rs`: `Projectile`, the blast's domain "fixed at its launch"); its landing: `projectiles::land`, phase 5e, a blast by `area::strike` (`crates/sim/src/combat/area.rs`), whom a blast reveals said by phase 5e (`combat::step`; the reveal itself: `crate::vision::reveal`).
- **Fields on the ground:** `crate::field` (the pieces of the sludge's and smoke's fields) and `crate::patches` (the Shadebringer's trails: laid, expiring, hashed, read by the client); a blight patch is a store of its own, by your cells.
- **Damage straight to HP:** none bypasses Shields and armour today (`combat::damage::resolve` takes Shields first); a death by Blight goes through the same removal as any (`crates/sim/src/sim/removal.rs`). Whom it credits with a kill, if anyone, the design doesn't say: say what you chose in your report.
- **Stasis:** `crates/sim/src/sim/stasis.rs` (whether an object is in stasis). Held objects: `self.held` (inside a carrier or building), the network's.
- **Hashing:** new state is hashed (patches, timers, the payload and a missile's payload), and a part that is empty or at its default writes nothing, so that no golden moves (as `Object::energy_raised` does). A new object part takes the next free tag (52 and on) and goes in `LATER_HASHED` (`crates/sim/src/sim/capabilities.rs`, test `tags_are_unique_and_in_hash_order`).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The tech** (its doc comment naming its design location), the Grease Pit's list, `tech_label`.
2. **The toggle and the payload:** the command, its gate, each Hand of Heaven's payload (Smite at its making), fixed in its missile at the launch.
3. **The patch:** a Blight missile's landing lays it without a blast or hits; its cells; its expiry; the pickup at the landing by whole shape and the reveal.
4. **The poisoning:** the blight timer, adding, the 3 HP a second straight to HP, stasis pausing it, held objects keeping it.
5. **The pickup on the move:** each tick, a ground unit on a patch picks up the uncleaned cells its shape covers. Few patches live at once: check only the objects near each patch (the phase snapshot's lookup, or the sim's spatial index).
6. **Sim tests** (a program beside the Cults' research tests: `grep -rln LongBarrels crates/sim/tests`), per the Verification: the toggle refused before the research and switching after it; the next missile lands with no hits and lays a patch; a missile in flight keeps its payload when the toggle is pressed; a Militant standing in the circle at the landing is poisoned for its cells' share of 12 s (9/64 of it), losing 3 HP a second; one walking 3 grid units through the fresh patch afterwards for about 13 s, its track cleaned (a second unit following its track picks up nothing) while the rest stays; a Colonists unit's Shields untouched while its HP drops; an aircraft over the patch untouched; a building in the circle at the landing poisoned for its footprint's share; stasis pausing the timer; a unit underground and one inside a carrier picking up nothing, and a poisoned one in a carrier still losing HP; two overlapping patches, each expiring at its own time, pickups adding; the patch gone X after its landing; the Hand of Heaven revealed to the poisoned players only.
7. **Goldens:** none may move (no computer player researches Blight Payload); if one does, find why and report it.
8. **Docs:** `docs/architecture/` where projectiles, area hits, ground fields and damage are described (`grep -rln -E 'combat::area|projectiles|crate::patches|Shields' docs/architecture`), and the tick pipeline where your steps run. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M14-E3**, giving three Colonists one-offs their effects: new `Job` variants and a new `Effect` variant in `crates/sim/src/defs/research.rs` (where `Tech::BlightPayload` goes too: keep to your own lines, the Director merges), the Carrier's service (`crates/sim/src/sim/holding/`, `crates/sim/src/service_aboard.rs`), `Object::movement_ref` (`crates/sim/src/augmentation/stats.rs`), the ruleset's check. If you both touch a docs file, keep to your own paragraphs.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M13-B1: the Blight Payload: the Hand of Heaven's toggle, blight patches, pickup and poisoning`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The client** (the R Payload button, the patch's look, the poisoned mark: the next phase, M13-B2), beyond `tech_label` and what keeps it compiling.
- **Other research** (Last Resort, the Temple's and the Scrap Hangar's one-offs), **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 9 lines:
- the toggle and the payload; the patch's store and cells; where each step runs in the tick;
- the poisoning's damage path, and the kill credit you chose;
- the tests (names), each with what it shows;
- anything found (a gap in the design, with its location);
- the checks (each, green or not).
