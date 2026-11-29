# Task LA1: the Transport's burrowing bar and outlines, and the ammo pips to their owner (design change 0518, part 1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

Design change 0518 (`artifacts/designer/changes/0518-looks-bomb-burrowing-ammo.md`, answering Q0220) gives placeholder looks until the art pass, and no rules change. **LA2** builds its other half beside you: the bomb's marker and the HUD's ammo. Yours are the looks on the units:
1. **The Subterranean Transport, burrowing and surfacing:** a progress bar on it while it burrows or surfaces. While it surfaces, its reserved spot is outlined.
2. **A burrowed Transport, to its owner:** drawn as an outline. Other players don't see it unless it is detected.
3. **Ammo pips on the unit,** for the units with ammo (the Specter, the Hornet and the Dragonfly), shown to their owner: one pip per round or payload, filled or empty.

## Why
- **The design:**
  - `factions/syndicate/units/subterranean_transport.md > Looks`;
  - `systems/controls/hud.md > Ammo display`.
- **As built:**
  - **the bars and pips:** `crates/game/src/combat_effects.rs` (`HpBar`, `hp_bars`) and `crates/game/src/combat_effects/draw.rs`.
    - An aircraft's ammo pips are drawn under its HP bar already (`HpBar::ammo`), shown with the HP bar.
    - A set-off mine's fuse bar (`HpBar::fuse_left`, filled by `fuse_left()`) is a bar shown to its owner alone, the pattern for the Transport's bar.
    - **Naming:** don't give a new field the name `fuse`. A sim test (`object::tests::no_full_object_literal_outside_the_constructor`) flags any line `fuse: None,` outside `crates/sim/src/object.rs`.
  - **the Transport:**
    - its burrowing and surfacing in the sim (`crates/sim/src/sim/underground.rs` and its modes: `grep -rn -i 'burrow\|surfac' crates/sim/src --include=*.rs -l`);
    - the spot a surfacing Transport reserves (the Surface check);
    - how the client draws a burrowed Transport now (`crates/game/src/object_render.rs`, `crates/game/src/fog.rs`).

## Goal
1. **The burrow and surface bar:** while the Transport burrows or surfaces, a bar on it showing the share done. Read it from the sim's progress, drawn as the fuse bar is.
   - **Who sees it:** say who, and why. A burrowing Transport is in sight of anyone who sees it, so the bar shows to whoever sees it, unless the sim's data says otherwise.
2. **The reserved spot:** while it surfaces, an outline of the spot it has reserved, on the ground. Its owner sees it. Say who else does, by what the sim lets the client know.
3. **The burrowed outline:** a burrowed Transport, to its owner, drawn as an outline of its shape, not as it is drawn now. Other players see it only if it is detected, as built.
4. **The ammo pips:**
   - check that the pips on the unit show only to the unit's owner;
   - if they show to others, keep them to the owner;
   - if they show only with the HP bar (damaged or selected), say so: the design asks for pips on the unit, so make them show whenever the unit is the owner's and has ammo, unless that clutters every aircraft; then report instead.
5. **Marks:** each new look is a placeholder until the art pass, marked as its neighbours in `draw.rs` are.
6. **Tests,** in the modules' forms (the fuse bar's tests in `combat_effects.rs` show one):
   - the bar's share while burrowing and while surfacing;
   - the reserved spot's outline while surfacing;
   - the burrowed outline to its owner, and nothing to another player who hasn't detected it;
   - the pips to the owner only.

## Checks
- **The client:** `cargo test -p space_crystals --lib`, and the `game` target's tests of what you touch (`cargo test -p space_crystals --test game <module path>`);
- **the docs' test:** `cargo test -p space_crystals --test game playtest_docs`;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- The first build in a fresh worktree is slow: one foreground command at a time, with a timeout of at least 30 minutes.

## Commits
- **One commit:** `LA1: the Transport's burrowing bar and outlines, and ammo pips to their owner (0518)`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **LA2**, the other half of 0518, is done and in the Director's gate; it merges before you. Your worktree starts without it, and the Director rebases you onto it at the merge.
  - **Its files:** the bomb marker (`crates/game/src/combat_effects/bomb_marks.rs`, wired in by an import and a loop in `draw_effects`, `combat_effects/draw.rs`); the InfoPanel's ammo (`crates/game/src/hud/ammo.rs`, `hud/info_panel.rs`, `hud/selection_panel.rs`).
  - Keep out of `crates/game/src/hud/` and `bomb_marks.rs`, and keep your edits in `draw_effects` away from where its loop goes (after the last loop, before `if mesh.vertex_count() == 0`).
- **VT**, the sim's tests (`crates/sim/tests/smoke/`). Keep out of them.

## Don't
- **The sim:** don't change it. If a look needs data the sim doesn't give the client, report it rather than adding it.
- **As built:** the other bars and pips, and the fuse bar.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't kill processes, and don't leave cargo runs or game processes going when you report.

## Report
At most 6 lines:
- the bar: what it reads, and who sees it;
- the reserved spot's outline, and the burrowed outline;
- the ammo pips: what you found and changed;
- the tests;
- the checks;
- anything left.
