# Task M8-CA4b: the Carrier's QA scenes (scripted screenshots for the Director)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); grep a run's log, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. Amend after each step that works. **Don't judge the screenshots' content yourself: the Director looks at every one.** You check only that each was written and that its scene's log has no error.

## Your first command
Your worktree starts at origin/master (the Carrier whole, sim and client). Seed your build cache from an idle one (built at master's code, the client included) and build the client, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acb2de54ba1cc0726/target target && cargo build -p space_crystals -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## As built
- **The QA scripts**: `qa/walkthrough/m8/`: `README.md` (how a scene runs, its table of scenes and shots), `gen.py` (writes each scene's `<scene>.commands.json`, timed debug commands and spawns, and `<scene>.input.json`, input steps; its helpers `scr`, `sc`, `away`, `rclick`, `shift_key`, `hold_shift`, and the Psion's scenes as the model), `run.sh` (runs them all, or `SCENES=<regex>`; screenshots into `target/qa-m8/`, never committed; each scene's log and `<scene>.state.json`). The flags: `docs/architecture/qa-mode.md > QA mode`.
- **The Carrier's client, and setups to copy** (from its tests):
  - the passenger pips with one hurt and one Charged Talon: `a_carriers_pips_*` in `crates/game/tests/combat/carrier.rs`;
  - F awaiting a target: `carrier_game(true)` in `crates/game/tests/commands/carrier_ui.rs`;
  - a Star Portal rallied on a Carrier: the rally test in `crates/game/tests/combat/carrier.rs` (its tile spawn and `SetRally`);
  - W greyed then ready: `crates/game/src/command_ui/interface/tests/carrier.rs`.

## Goal
1. **Scenes in `gen.py`**, each a few seconds, factions `colonists,gdo`, shot ticks chosen so the moment is on screen:
   - `carrier_panel`: a Carrier selected with Talons aboard; its panel (Q, E, S, X, F Launch Talons; no attack commands), its pips, its aura's ring.
   - `carrier_pips`: two Talons aboard, one hurt, one Charged: the pips' health and the Charged mark.
   - `carrier_target`: F pressed with an enemy Raptor in view, the pointer over it (the Attack pointer).
   - `carrier_launch`: Launch Talons on the Raptor: two or three shots during the stream (one Talon every 8 frames), then the Talons attacking.
   - `carrier_empty`: F on an empty Carrier: greyed, its refusal shown when pressed.
   - `star_portal_w`: a Star Portal selected without a Navigation Spire (W greyed, its reason), then with one (W ready).
   - `carrier_rally`: a Star Portal selected with its rally on a Carrier (the marker on the Carrier); a Talon trained and delivered aboard (the pips filling).
   - `carrier_destroyed`: a loaded Carrier destroyed (a debug command if the scripts have one): the Talons thrown out where it was.
2. **`README.md`'s table** gets a row for each (factions, shots, what each shows), as the others.
3. **Run them** (`SCENES='carrier|star_portal_w' qa/walkthrough/m8/run.sh`): each shot written, no error in any log. A scene whose log shows an error or whose shot is missing: fix the scene (its setup or ticks), not the game. If the game seems wrong, describe what the log says in your report.

## Checks, once each at the end
`cargo test -p space_crystals --no-fail-fast` (the QA scripts' own tests, if any, among them); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M8-CA4a4** (the Carrier's soak arm and invariant N2), and the Director's gate on the Carrier's golden. Keep out of `crates/sim/`.

## Commit
One commit, `M8-CA4b: the Carrier's QA scenes (qa/walkthrough/m8)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
The shots stay out of the commit (`target/`). When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The game's code** (sim or client): a scene that shows a bug is a finding for the report, not a fix. **The design**, the goldens, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave runs going when you report.

## Report
At most 6 lines: the scenes and, for each, its shots' absolute paths (in your worktree's `target/qa-m8/`) with what each should show; anything a log showed; the checks (each, green or not).
