# Task LA2: the Specter's bomb marker, and the InfoPanel's ammo (design change 0518, part 2)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

Design change 0518 (`artifacts/designer/changes/0518-looks-bomb-burrowing-ammo.md`, answering Q0220) gives placeholder looks until the art pass, and no rules change. **LA1** builds its other half beside you: the looks on the units. Yours:
1. **The Specter's falling bomb:** everyone who sees it sees it fall. Its owner also sees a marker on its landing spot while it falls. Enemies don't see where it was aimed: no marker for them.
2. **Ammo in the InfoPanel,** for the units with ammo (the Specter, the Hornet and the Dragonfly), shown to their owner:
   - **an ammo line,** for example "Bomb: 1/1", or "Unarmed" when empty;
   - **pips on each unit's square in the multi-selection InfoPanel** (two or more objects selected), so every selected unit's ammo can be read at a glance.

## Why
- **The design:**
  - `factions/syndicate/units/specter.md > Looks`;
  - `systems/controls/hud.md > Ammo display`, and the InfoPanel's sections in `systems/controls/hud.md`.
- **As built:**
  - **the bomb:**
    - its fall in the client, under `crates/game/src/combat_effects/` (`grep -rn -i 'bomb' crates/game/src --include=*.rs | head`);
    - in the sim, the Specter's bomb and where it lands (`crates/sim/src/combat/`, `grep -rn -i bomb crates/sim/src --include=*.rs -l`).
  - **the ammo:**
    - the sim's ammo for an aircraft: `sc_sim::aircraft` (`AircraftState::ammo`, `aircraft::def_of(kind).max`);
    - the client's ammo pips under an aircraft's HP bar (`HpBar::ammo` in `crates/game/src/combat_effects.rs`), drawn in `combat_effects/draw.rs`: copy their look, not their code's place.
  - **the InfoPanel:** `crates/game/src/hud/` (its info panel: one object's lines, and the multi-selection's squares).

## Goal
1. **The bomb's marker:**
   - while a bomb falls, a marker on its landing spot, to the bomb's owner only;
   - other players see the bomb fall, as built, and no marker;
   - in a module of its own under `combat_effects`.
2. **The ammo line,** in the InfoPanel of one selected unit with ammo that its viewer owns:
   - the payload's name and the rounds left out of the most it carries ("Bomb: 1/1"), or "Unarmed" when empty;
   - take the name from what the client already calls the weapon, or a small table by kind, marked as a placeholder.
3. **The portrait pips:** on each square of the multi-selection InfoPanel, a unit with ammo that its viewer owns shows pips, one per round, filled or empty, in the look of the pips on the unit.
4. **Marks:** each new look is a placeholder until the art pass, marked as its neighbours are.
5. **Tests,** in the modules' forms:
   - the marker to the owner while its bomb falls, and none to another player, nor once it has landed;
   - the ammo line full and unarmed, and none for an enemy's unit or one without ammo;
   - the pips on a multi-selection's squares.

## Checks
- **The client:** `cargo test -p space_crystals --lib`, and the `game` target's tests of what you touch (`cargo test -p space_crystals --test game <module path>`);
- **the docs' test:** `cargo test -p space_crystals --test game playtest_docs`;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- The first build in a fresh worktree is slow: one foreground command at a time, with a timeout of at least 30 minutes.

## Commits
- **One commit:** `LA2: the Specter's bomb marker, and the InfoPanel's ammo (0518)`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **LA1**, the other half of 0518: `HpBar`, `hp_bars`, `combat_effects/draw.rs` and `object_render.rs` (the Transport's bars and outlines, the ammo pips on the unit). Keep out of them. LA1 keeps out of `crates/game/src/hud/`.

## Don't
- **The sim:** don't change it. If a look needs data the sim doesn't give the client, report it rather than adding it.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't kill processes, and don't leave cargo runs or game processes going when you report.

## Report
At most 6 lines:
- the bomb's marker: where it is drawn, and who sees it;
- the ammo line: its text, and where its name comes from;
- the portrait pips;
- the tests;
- the checks;
- anything left.
