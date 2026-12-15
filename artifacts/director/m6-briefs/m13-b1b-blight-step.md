# Task M13-B1b: the Blight Payload's tick step, a green build, unit tests (continuing M13-B1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Then read lines 9 to 22 of `/home/iv/dev/space_crystals/artifacts/director/m6-briefs/m13-b1-blight-payload-sim.md` (the rules and the design's locations: the earlier phase's brief; this brief replaces the rest of it). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase ran out of context: keep yours.** Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; let the compiler tell you what is wrong; write code with the Edit tool, in small edits; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (based on master, never compiled) and seed your build cache from its idle one (built at master's code):
`git cherry-pick 438989475 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a97e7be3ade3f9ba9/target target`
Don't build until `crates/sim/src/sim/blight.rs` exists (goal 1): it can't compile before.

## What the commit has (its map)
- **The tech:** `Tech::BlightPayload` (index 99), `cults::BLIGHT_PAYLOAD`, the Grease Pit's list (before Last Resort), `tech_label` "Blight".
- **The toggle:** `UnitDef::payloads: Option<PayloadsDef { gate, blight: BlightDef { lifetime: 192, damage_per_second: 3.0 } }>` on the Hand of Heaven; `Ability::Payload { blight: bool }` (`command.rs`, `sim/modes.rs`, `testing/commands.rs`); its gate in `sim/gate/orders.rs` (`check_tech_gate` asks `crate::blight::gate`); `Object::payload`, `Object::blight: Option<Poisoned>`.
- **The payload at launch:** `Shooter::blight` (`combat/phases.rs`) copied into `Projectile::blight` (`combat/phases/effects.rs`, `launch`); `projectiles::land` skips Blight missiles (they stay in `Sim::projectiles` for your step); a projectile's hash writes its tag 3 only while set.
- **`Shape::covers`** (`shape.rs`): half-open edges, so a 24 su Militant covers 9 cells wherever it stands.
- **`crates/sim/src/blight.rs`:** `Payload`, `payloads_of`, `gate`, `switch`, `loaded`, `picks_up` (who may), `Patch` (a bitset of world-aligned 8 su cells: `lay`, `pick_up`, and its dose, the cells × remaining ticks in 64ths of a tick), `Blights` (`expire`, `pick_up(o, tick)`), `Poisoned { left, damage_per_second }` with `add`, `poison(o)` (straight to HP; paused in stasis), `BlightCapability` (object-part tags 52 and 53). It declares `mod tests;`, a file not written yet.
- **The wiring:** `Sim::blights` (its accessor; hashed under the sim's tag 5 only while not empty; serialized), `mod blight` in `sim.rs`, `pub mod blight` in `lib.rs`, the capability in `CAPABILITIES` (`sim/capabilities.rs`), and a call `self.step_blight()` in `sim/phase.rs` after 5e's dead have left.

## Goal, in this order (amend the commit after each)
1. **`crates/sim/src/sim/blight.rs`, `Sim::step_blight`**, in this order within the tick:
   - `self.blights.expire(tick)`;
   - take the due Blight projectiles (landing this tick, `blight` set) out of `self.projectiles`, and lay each one's patch (`Patch::lay` at its landing point, with its radius);
   - the pickup at the landing: every object near the new patch that `picks_up` takes what its whole shape covers; each owner whose object picked some up gets the Hand of Heaven revealed (`vision.reveal(owner, shooter, tick)`, while the shooter is alive), as a damaging hit would;
   - each ground unit on the map (no `placement`) picks up what its shape covers now (checking only the objects near each patch: few patches live at once);
   - `poison` every object, on the map and held (`self.held`, each one's `.object`). A death on the map gets `SimEvent::Died` and goes through `remove_objects`; a held one through `passengers_die` and `remove_held`. No kill credit.
   Then `cargo build --workspace --all-targets` green (fix what the compiler finds anywhere in the commit), and `LATER_HASHED` (`sim/capabilities.rs`) if `tags_are_unique_and_in_hash_order` asks for 52 and 53.
2. **Unit tests**, `crates/sim/src/blight/tests.rs`: a patch's cells (those whose centres lie in its circle); a Militant covering 9 cells wherever it stands; a pickup cleaning its cells (a second pickup there gets nothing) and giving cells × remaining / 64 of blight time; two pickups adding; 3 HP a second straight to HP past Shields and armour; stasis pausing the timer and the damage. Then `cargo test --workspace --lib blight`.
3. **The goldens** (`cargo test --workspace --test sim_golden`): none may move (no computer player researches Blight Payload, and empty new state writes nothing). If one moves, find why and fix it; never re-bless.
4. **`cargo test --workspace --no-fail-fast`**: what you broke elsewhere (a match over `Ability`, a pinning test, a hash test), fixed.

## Running beside you
- **M14-E3** (or its finishing phase), giving three Colonists one-offs their effects: `Job` variants and a new `Effect` variant in `crates/sim/src/defs/research.rs` (beside your `Tech::BlightPayload`: keep to your own lines, the Director merges), the Carrier's service (`crates/sim/src/sim/holding/`, `crates/sim/src/service_aboard.rs`), `Object::movement_ref` (`crates/sim/src/augmentation/stats.rs`).
- The Director's merge gates, one build at a time beside you.

## Commit
The cherry-picked commit is yours: amend it after each goal, its subject kept as it is (`WIP M13-B1: ...`: the next phase writes the Verification's tests and the docs). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The Verification's game tests** in `crates/sim/tests/` and **the docs** (the next phase), **the client** (M13-B2), **the computer player**, **other research**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the step (its order, how it finds the objects near a patch); the build; the unit tests (names, each with what it shows); the goldens; the full run (what you fixed); what the next phase should know (any rule you were unsure of, any test it should write).
