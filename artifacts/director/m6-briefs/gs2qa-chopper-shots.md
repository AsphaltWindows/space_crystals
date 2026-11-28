# Task GS2qa: The Supply Chopper's transport, QA screenshots (a QA pass)

**This is a QA pass. You change no code. Your budget is 30 tool calls, a hard limit.** Each call carries everything read so far, so read little: the one doc below, and nothing else unless a command fails.

## What to show
The GDO's Supply Chopper now carries units: infantry right-clicked onto it make it land, walk in and board. F then a click (Unload All) flies it to the point, lands it, and the passengers come out around it.

Take three screenshots into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6gs2/`:
1. `a_boarding.png`: the Chopper landed, with Peacekeepers walking in, the Chopper selected so that its passengers' pips show;
2. `b_unload_target.png`: the Chopper selected after F, aiming its Unload All at a point;
3. `c_unloaded.png`: the passengers out around the landed Chopper, across the map.

## How
- **The QA mode** is documented in `docs/architecture/qa-mode.md > QA mode`. Read that section only.
- **Start from the golden** `crates/sim/tests/golden/gdo_airlift.json`, with `--replay` and `--screenshot <tick>:<path>`. Its key ticks: FILLED IN AT LAUNCH.
- **To select a unit or press a key,** use an input script (`--input-script`, in the same doc). `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6sl/in.json` is a worked example, run as `cargo run --release -q -- --replay <golden> --fast --input-script <script> --screenshot <tick>:<path>`. The camera starts at the map's middle, so find the units' pixels by trial: one screenshot first, then aim.
- **Look at each screenshot yourself** with the Read tool, and retake any that doesn't show what it should.

## Don't
- Don't change any file in the repository, and don't commit.
- Don't run the test suites.

## Report
At most 6 lines: the three files and what each shows; anything that looked wrong in the game (a bug for the Director); and the commands you used, so they can be run again.
