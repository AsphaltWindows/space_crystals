# Task GL1: a thin glow keeps the owner's colour

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Art Director's hand-off `artifacts/art_director/handoffs/0016-glow-edges-lift-to-white.md` (read it whole; it is a request to the client). A thin `TeamColorGlow` part (a 1–2 px light band) reads pale: red reads salmon, blue pale blue. At a pixel only partly covered by the glow, the shader mixes the owner's colour with the colour sheet's own colour there, and that already holds the glow's own white.

The Director's call: **the shader removes the glow's own contribution before mixing**, so nothing is rendered again. The colour sheet's pixel is the average of its covered sub-pixels in linear light (`artifacts/director/art/contract.md > The sprites`, the `<part>.png` item), and the mask's blue is the glow's share of them. So, per pixel, with `g` the glow's share and `G` the glow surface's own colour on the colour sheet:
- what lies beside the glow is `(rgb − g·G) ÷ (1 − g)`;
- the team colour's share within that part is the mask's red share ÷ (1 − g);
- the pixel is that part, tinted, mixed with the owner's colour by `g`.

A fully covered glow pixel (`g` = 1) stays the owner's colour exactly; a pixel with no glow is unchanged. Guard the division near `g` = 1, and clamp to the colour's range.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the client's sprite tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af20ee2fc320b3732/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo test --workspace --test game sprites 2>&1 | grep -E '^error|^test .* FAILED|^test result' > target/gl1_base.txt`

## The map
- `crates/game/src/sprites/sprite.wesl`: `fragment` (~46); the mixing at ~66 to 71 (`rgb`, `share`, `tint`, `glow`).
- `crates/game/src/sprites/material.rs`, `draw.rs`, `format.rs`: the material, its uniforms, the sheet and mask formats.
- What the render tool writes for a `TeamColorGlow` sub-pixel on the colour sheet (`G`): `tools/render/render_tool/scene.py`, `glow_surface` (~252 onwards). Find its value in linear light, don't assume it.
- The client's fixture sprites: `crates/game/tests/fixtures/sprites/` (a Raptor hull and turret). `cargo run -- --help` lists the options for a screenshot (`--sprites`, `--screenshot <tick>:<path>`, a scenario or input script).
- `crates/game/tests` is one program, `game` (its files are modules of it); `crates/game` unit tests: `--lib --bins`.

## Your goals, in this order (one commit of your own, `GL1: a thin glow keeps the owner's colour`, amended after each)
1. **The base**: your first command's output.
2. **The shader**, as above. Its comment says what it does and cites the contract's location; no numbers from the hand-off.
3. **Tests**:
   - test what runs without a GPU. If the mixing has no CPU counterpart, give it one, a small function the tests use, and say in the shader's comment that the two must agree. Cases: a fully covered glow pixel gives the owner's colour; a pixel without glow is unchanged; a half-covered red glow pixel over a dark grey gives a dark red, not a pink (state the values);
   - then **one screenshot before and one after** of a red player's sprite with a thin `TeamColorGlow` part, at 1080p. If no fixture has a glow part, add a small fixture under `crates/game/tests/fixtures/sprites/` whose mask's blue covers a band 1 to 2 px wide, partly at its edges. Report the band's edge pixels' values before and after.
4. **The contract's reading**: if `artifacts/director/art/contract.md` needs a line on how the client reads a partly covered glow pixel, don't edit it: put the line you propose in your report.
5. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: RI1 (round infantry: every infantry kind round; it touches the defs, combat, movement and every golden) and RV1 (the Reverse order's planning and the scrape rule for blocked turns: movement, tracked vehicles); neither touches the sprites. The Director merges. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3 and amend after each goal after it. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the glow's mixing**: the render tool, the shadows, the team tint's own rule, the sim.
- **Comments**: no question numbers, hand-off or change-entry numbers, task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`, `art/` or `tools/render/`. Commit no screenshot.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs or the game running when you report.

## Report
At most 8 lines:
- the base;
- `G` as the render tool writes it, and the shader as built;
- the tests and their values;
- the screenshots' edge pixels before and after, and their paths in your `target/`;
- any contract line you propose;
- the checks;
- your commit's hash.
