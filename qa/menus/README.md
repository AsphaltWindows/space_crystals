# QA scripts through the menus

Input scripts for `--menu` (`docs/architecture/qa-mode.md`), window 1280x720 (the default). Run each from the repository
root; the shots go to `target/qa-menus/` (never committed; the run creates the folder). A script's run exits by itself after its last step:

    cargo run -- --menu --no-record --input-script qa/menus/<script>.json

(There is no `--offscreen` flag: a QA run with an input script renders offscreen by itself. `--no-record` keeps the
games these scripts start out of `replays/`.)

A step that leaves a game (the playtest menu's Quit, an Arena fight's Edit) takes the run to the main menu or the
setup, where the sim is back at tick 0: the steps after it are written at tick 0, as on the menus, and its own shot
shows the screen it leads to. On the menus, the Arena setup and the editor each step waits a few frames after the last,
so that every click acts.

| Script | Shots |
|---|---|
| `main_menu.json` | `main_menu.png` |
| `custom_game.json` | `custom_game_dropdown`, `_closed`, `_map_picked`, `_started` (the game at tick 8) |
| `replays.json` | `replays_list`, `_viewer_first`, `_seek_far` (tick 300), `_seek_back` (tick 40), `_end` (tick 400) |
| `editor.json` | `editor_open`, `_changed`, `_leave_dialog` (Main Menu over a changed map), `_leave_cancelled`, `_new_map_dialog`, `_changed_again`, `_leave_dialog_again`, `_discarded` (the main menu) |
| `arena.json` | `arena_open`, `_setup` (the Bunker with its two Rocketmen against a Peacekeeper), `_research` (a side's research), `_fight` (tick 100), `_results` (after the fight), `_edit` (Edit after the results: the setup kept) |
| `quit.json` | `quit_playtest_menu`, `quit_main_menu` |

`replays.json` needs at least one replay of 400 ticks in `replays/` (git-ignored; the list shows the newest first and the
script opens its first row). Make three:

    for n in 1 2 3; do cargo run -- --game --record replays/qa_$n.json --headless --exit-at-tick 400; done
