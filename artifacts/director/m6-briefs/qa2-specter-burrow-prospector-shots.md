# Task QA2: The shots owed for the Specter, the burrowing and the Prospector

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.**

You take QA screenshots of three slices that are merged, look at each yourself, and report what is right, what is wrong (bugs for the Director), and which looks are missing (questions for the Designer). You change no code: if something is broken, report it.

## Start
- **Take the code:** your worktree is fresh from master, which has the Specter's golden and the burrowing. The Prospector's client (GPb) is in the Director's gate, so `git reset --hard worktree-agent-ad17a586811cc711c`: master plus ST2c and GPb.

## How
- **QA mode:** read `docs/architecture/qa-mode.md > QA mode`, all of it: its flags, `--commands` (debug spawns at tick 1, orders from tick 2), `--input-script` (keys, clicks, the cursor), `--player`, `--dump-state`.
- **Build once:** `cargo build --release -q`, then run `target/release/space_crystals` directly. Each run is then quick. Use `--fast` with `--replay`.
- **A replay** (`--replay crates/sim/tests/golden/<name>.json`) plays a golden game. Selecting works in one. Keys that give commands don't: the command input doesn't run during a playback.
- **A live game** (`--scenario` or `--map`, with `--commands` and `--input-script`) runs the command input, so its keys and clicks give orders.
- **Your worked example** is QA1's input script, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6qa1/mine_sel.json`, with a click that selects.
- **Look at every shot** with the Read tool, and retake one that doesn't show what it should (the camera, the tick, the selection).
- The shots go into `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m6qa2/`.

## The shots
1. **The Specter,** from the golden `syndicate_specter`. Its Specter is id 4, its Tunnel id 1, its target (a Militant) id 5, and a Guard id 6. The source is `crates/sim/tests/golden/syndicate_specter.rs`.
   - `specter_bomb.png`: the bomb falling, between its release at tick 25 and its landing at 49;
   - `specter_door.png`: the Specter over the Tunnel's air door, descending (ticks 245 to 268);
   - `specter_rearmed.png`: the Specter out again (from tick 429), selected, its panel and info showing it armed.
2. **The burrowing,** from the golden `syndicate_burrow`. Its source is `crates/sim/tests/golden/syndicate_burrow.rs`; find the surfacing's and the unload's ticks there, or with `--dump-state`.
   - **The scene:** a 40×24 map, with a plateau inside a cliff ring on tiles (26,6)–(34,15). The Transport (id 1) carries two Guards and burrows at tick 200. It drives under player 2's Factory at tile (12,8), surfaces at (1952,640) and unloads. Player 2's Peacekeeper (id 5) watches the start.
   - `burrow_owner.png`: player 1's view while it drives underground, showing it (`STB`);
   - `burrow_enemy.png`: player 2's view (`--player 2`) at the same tick, the camera on the Transport's spot: nothing is shown;
   - `surfacing.png`: the Transport surfacing on the plateau, and how the surfacing shows;
   - `unloaded.png`: the two Guards out on the plateau.
3. **The Prospector,** in a live game. GPb's scene is in `crates/game/tests/commands/construction/prospector_deploy.rs`: the construction scenario, with two Prospectors at tiles (22,19) and (25,19). Spawn them with `--commands` debug spawns.
   - `prospector_ghost_green.png`: one Prospector selected, R pressed, the cursor on tile (27,15): a green ghost;
   - `prospector_ghost_red.png`: the same over the Deployment Center at (21,12): red. Then over the water at (17,10): red too;
   - `prospector_deploying.png`: after a click on the green site, the Prospector there, deploying;
   - `outpost_build_area.png`: after the Outpost is complete, a constructor selected and its R pressed: the build-area overlay reaches around the Outpost.
   - **Caution** (from GPb): keep clicks above about tile y=20. Below that the cursor is on the HUD and nothing registers.

## What to check
- **Each shot shows what its name says.**
- **Bugs:** anything wrong, such as an enemy that sees the burrowed Transport, a ghost green on the Deployment Center, or a panel that is wrong. Give the shot and the tick.
- **Missing looks:** a part that can't be seen because nothing draws it, such as the bomb in flight, the descent or the surfacing. Report it; don't build one.

## Don't
- Change no code, and don't edit anything under `artifacts/`. Commit nothing.

## Report
At most 8 lines:
- each shot: its path, and what it shows;
- the bugs, each with its shot and tick;
- the missing looks;
- the shots you couldn't take, and why.
