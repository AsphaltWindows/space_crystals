# Task M8-7: the Psion's golden, its docs, and QA scripts for the Director's shots of M8 (the Psion, queued casts, stasis, the Shield Battery, a surfacing transport)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Keep your context tight**: read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Never open a screenshot (don't Read a PNG): the Director judges the pictures; you check that each file exists and isn't empty.** **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Amend your commit after each step that works.**

## Your first command
Your worktree starts at origin/master (the Psion's abilities, their Shift forms, the stasis's drops all merged). Seed your build cache from an idle one and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a334a9532ef9416f8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
`factions/colonists/units/psion.md` (Disable R, Phase Anchor and Phase Shift F, Preserve D; their numbers), `systems/mechanics/disable.md`, `systems/mechanics/anchored_teleport.md`, `systems/mechanics/stasis.md > Rules`, `systems/mechanics/ability_cooldowns.md`, `systems/mechanics/energy_and_effects.md > Queueing`, `factions/colonists/units/shield_battery.md`.

## Goal
1. **Check the Psion is whole** (no new behaviour): its def has its three abilities (`defs/colonists/units/psion.rs`), its panel R, F (Phase Shift while its anchor flies), D (`crates/game/src/command_ui/interface/templates/parts.rs`); anything missing goes in your report, not fixed.
2. **The golden `colonists_psion`** beside the other Colonists goldens (`crates/sim/tests/golden/colonists.rs`, e.g. `colonists_shield_battery`; their JSON files in `crates/sim/tests/golden/`): a Psion trained (a Bio Portal with a Psionic Amplifier), Disabling an enemy ground vehicle, a Phase Anchor and its Phase Shift, a Preserve with an order queued behind it (dropped), and a melee fight. Bless only the new file (see how the others are written: grep `UPDATE_GOLDEN` or the module docs); **no other golden may move**.
3. **Docs**: the Psion where the Colonists' units are listed (`docs/architecture`: grep "Shield Battery" to find the lists), citing locations only.
4. **QA scripts in `qa/walkthrough/m8/`**, in the form of `qa/walkthrough/m6/` (a `<name>.commands.json` of timed commands and a `<name>.input.json` of input steps and screenshots per scene; its README with each command; see `docs/architecture/qa-mode.md` for `--scenario`, `--commands`, `--input-script`, `--player`), one shot per item, written under the worktree's `target/qa-m8/` (never committed):
   - `psion_panel`: a selected Psion, its panel (R Disable, F Phase Anchor, D Preserve); `psion_cooldowns`: the three cooling down after use;
   - `psion_disable`: the tether to a Disabled enemy tank and the tank's disabled ring;
   - `psion_anchor`: the anchor in flight, F showing Phase Shift; `psion_shift`: the Psion where the anchor was;
   - `psion_preserve`: the stasis shell, with the one "Cannot act in stasis" message for the orders it dropped;
   - `psion_queue`: a Psion given a Move, then Shift+F with a click and Shift+D: its queue's marks;
   - `prayer_mobile_queue`: a Prayer-mobile given a Move, then Shift+R (Inspire: no mark) and Shift+F with a click (Suppress: its mark);
   - `queued_preserve_cooling`: Shift+D on a Psion whose Preserve is cooling down, then its turn: "cooling down" message;
   - `shield_battery`: a selected Shield Battery, its ring and its panel (R Overcharge, F Stasis Shield, D empty);
   - `surfacing_seen`: an enemy's view (`--player 2`) of a Colonists transport surfacing: its burrowed outline (as `crates/sim/tests/transport/on_the_surface.rs` sets one up).
   **Run each once**: each exits by itself and writes every file it names (list them with sizes). A script that can't reach its screen: fix the script; a screen bug: report it with its reproduction, don't fix it.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (the new golden passes; none other moved); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- Maybe **MQ8c** (the playtest guide's M8 section: `docs/playtest/`). Keep out of `docs/playtest/`.

## Commit
One commit, `M8-7: the Psion's golden colonists_psion, its docs, and QA scripts for M8 (qa/walkthrough/m8)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code** beyond the golden's scenario and test lines (a missing piece goes in your report), **the screens**, **the design**.
- **Goldens:** re-bless none but your new one.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`; screenshots never committed.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo or game runs going when you report.

## Report
At most 8 lines: the Psion's check; the golden (what it plays, its file); the docs; each script, whether it ran to its end, its files (sizes); anything found. Then **Handoff**, at most 5 lines, for the Director: the exact commands (from a worktree) and what each shot should show.
