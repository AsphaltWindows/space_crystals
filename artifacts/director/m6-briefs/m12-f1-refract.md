# Task M12-F1: Refract, a short invisibility on a cooldown, for the Assault Bike and the Shadebringer (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always SEED/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The design gives four Syndicate units **Refract**: pressed, the unit turns invisible to the other players for a short time (as a hidden object: they can't target it and see only a shimmer; their detectors reveal it; area damage still hits it), then the ability cools down. Firing (the attack reaching its Firing phase, not its aiming) or using any other ability ends it at once; casting it switches off the unit's active toggles. The Optics Lab's Refract one-off unlocks it (`Tech::Refract`, already in the research table). This phase builds the mechanic in the sim for the two ground vehicles; the aircraft (the Phantom and the Specter) are the next phase's, and the client's D key and looks a later one's.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`.
- `systems/mechanics/refract.md` (the whole mechanic: Rules, Tech gate, Hidden attackers);
- `factions/syndicate/units/assault_bike.md > Refract (ability)` and its placeholders (duration 80 frames, cooldown 480 frames);
- `factions/syndicate/units/shadebringer.md > Refract (ability)`, its placeholders, its toggles (Sludge, Cover);
- `systems/mechanics/stealth_and_detection.md > Hidden` and `> Detection`; `systems/mechanics/ability_cooldowns.md`; `systems/mechanics/stasis.md`; `systems/mechanics/disabled.md`; `systems/mechanics/energy_and_effects.md > Instant cast`, `> Queueing`; `factions/syndicate/structures/optics_lab.md > Research > Refract`.
The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0615-refract.md`.

## The map (on master)
- **Hidden objects:** `crates/sim/src/vision/hidden.rs` (`Hiding::own`, the rules by an object's state: a lowered pop-up turret is the model of a state that hides), `crates/sim/src/vision/detection.rs`; who asks (targets, combat's ValidTarget, the gate, the records) is in `hidden.rs`'s module docs.
- **Cooldowns:** `crates/sim/src/ability_cooldown.rs` (`SpellDef::cooldown`, `start`, `ready`, `step`; paused in stasis; `Reject::CoolingDown`); spells with cooldowns in `crates/sim/src/defs/colonists/units/psion.rs` (line 70 on), `defs/spells.rs`.
- **Abilities and toggles:** `Ability` in `crates/sim/src/command.rs` (line 154; `Sludge { on }`, `Cover { on }` line 178 on); `Sim::use_ability` in `crates/sim/src/sim/modes.rs`; the gate in `crates/sim/src/sim/gate/`; the Shadebringer's def `crates/sim/src/defs/syndicate/units/shadebringer.rs`, the Assault Bike's `assault_bike.rs`; the patches the toggles lay `crates/sim/src/patches.rs`.
- **Firing:** `crates/sim/src/combat/phases.rs` (an attack's Aiming, Firing, Cooldown, Reload).
- **Disabled and stasis:** `crate::disabled::holds` (a disabled vehicle can't use abilities; the gate already refuses them), `crate::stasis::holds`.
- **Object state:** a new capability (`crates/sim/src/capabilities.rs`: each hashes its state; new tags after the last) or a field, as the Disabled state's timed source did (`crates/sim/src/disabled.rs`, `TimedDisabledCapability`).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The ability:** `Ability::Refract` (at the enum's end), an instant self-cast: the unit keeps its orders; Shift-queueable as every unit ability; the gate refuses it without `Tech::Refract` (`Reject::RequiresTech`), while it cools down, in stasis, while disabled; Groupable (every selected unit refracts itself). Its numbers in the two units' defs (duration, cooldown, from the designs' placeholders).
2. **The state:** the unit refracted until its duration runs out, hidden from every other player by `Hiding::own`'s rule (so untargetable, revealed by detectors, still hit by area damage); its owner sees it. The duration and the cooldown pause in stasis; a running Refract keeps running while its unit is disabled. Events for its start and end (with why: time, fired, another ability), for the client.
3. **What ends it:** its attack reaching Firing (aiming alone doesn't); any other ability used, a toggle switched on included; casting it switches the unit's active toggles off (the Shadebringer's Sludge and Cover).
4. **Tests** in a new `crates/sim/tests/refract/` wired into the Syndicate's test program (`crates/sim/tests/sim_syndicate.rs`), per the Verification: an Assault Bike's D makes it untargetable by enemies for 80 frames unless a detector is near; a Grenadier's blast still damages it; its mortar shot makes it visible at the shot; D refused for the rest of 480 frames from the cast, then allowed; refused without the research; a Shadebringer laying Sludge casts it: Sludge switches off and it hides; its R (Sludge) ends Refract; stasis pauses both timers; a disabled vehicle can't cast, and one refracted before keeps it; an attack order carries on through the cast and its first shot ends it.
5. **Goldens:** none may move (no computer player researches Refract); if one does, find why and report it.
6. **Docs:** `docs/architecture/` where hidden objects and abilities are described (grep `Hiding::own` and `ability_cooldown`): Refract's rule. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
RUNNING

## Commit
One commit, `M12-F1: Refract for the Assault Bike and the Shadebringer`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Phantom and the Specter** (the next phase), **the client** (D, the shimmer, the outline: a later phase), the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- where the state lives and how it hides, ends and pauses;
- the tests (names), each with what it shows;
- anything found (a gap in the design, with its location);
- the checks (each, green or not).
