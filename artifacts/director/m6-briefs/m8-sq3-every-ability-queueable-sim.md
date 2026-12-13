# Task M8-SQ3: every unit ability Shift-queueable unless its doc says not: the sim (design change 0583)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Agents on this queue have spent their context reading: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); the map below names the places. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master. Bring in M8-SQ1 (one commit, `f1352c9a`, its gate running) unless master has it by now, seed your build cache from an idle one, and build, in the background:
`(git log --format=%s -40 | grep -q '^M8-SQ1:' || git cherry-pick f1352c9a) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab8e22e5048f3500d/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
- `systems/mechanics/energy_and_effects.md > Queueing` (rewritten by 0583): every unit ability is Shift-queueable unless its doc says otherwise (instant casts, targeted direction, area and unit casts, channels); a queued step is used at its turn if there is enough energy or its cooldown is ready (and a targeted cast's target is still valid), paying then, else dropped with the refusal feedback; **not queueable**: mode switches and drain toggles (`systems/mechanics/modes.md > Toggle`: Weapon Conversion, Riot Shield, Sludge, Cover) and the Laser Battery's Amplify (`factions/syndicate/units/laser_battery.md`): **Shift on those uses them at once**, the queue untouched; **buildings** have no queue (e.g. the Shrine's casts): Shift changes nothing (a designer reading).
- **Newly queueable:** the Prayer-mobile's **Inspire** and **Suppress** (`factions/cults/units/prayer_mobile.md > Abilities`); the Disciple's **Shroud** (`factions/cults/units/disciple.md > Spells > Shroud`: a channel; a queued one runs until it ends, then the next step); the Shield Battery's **Overcharge** and **Stasis Shield** (`factions/colonists/units/shield_battery.md`). Mirage, Transport and the Psion's four were already queueable (the Psion's by M8-SQ1).

## The map (as built)
- **M8-SQ1's steps (in your first command):** `orders/registry.rs` (`CastSelf { spell }` tag 53: one step for any self-cast; `PhaseAnchor` 54; `PhaseShift` 55; your next tag 56); `orders/cast_self.rs`, `orders/anchor.rs`. **How a cast plugs in** (M8-SQ1b's handoff): a kind at the end of the registry (`ends_at: Stands`) and a `Steps` impl whose check calls `gate.sim.check_caster(...)` and skips the readiness check when `gate.queue` is set, its run returning false; at its turn, a `casting(o)` matching the current order in `Behaviour::Plain` and a `Casting` variant in `Sim::step_casts` (`sim/cast_on.rs`) calling the cast's own check-and-cast and dropping the step on `Err` (`OrderDropped`, nothing paid, no cooldown started); the kind added to `orders/tests.rs`' expected list (`every_kind_checks_by_its_own_steps`) and a row in the client's `crates/game/src/command_ui/orders.rs` `ROWS` (the build needs it). A targeted cast's target must be visible to be accepted: test scenes need vision (M8-SQ1b used an Observer). The client reads `OnUnitDef::queueable` for unit casts, so the Battery's casts may already queue from its panel: check the sim side end to end.
- **Inspire and Suppress:** `Command::Cast { casters, ability: AreaAbility, at }` (`command.rs` ~74; sent by the client's `command_ui/systems/outbox.rs` ~289); `sim/casts.rs` (module doc ~4-26: Inspire round the caster at once, instant, no target, the client sending the caster's position; Suppress a targeted direction cast toward its point; `can_cast` ~53, `check_cast` ~79, which makes an `OrderKind::CastToward { ability, at }` with `queue: false` ~113; `cast` ~133); `orders/cast_toward.rs` (~33-40: its gate refuses it as an order, `LacksAbility`, "never queued"); `crate::suppress`.
- **Shroud:** `OrderKind::Shroud` tag 14 (`orders/registry.rs` ~327-331: an order, so a cancel ends it); `orders/shroud.rs` (module doc ~15-17: already queueable behind another order, but **a queued one is judged by its energy at the press**, a placeholder: now judge it at its turn and drop it if short); its drain (`energy.rs`).
- **Overcharge and Stasis Shield:** targeted unit casts, `CastOn { spell, target }`, their defs already `queueable: true` (`defs/colonists/units/shield_battery.rs` ~54, ~67): check them end to end; the cast range "like a turret" (`shield_battery.md`, the cast range line).
- **The rest:** `command.rs`' `Ability` variants (Convert, RiotShield, Sludge, Cover, Amplify: not orders; Shift means nothing for them as built); `OnUnitDef::queueable` (`defs/spells.rs` ~244) and `Reject::NotQueueable` (`sim/gate/reject.rs` ~373): keep them for a cast whose doc says it isn't queueable (none now); buildings' casts (grep the Shrine's).

## Goal
1. **Inspire and Suppress queueable:** with Shift, a queued step (choose the cleanest form: `Command::Cast` gaining `queue`, or `Command::Order` accepting `CastToward` with `queue`; keep one path, update the client's sender and the AI's if the command's shape changes, nothing else in them); at its turn, Suppress aims at its point and casts, Inspire casts round where the caster stands then; each only with enough energy then, paying then, else dropped (`OrderDropped`). Without Shift, as built.
2. **Shroud:** a queued Shroud judged at its turn (enough energy to start then, else dropped), paying then; the channel runs until it ends, then the next step (as built for a channel's end: check it).
3. **Overcharge and Stasis Shield:** tests proving the queued step: Shift: Move A, then Overcharge a unit near A: the Battery drives to A, then casts; a queued cast whose target died or went out of reach dropped; short of energy at its turn: dropped, nothing paid.
4. **Not queueable:** Shift + Convert, Riot Shield, Sludge, Cover or Amplify: used at once, the queue untouched (tests confirm the built behaviour); a building's cast with Shift: as without.
5. **Docs:** the module and variant docs that say "never queued" or "not queueable" for these (`orders/cast_toward.rs`, `sim/casts.rs`, `orders/shroud.rs`, `command.rs`), `docs/architecture` where casts or the queue are described (grep "queueable", "Suppress", "Shroud"). Cite locations only.

## Tests
Beside each cast's own tests (`crates/sim/src/sim/casts*`, `suppress*`, `shroud*`, `cast_on*`, or `crates/sim/tests`):
- Prayer-mobile: Shift: Move, Suppress a point: it drives, aims and casts on arrival; Shift: Move, Inspire: it casts round its arrival point; either short of energy at its turn: dropped, nothing paid;
- Disciple: Shift: Move, Shroud: the channel starts on arrival; short of energy then: dropped; a step behind a queued Shroud runs when the channel ends;
- Shield Battery: as goal 3;
- Legionnaire: Shift + R converts at once, its queued moves untouched; one more of Riot Shield, Sludge, Cover or Amplify likewise;
- save and load with each new queued step: the state hash unchanged.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::`. The client must still build and its tests pass (M8-SQ2 will send the Shift forms).

## Running beside you
- **M9-Qb** (the QA harness on the menus: `crates/game/src/qa*`, `cli*`, `crates/game/tests/front_end/menu_script.rs`, `docs/playtest/`, `docs/architecture/qa-mode.md`). Keep out of those.

## Commit
One commit, `M8-SQ3: every unit ability Shift-queueable unless its doc says not: Inspire, Suppress, Shroud, Overcharge, Stasis Shield (0583)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The client** beyond the sender's shape (M8-SQ2: the buttons sending the Shift forms), **the looks**, **the AI** beyond the command's shape.
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the commands and steps for each cast (new kinds and tags, if any); how energy is judged at a turn; Shroud's change; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-SQ2 (the commands the client must send with Shift for every queueable cast, the drops it must name) and MQ8a (invariants).
