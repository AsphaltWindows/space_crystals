# Task CPqa: The Cults' Pilgrim, QA screenshots (a QA pass)

**This is a QA pass. You change no code. Your budget is 30 tool calls, a hard limit.** Each call carries everything read so far, so read little: the one doc below, and nothing else unless a command fails.

## What to show
The Cults' Pilgrim is a glider transport. The Airstrip trains it with W, from two Recruits. Infantry walk to it while it is landed and board. R (Paradrop) drops them one by one over a point, each falling under a parachute. It lands on its Airstrip's runway after lining up.

Take four screenshots into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6cpqa/`:
1. `a_airstrip_w.png`: the Airstrip selected, its panel's W live (a Scrap Hangar stands, and the pool holds 2 Recruits);
2. `b_boarding.png`: the Pilgrim landed, with Militants walking to it, the Pilgrim selected so that its passengers' pips show;
3. `c_parachutes.png`: the Drop over its point, the falling passengers under their canopies in a line;
4. `d_lining_up.png`: the Pilgrim lining up with its Airstrip's runway to land.

## How
- **The QA mode** is documented in `docs/architecture/qa-mode.md > QA mode`. Read that section only.
- **Start from the golden** `crates/sim/tests/golden/cults_pilgrim.json`, with `--replay` and `--screenshot <tick>:<path>`. Its key ticks, from CP2's handoff: built landed and boarding near tick 1000; the Drop over (8, 9) from tick 1476 to 1524; lining up and landing again from tick 2100 to 2300. Try a few ticks in each window, and keep the clearest shot.
- **The Airstrip's W** isn't in the golden's scene: the scene of `crates/sim/tests/pilgrim_entity/main.rs` builds it. Stage the same in the QA mode (its doc says how to set up a scene). If the QA mode can't, say so in your report and skip shot 1.
- **To select a unit or press a key,** use an input script (`--input-script`, in the same doc). `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6sl/in.json` is a worked example, run as `cargo run --release -q -- --replay <golden> --fast --input-script <script> --screenshot <tick>:<path>`.
- **Look at each screenshot yourself** with the Read tool, and retake any that doesn't show what it should.

## Don't
- Don't change any file in the repository, and don't commit.
- Don't run the test suites.

## Report
At most 6 lines:
- the four files, and what each shows;
- anything that looked wrong in the game: a bug for the Director;
- the commands you used, so they can be run again.
