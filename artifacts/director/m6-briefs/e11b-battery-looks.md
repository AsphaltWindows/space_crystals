# Task E11b: the Shield Battery's looks: the stasis shell, the Regeneration Field's ring (design changes 0538, 0539)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is client looks**, small. Keep tool output short (head, grep, cut, `-q`), and read the functions named here, not whole files. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next: a foreground command that times out keeps running, and a retry queues another behind it.

## Your starting point
Your worktree starts at origin/master. Bring in E11a (the Shield Battery: its def, client kind and panel), which the Director is gating: `git merge --ff-only worktree-agent-aadaef7dc42008536`. If the gate finds something, the Director tells you.

## The design
- `factions/colonists/units/shield_battery.md > Stasis Shield`, its last item: **a visible stasis shell round the unit, seen by every player who sees it**. The rest of that section is the sim's (built): you only draw.
- `factions/colonists/units/shield_battery.md > Regeneration Field`: the design gives the field no look. Give it a **placeholder** one: a faint ring of its radius round the Battery while it is on, seen by every player who sees the Battery (as its bars are); mark it **Placeholder (not in the design: the field's look, who sees it)**, as the buff marks are.
- The change entry `artifacts/designer/changes/0538-shield-battery.md`, Verification: "Stasis an enemy tank: it stops, shows a shell, ...".

## As built (your models)
- **Looks drawn on units from the sim's state, for every player who sees them:** the buff marks (`crates/game/src/combat_effects/buffs.rs`: `buff_marks(sim, sight, ...)`, the `Sight` filter, a `Placeholder` doc line; the Overcharge's mark is there already). A ring of an ability's radius: the cast indicator's (`crates/game/src/command_ui/indicators/cast.rs`) and the Shroud's cloud, if a ring helper is shared (`grep -rn 'fn ring' crates/game/src | head`).
- **The sim's state:** a unit in stasis: `sc_sim::stasis` (`Object::stasis`, `stasis::holds`), its time left if the shell should show it (it needn't); a field on: `Object::regeneration_field` and `sc_sim::regeneration_field::def_of(kind)` (its radius).
- **The client's draw order and layers:** where the buff marks are drawn (`combat_effects/draw.rs`): the shell over the unit's body, under its bars; the ring under units (on the ground), as the other area looks.

## Goal
1. **The stasis shell:** round every unit in stasis that the player sees (own and enemy; an aircraft at its height, as its body is drawn), sized to its body (e.g. an outline a little bigger than its silhouette or its circle), a pale cyan placeholder look; gone the frame stasis ends.
2. **The field's ring:** while a Battery's field is on, a faint ring of the field's radius round it, in its owner's colour or a pale green (your choice, a placeholder); gone the frame it switches off.
3. **The texts:** M7's playtest guide, `docs/playtest/m7.md` (written before the Shield Battery was merged):
   - its **Shield Battery** section: check its Keys against `docs/playtest/controls.md` (the Battery's panel is in it now) and drop the line saying they come from the design; say what the field's ring shows;
   - its **Stasis** section: the shell round a unit in stasis;
   - its **Known issues**: drop the line saying the Battery's section is written from the design.

## Tests
- Lib tests beside the buff marks': a unit in stasis gets a shell and one not in stasis none; an enemy in stasis hidden by the fog none; a Battery with its field on gets a ring of the field's radius and one off none.
- No golden may move; the panel snapshot doesn't change.
- **No QA shots:** the Director takes them.

## Checks
- **While you work:** the client's lib tests you touch, and `cargo test -p space_crystals --test game`.
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` (cite, don't quote; no question numbers in comments) and `cargo test -p space_crystals --test game playtest_docs`.
- **Not run by you:** the seed sweep and the perf A/Bs.

## Running beside you
- **MQ7a** (M7's soak invariants and the soak fight): `crates/sim/src/testing/`, `crates/sim/tests/`. Keep out of those (you change no sim code anyway).

## Commits
- **One commit:** `E11b: the stasis shell and the field's ring (0538, 0539)`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Not yours:** the sim (change nothing there); the panel and the kinds (E11a's).
- **The design:** don't change its rules or numbers.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 6 lines: the shell (where drawn, its look); the ring; the texts; the tests; the checks and anything left.
