# Task SLqa: The Laser Battery's QA screenshots (a QA pass)

**This is a QA pass. You change no code. Your budget is 30 tool calls, a hard limit.** Each call carries everything read so far, so read little: the one doc below, and nothing else unless a command fails.

## What to show
The Laser Battery is built and merged: the Syndicate's Vehicle Assembly trains it (E, behind an Optics Lab). Mobile, it fires a constant thin red beam at ground targets; deployed, at aircraft. The info panel shows its charge as "Battery a / b".

Take three screenshots into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6sl/`:
1. `a_firing.png`: a mobile Battery firing at a ground target, selected, so that its "Battery a / b" line shows;
2. `b_deployed.png`: a deployed Battery's beam at an aircraft;
3. `c_panel.png`: the Vehicle Assembly selected, its panel showing E (Laser Battery) live.

## How
- **The QA mode** is documented in `docs/architecture/qa-mode.md > QA mode`. Read that section only.
- **Start from the golden** `crates/sim/tests/golden/syndicate_lasers.json`, with `--replay` and `--screenshot <tick>:<path>`. Its key ticks:
  - 401, the Battery trained;
  - 442, it attacks;
  - about 1100, it deploys.
  
  Its scenario is in `crates/sim/tests/golden/syndicate_lasers.rs` (read it with `grep -n 'const\|tick' ...` only if you need other ticks).
- **To select a unit or press a key,** use an input script (`--input-script`, in the same doc). `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6sp/cmds2.json` is a worked example from the Prism's QA. The camera starts at the map's middle, so find the units' pixels by trial: one screenshot first, then aim.
- **If the golden has no aircraft** for shot 2, say so, and take the deployed Battery as it stands.
- **Look at each screenshot yourself** with the Read tool, and retake any that doesn't show what it should.

## Don't
- Don't change any file in the repository, and don't commit.
- Don't run the test suites.

## Report
At most 6 lines: the three files and what each shows; anything that looked wrong in the game (a bug for the Director); and the commands you used, so they can be run again.
