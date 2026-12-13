# Task M8-SQ2b: queued casts in the client: Shift on a cast greyed for cooldown or energy queues it; a dropped step names its reason; an Inspire step's look (design changes 0581, 0583; Q0253's assumption)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **The command panel's code is long and heavily documented, and the agent before you spent 144k of context on it: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); the map below names the places. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master (M8-SQ2a merged: the client's Shift forms). Seed your build cache from an idle one and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7dfacecb7f95cc5a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
- `systems/mechanics/energy_and_effects.md > Queueing`: Shift + a queueable ability (+ its target) adds an order step; **energy, cooldown and a target's validity are judged when its turn comes**, paying then; a step that fails then is dropped **with the refusal feedback**. An ability's doc may add rules for its queued use (the Psion's Preserve drops the orders behind it; Phase Shift needs its projectile in flight at the press).
- `factions/colonists/units/psion.md > Preserve`; `systems/mechanics/anchored_teleport.md > Stage 2: teleport`.
- **Q0253** (`artifacts/director/questions/Q0253-feedback-for-orders-a-preserve-drops.md`, not yet answered): proceed on its assumption: **the orders a queued Preserve drops give no feedback** (no message, no sound); a Preserve step that is itself dropped (its cooldown not ready at its turn) gives the refusal feedback.

## As built (M8-SQ1, M8-SQ3: the sim; M8-SQ2a: the client's Shift forms)
- **The sim's steps**: `OrderKind::CastSelf { spell }` (Preserve), `PhaseAnchor { at }`, `PhaseShift`, `CastToward { ability, at }` (Inspire with `at` the caster's position at the press, cast round wherever the caster stands at its turn; Suppress at the clicked point), `Shroud`, `Mirage`, `CastOn` (the Disable, the Battery's casts). A step that fails at its turn raises `SimEvent::OrderDropped { unit, order }` (no reason carried; nothing paid, no cooldown started): `sim/cast_on.rs` ~256-275 (PhaseAnchor when the launch fails, PhaseShift when no anchor flies, CastSelf on cooldown or energy, CastToward on energy or Suppress's arc, CastOn on its target or energy), a Shroud short of energy (`sim/phase.rs`); `Sim::preserve_clears` raises one `OrderDropped` per order a queued Preserve drops.
- **The client's Shift forms (M8-SQ2a)**: the rows (`interface/commands/table.rs`, `.queues()`), `queued_form` (`interface/commands/sim.rs`), the press (`command_ui/systems/panel.rs`, `SlotPress::UseAbility` / `SlotPress::Cast`) and the click (`command_ui/systems.rs`, `give_targeted`), sent to the one caster (`recipients()`).
- **The refusal of a greyed button**: the panel greys a button by what the caster can do now (cooldown, energy) and refuses its press: so **Shift+D on a cooling-down Preserve does nothing** (found by M8-SQ2a). Find where the press is refused for a greyed button (grep the panel's availability: `interface/conditions.rs`, `systems/panel.rs`).
- **The drop's message**: `command_ui/feedback.rs` ~549 `dropped_text(sim, unit, order)` re-validates the order as an unqueued `Command::Order` (`sim.validate`) and maps the `Reject` to its text (`reject_text`); `Ok(())` gives `NOT_FOR_TYPE_TEXT`; written for a vehicle deploy's drops; called at ~618 for every `SimEvent::OrderDropped`. For a `CastToward` an unqueued `Command::Order` is refused `LacksAbility` (unqueued casts go as `Command::Cast`), so its text would be wrong; a Preserve's drops would read as stasis refusals.
- **The queued steps' looks**: `command_ui/orders.rs` `ROWS` (~147-176: `Shroud`, `Mirage`, `CastSelf`, `PhaseShift` untargeted; `CastOn`, `CastToward`, `PhaseAnchor` with placeholder marks).

## Goal
1. **Shift on a queueable ability greyed only for cooldown or energy sends its queued form** (the step judged at its turn); its look unchanged; without Shift, refused as built; greyed for any other reason (Phase Shift with no projectile in flight, a disabled or suppressed caster, a structure's cast), refused with Shift too, as built.
2. **A dropped step's message is its refusal's**: for each step kind above, the text of the refusal its cause would give the press now (cooldown, energy, no anchor in flight, Suppress's arc, a target gone, out of sight or out of reach), not `NOT_FOR_TYPE_TEXT` or `LacksAbility`'s; a vehicle deploy's drops as built.
3. **Q0253's assumption**: the `OrderDropped`s of the orders a queued Preserve drops give no feedback; a Preserve step dropped for its cooldown gives its refusal. Tell them apart in the client if it can (e.g. the unit entered stasis that tick); a sim change only if it can't, the smallest (e.g. a cause on the event), said in your report.
4. **An Inspire step shows no mark** (it is cast round wherever its caster stands at its turn, not at the press point): treat a `CastToward` whose ability is cast round its caster as untargeted in its look and its route leg.
5. **Docs**: `docs/architecture/client-architecture-command-ui.md` (the rules above with their code's locations), `docs/playtest/controls.md` if its notes change (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`; revert `docs/playtest/placeholders.md` if it changes).

## Tests
Beside the command tests (`crates/game/tests/commands/`, modules of `--test game`: `commands::psion_ui`, `commands::prayer_mobile`; the feedback's own tests): goal 1 (Shift+D with Preserve cooling down queues `CastSelf`; Shift+R with Inspire short of energy queues it; without Shift, refused as before; Shift+F with no anchor in flight still refused); goal 2 (a queued Preserve on cooldown at its turn: the cooldown's message; a queued Suppress short of energy: the energy message; a queued Phase Shift whose anchor landed: the no-anchor message); goal 3 (a queued Preserve going off with a Move behind it: no message); goal 4.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs`.

## Running beside you
- **M9-Qd** (the Map Editor opened from the menu: `crates/game/src/editor*`, `front_end*`, `crates/game/tests/front_end/`). Keep out of those.

## Commit
One commit, `M8-SQ2b: queued casts in the client: Shift on a cast cooling down or short of energy queues it; a dropped step names its reason; an Inspire step's look (0581, 0583)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim** beyond goal 3's smallest change if needed, **the AI**, **the panel's looks** (the greyed look stays).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: goal 1 (where the press was refused, the change); goal 2 (how each kind's reason is found); goal 3 (how the client tells Preserve's drops apart); goal 4; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-7 (what the Director's shots should show: messages, marks) and MQ8 (invariants).
