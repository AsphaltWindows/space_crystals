# QA scripts through the menus

Input scripts for `--menu` (`docs/architecture/qa-mode.md`), window 1280x720 (the default). Run each from the repository
root; the shots go to `target/qa-menus/` (never committed), a folder the script's run does not create:

    mkdir -p target/qa-menus
    cargo run -- --menu --no-record --input-script qa/menus/<script>.json

(There is no `--offscreen` flag: a QA run with an input script renders offscreen by itself. `--no-record` keeps the
games these scripts start out of `replays/`.)

| Script | Shots |
|---|---|
| `main_menu.json` | `main_menu.png` |
| `custom_game.json` | `custom_game_dropdown`, `_closed`, `_map_picked`, `_started` (the game at tick 8) |
| `replays.json` | `replays_list`, `_viewer_first`, `_seek_far` (tick 300), `_seek_back` (tick 40), `_end` (tick 400) |
| `editor.json` | `editor_open`, `_changed`, `_new_map_dialog`, `_new_map_closed` |
| `quit.json` | `quit_playtest_menu`, `quit_main_menu` |

`replays.json` needs at least one replay of 400 ticks in `replays/` (git-ignored; the list shows the newest first and the
script opens its first row). Make three:

    for n in 1 2 3; do cargo run -- --game --record replays/qa_$n.json --headless --exit-at-tick 400; done

`quit.json` ends by clicking Exit on the main menu: after Quit the sim stays at tick 0, so the run's default exit tick
(the script's largest step tick) is never reached.

Not reachable by script: the editor's toolbar and dialog buttons (Main Menu, the leaving dialog's Save, Discard and
Cancel) are bevy_ui buttons, which the injected cursor does not press, so the leaving dialog is not scripted.
