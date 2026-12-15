# Task MQ12d: the playtest guide for M12 (the Syndicate's research)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each step needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code; you change docs only, so your checks should compile nothing), in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aec90152fdc42972b/target target && cargo build -p space_crystals --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M12 built the Syndicate's research: its five research buildings' technologies (the Optics Lab, the Chemical Plant, the Forge, the Null Chamber, the Orbital Command), the weapon and armour lines' later levels gated by Tunnel tiers, each unit's own amounts per level; the **Disabled** state and the **EMP Grenade** that causes it; **Refract** (the Shadebringer's and the Phantom's D, cast on its network); the Laser Battery's base damage. A playtester needs a page that says what to try.

## The design (cite locations, never quote)
`core/tech_and_research.md > Research` (shared rules, tech gates, upgrade stats); `factions/syndicate/structures/optics_lab.md`, `chemical_plant.md`, `forge.md`, `null_chamber.md`, `orbital_command.md` (each `> Research`); each unit's `Upgrades per level` line in `factions/syndicate/units/`; `systems/mechanics/disabled.md`; the EMP Grenade in `factions/syndicate/units/guard.md`, `factions/syndicate/structures/vault.md` and `systems/controls/hud.md` (grep `EMP`); Refract in `factions/syndicate/units/shadebringer.md > Refract` and `phantom.md`; `factions/syndicate/units/laser_battery.md > Attack`. The keys: `docs/playtest/controls.md` (grep `^#### ` and the name).

## Goal
1. **`docs/playtest/m12.md`**, in the form of `docs/playtest/m11.md`: its "Starting a playtest" (copy m11's, factions `syndicate` against another) and "Not in M12" sections, then one section per thing to try, each giving what to do, the keys, what to see (numbers from the design: a stat before and after, a time), and the design's locations:
   - the research buildings: their panels, a line's levels and what each needs (the Tunnel tiers), a technology's effect on a unit (say a Guard's hit before and after Laser Weapons 1), research permanent and shared by every building of the kind;
   - each one-off: what it does and how to see it;
   - the EMP Grenade: who throws it and how, the vehicles Disabled and for how long, what a Disabled unit can't do, the refusals (no technology, no grenade), the rearm;
   - Refract: D on the Shadebringer and the Phantom, refused before its technology, the refracted unit hidden from the enemy, its network, the cooldown.

   "Not in M12" lists what the design leaves open or for later: research prices are placeholders until the numbers pass; Refract isn't on the Assault Bike's and the Specter's panels yet (the design hasn't placed its key there); the computer players don't research.
2. **Don't edit** the index (`docs/playtest/README.md`; the Director adds the three new pages to it) or the generated parts (`controls.md`, `placeholders.md`).
3. **No question numbers, change-entry numbers or paths to change entries** anywhere in the page; cite design locations only.

## Checks, once each at the end
`cargo test -p space_crystals --test game playtest_docs`; `cargo test --workspace --test sim_game design_citations`; `git status` shows only `docs/playtest/m12.md`.

## Running beside you
**MQ13d** (`docs/playtest/m13.md`) and **MQ14d** (`docs/playtest/m14.md`), the same task for the Cults and the Colonists; **M15-PB** being merged. Yours is `docs/playtest/m12.md` only.

## Commit
One commit, `MQ12d: the playtest guide for M12`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Docs only. A behaviour that seems wrong: say so in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines: the page's sections; anything the design and the client's keys disagree on; the checks.
