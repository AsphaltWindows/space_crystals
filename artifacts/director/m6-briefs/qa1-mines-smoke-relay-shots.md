# Task QA1: Screenshots of the mines, the smoke, the Relay and the Airstrip (a QA pass)

**This is a QA pass. You change no code. Your budget is 55 tool calls, a hard limit.** Each call carries everything read so far, so read little: the one doc section below, and nothing else unless a command fails. If you run short, take the shots in the order below and report which are left.

## How
- **The QA mode** is documented in `docs/architecture/qa-mode.md > QA mode`. Read that section only.
- A run is `cargo run --release -q -- --replay <golden> --fast --input-script <script> --screenshot <tick>:<path>`. Add `--player 2` for player 2's view, and `--dump-state <path>` to read the objects at a tick.
- `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6cpqa/sel.json` is a worked input script: a middle-drag that pans the camera, then left clicks that select. The camera starts at the map's middle, so find pixels by trial: one screenshot first, then aim.
- **One cargo command at a time:** the machine is shared. The first release build takes several minutes; give it a timeout of 20 minutes.
- **Look at each screenshot yourself** with the Read tool, and retake any that doesn't show what it should.
- Save every shot into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6qa1/`.

## The shots

**1. The Twister's mines**, from the golden `crates/sim/tests/golden/gdo_mines.json`.
- **The scene:** player 1 has a Twister at tile (8, 8). It lays a mine at tile (14, 8) at tick 1, then drives north. Player 2's Recruit starts 14 tiles east and walks west across the mine from tick 240. It sets the mine off, and the mine blasts 8 ticks later.
- **Find the tick** it is set off: `--dump-state` at a few ticks, and look for the mine's `fuse`.
- **Shots:**
  1. `mine_owner.png`: player 1's view of the mine on the ground, a small octagon, before tick 240;
  2. `mine_enemy.png`: the same tick in player 2's view (`--player 2`), where the mine isn't drawn;
  3. `mine_fused.png`: player 1's view between the set-off and the blast, where the mine is red;
  4. `mine_selected.png`: player 1, the mine selected by a click. Say what the info panel shows (its name and HP), and that its command panel is empty.

**2. The Shadebringer's smoke**, from the golden `crates/sim/tests/golden/syndicate_smoke.json`.
- **The scene:** player 1's Shadebringer drives east along y = 768 su with its Cover on from tick 2 to tick 150, laying a wall of smoke. Player 1's Guard stands south of that line. Player 2's Peacekeeper at (800, 618) su, north of the line, saw the Guard before the wall.
- **Shots:**
  1. `smoke_enemy.png`: player 2's view near tick 100. It shows the grey wall, the fog behind it, and the Guard hidden or half hidden.
  2. `smoke_owner.png`: player 1's view at the same tick. It shows the Shadebringer and the Guard, with the smoke drawn over them.

**3. The Relay** (SRb's three), from the golden `crates/sim/tests/golden/syndicate_relay.json`.
- **The scene:** the replay ends at tick 90. The Relay is given at tick 2 and Prism 4 is removed at tick 60, so shoot near tick 45.
- **Selecting:** after a +120 x pan (a middle drag), a box from (40, 300) to (200, 540) selects both Batteries. In CF1's probe, C (Relay) didn't take effect: check the cursor's place and the tick.
- **Shots:**
  1. `relay_highlights.png`: both deployed Batteries selected, then C pressed, so that the Prisms they can reach are ringed. Pan so that the Batteries and the chain are both on screen.
  2. `relay_battery_panel.png`: a relaying Battery selected. Its panel shows Halt (Stop Relaying), Relay and Amplify.
  3. `relay_armed_prism.png`: the armed Prism, the chain's last, selected. Its panel shows A, Attack.

**4. The Airstrip**, from the golden `crates/sim/tests/golden/cults_pilgrim.json`.
- **The shot:** `airstrip_pilgrim.png`. Run `sel.json`'s first steps: the Airstrip is selected at tick 100 (cursor 914, 287). Then press Q. The Pilgrim's W ("Build Pilgrim") is inside the Plain kind's menu, so the top level doesn't show it.
- Say whether W is live or greyed, and its reason if it is greyed.

## Don't
- Don't change any file in the repository, and don't commit.
- Don't run the test suites.

## Report
At most 8 lines:
- each file and what it shows;
- anything that looked wrong in the game: a bug for the Director;
- the shots you couldn't take, and why;
- where your input scripts are, so the shots can be taken again.
