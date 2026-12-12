# Task M8-6a2: a button shows its ability's cooldown, and the refusal texts of the Psion's rejects (design changes 0566, 0567, 0573)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The panel's files are long and heavily documented: an agent before you spent its whole context reading them. Below is a map: go straight to the lines it names (`sed -n 'A,Bp'`, 40 lines at most at a time), never a whole file, and write code early.** **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master. M8-6a1 (the Psion's spells, its R, F and D buttons, the F swap, the greying) is being gated: bring in its commit first, seed your build cache, and build, in the background:
`git cherry-pick 73bf4dab && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adf3cdba4396f5fa6/target target && cargo build --workspace --all-targets -q 2>&1 | tail -3`

## The design
- `systems/mechanics/ability_cooldowns.md`: pressed while cooling down, refused with the unavailable-command feedback; **the button shows the time left** (the look is the HUD pass's: here a plain fill and the seconds).
- `systems/controls/interface.md > Pressing an unavailable command`: a greyed command can still be pressed; nothing is issued and the player gets the same feedback as a refused order, **naming the reason**.
- `systems/mechanics/anchored_teleport.md`: the launch starts the ability's cooldown; F is Phase Shift while the anchor flies (built: the swap).

## The map (line numbers as of M8-6a1's commit; grep if they moved)
- **The slot:** `crates/game/src/command_ui/interface/panel.rs`: `struct PanelSlot` (~line 56: `why`, `count`, `price`, `progress: Option<Progress>`, the Place button's and Build Drone's fill); its literals at ~238, ~249, ~376, ~431, and one in `hud/command_panel.rs` ~301; `Panel::same_but_progress` (~135: a progress's value doesn't rebuild the buttons, it is updated in place).
- **The drawing:** `crates/game/src/hud/command_panel.rs`: `update_command_panel` (~119: the in-place update of the fills, ~131-139; a fill's spawn ~180, `super::progress_bar::{show, spawn}`).
- **The source of a cooldown:** `sc_sim::ability_cooldown::left(object, SpellKey)` (public; `probes.rs` reads it already: R, F and D grey with `Refused(CoolingDown)`), and the spell's total from its def (`SpellDef`'s `cooldown`). The key per command: `CastOn(e)` is `SpellKey::OnUnit(e)`, `PhaseAnchor` is `SpellKey::Anchor`, `CastSelf(e)` is `SpellKey::OnSelf(e)`. Collect it in `Conditions::of` (`command_ui/interface/conditions.rs`) as `refused` is collected, for the recipients (the Psion is ungroupable: one per ActiveGroup).
- **The texts:** `crates/game/src/command_ui/feedback.rs`: `CANNOT_DO_TEXT` (~110), the Scan's `COOLING_DOWN_TEXT` (~159), `unavailable_text(WhyUnavailable)` (~393), `reject_text(Reject)` (~412: only `CoolingDown` has a text of the new rejects; `InStasis`, `Disabled`, `NoAnchor`, `AnchorInFlight`, `TargetDisabled`, `NotQueueable`, `LacksAbility` fall through to `CANNOT_DO_TEXT`), `requires_text` (~475: a leaked-text cache, the model for a text built from a name). `enum WhyUnavailable` is in `conditions.rs` (~112).

## Goal
1. **A cooldown on its button:** `PanelSlot` gets the time left and the total of the slot's ability while it cools down (generic over `SpellKey`: any later unit's spell gets it), none otherwise; drawn as a fill and the whole seconds left (`ceil(left / sc_sim::units::TICKS_PER_SECOND)`), counting down in place like the fills (the value changing doesn't rebuild the buttons). **F while the anchor flies is Phase Shift, which is usable: no cooldown shown on it**; once F is Phase Anchor again, it shows the time left.
2. **The refusal texts** naming the reason: a cooldown names its ability (e.g. "Disable is cooling down": a `WhyUnavailable` variant carrying the `SpellKey`, its text cached as `requires_text` does; the Scan keeps its text); texts for `InStasis`, `Disabled`, `NoAnchor`, `AnchorInFlight`, `TargetDisabled`. Plain words, one short line each; list them in your report (the design gives examples, not these texts).
3. The Psion's panel, the F swap and the greying stay as built.

## Tests
Beside the panel's (`command_ui/interface/tests/psion.rs`) and the HUD's tests:
- after a Disable, R's slot carries its time left, counting down tick by tick, gone when the cooldown ends; the drawn seconds and fill follow in place without the buttons rebuilt;
- after a Phase Anchor, F reads Phase Shift with no cooldown while the anchor flies; after it lands, F is Phase Anchor showing the time left;
- pressing R while it cools down gives the text naming the Disable; in stasis, the stasis text; the other new texts by their rejects (`reject_text`);
- a non-Psion slot (a Build, a Train) carries no cooldown; the panel snapshot (`interface/tests/panels.snapshot.txt`) moves only if it prints the new field (regenerate as its test says, and check the diff).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (if the playtest docs must change, re-bless with `UPDATE_DOCS=1` and revert `docs/playtest/placeholders.md`, which must not change).

## Running beside you
- **M9-R4a** (the replay viewer's seeking: `crates/game/src/front_end*`, `replay*`, `sim_driver.rs`) and a sim phase on the surfacing transport (`crates/sim/src/vision/`, `combat*`, `disable.rs`, `underground.rs`). Keep out of those.

## Commit
One commit, `M8-6a2: a button shows its ability's cooldown; the Psion's refusal texts (0566, 0567, 0573)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim** (no change to `crates/sim`), **looks beyond a plain fill and the seconds**, **QA shots and the Psion's golden** (M8-7), **the AI**.
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: where a slot's cooldown comes from and how it is drawn; F during the flight; the texts (each); the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-7 (what its QA shots should show of the cooldowns and the texts).
