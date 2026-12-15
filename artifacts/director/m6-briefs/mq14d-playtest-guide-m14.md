# Task MQ14d: the playtest guide for M14 (the Colonists' research)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each step needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code; you change docs only, so your checks should compile nothing), in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aec90152fdc42972b/target target && cargo build -p space_crystals --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M14 built the Colonists' research: six buildings (the Fusion Core, the Structural Analyzer, the Exophysics Engine, the Psionic Amplifier, the Navigation Spire, the Relay Array), their three-level lines and their one-offs (the economic ones, the Navigation Spire's Carrier ones, the Relay Array's Low-Latency Control and Wideband Sensors, the Psionic Amplifier's Psion energy, Power Cells, the Stasis Shield's), each unit's own amounts per level, prices in Space Crystals for now; and the Colonists' six infantry forms made Heavy Infantry (36 by 36: tracked vehicles don't crush them; the Slinger's rugged-ground bonus gone). A playtester needs a page that says what to try.

## The design (cite locations, never quote)
`core/tech_and_research.md > Research` (shared rules, tech gates, upgrade stats); `factions/colonists/structures/fusion_core.md`, `structural_analyzer.md`, `exophysics_engine.md`, `psionic_amplifier.md`, `navigation_spire.md`, `relay_array.md` (each `> Research`); each unit's `Upgrades per level` line in `factions/colonists/units/`; `factions/colonists/units/shield_battery.md` (the Stasis Shield, Power Cells), `carrier.md`, `observer.md`, `drone.md`, `transporter.md`, `psion.md`; `systems/units.md` (Heavy Infantry; crushing) and the Colonists' infantry docs (`legionnaire_rifle.md`, `legionnaire_sabre.md`, `slinger_rifle.md`, `slinger_missile.md`, `psion.md`). The keys: `docs/playtest/controls.md` (grep `^#### ` and the name).

## Goal
1. **`docs/playtest/m14.md`**, in the form of `docs/playtest/m11.md`: its "Starting a playtest" (copy m11's, factions `colonists` against another) and "Not in M14" sections, then one section per thing to try, each giving what to do, the keys, what to see (numbers from the design: a stat before and after, a time), and the design's locations:
   - the research buildings: their panels, a line's three levels in order (each refused before the one below completes, and what else each needs), a technology's effect on a unit (say a Rifle Legionnaire's hit, 10, 11, 12, 13 over Energy Weapons' levels), research permanent and shared;
   - each one-off: what it does and how to see it (the Stasis Shield: the Shield Battery's F refused before it, cast after; Low-Latency Control; Wideband Sensors; Power Cells; the Psion's energy; the Navigation Spire's and the economic ones);
   - the Heavy Infantry: a tracked vehicle driving through Colonists infantry crushes none, Light Infantry it does; a Slinger on Rugged ground takes the same hit as on open ground.

   "Not in M14" lists what the design leaves open or for later: the prices in Essence, Flux and Alloys wait on the numbers pass (everything costs Space Crystals for now); the computer players don't research.
2. **Don't edit** the index (`docs/playtest/README.md`; the Director adds the three new pages to it) or the generated parts (`controls.md`, `placeholders.md`).
3. **No question numbers, change-entry numbers or paths to change entries** anywhere in the page; cite design locations only.

## Checks, once each at the end
`cargo test -p space_crystals --test game playtest_docs`; `cargo test --workspace --test sim_game design_citations`; `git status` shows only `docs/playtest/m14.md`.

## Running beside you
**MQ12d** (`docs/playtest/m12.md`) and **MQ13d** (`docs/playtest/m13.md`), the same task for the Syndicate and the Cults; **M15-PB** being merged. Yours is `docs/playtest/m14.md` only.

## Commit
One commit, `MQ14d: the playtest guide for M14`, amended as you go. Its message ends with:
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
