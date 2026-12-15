# Task MQ13d: the playtest guide for M13 (the Cults' research)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each step needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code; you change docs only, so your checks should compile nothing), in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aec90152fdc42972b/target target && cargo build -p space_crystals --tests -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M13 built the Cults' research: **staffed by Recruits** (no progress without one inside, faster with more, paused when they leave); the Gunworks (Gun Tuning's three levels, Long Barrels), the Grease Pit (its armour lines, the Blight Payload, Last Resort), the Scrap Hangar (Second Chance, Reliable Frames), the Temple's research (its Augmentation lines, Enhanced Constitution and Improved Metabolism, to a third level; its one-offs Fervor and Empowerment); no research in the producers; the Chop Shop renamed Junkyard, the Machine Shop Grease Pit. A playtester needs a page that says what to try.

## The design (cite locations, never quote)
`core/tech_and_research.md > Research` (shared rules, tech gates, upgrade stats; `> Faction Exceptions`: the Cults' staffing); `factions/cults/structures/gunworks.md`, `grease_pit.md`, `scrap_hangar.md`, `temple.md`, `shrine.md`, `junkyard.md`; each unit's `Upgrades per level` line in `factions/cults/units/`; `systems/mechanics/blight.md` and `factions/cults/units/hand_of_heaven.md` (the Blight Payload); `systems/mechanics/suicide_charge.md`, `factions/cults/units/seeker.md` and `sparrow.md` (Last Resort); `factions/cults/units/disciple.md`, `prayer_mobile.md`, `systems/mechanics/energy_and_effects.md`, `systems/mechanics/hp_restoration.md` (Fervor, Empowerment); `factions/cults/augmentation.md`. The keys: `docs/playtest/controls.md` (grep `^#### ` and the name).

## Goal
1. **`docs/playtest/m13.md`**, in the form of `docs/playtest/m11.md`: its "Starting a playtest" (copy m11's, factions `cults` against another) and "Not in M13" sections, then one section per thing to try, each giving what to do, the keys, what to see (numbers from the design: a stat before and after, a time), and the design's locations:
   - staffed research: a Gunworks with research queued and no Recruit inside (no progress), Recruits entering (its staff in the InfoPanel, the progress faster with more), one released (slower), all gone (paused, not lost);
   - the research buildings: their panels, a line's levels and what each needs, a technology's effect on a unit (say a Militant's hit before and after Gun Tuning 1), research permanent and shared;
   - each one-off: what it does and how to see it (the Blight Payload on the Hand of Heaven, Last Resort's F on the Seeker and the Sparrow, Second Chance, Reliable Frames, the Temple's two);
   - the renames: the Junkyard and the Grease Pit in the build menu.

   "Not in M13" lists what the design leaves open or for later: research prices are placeholders until the numbers pass; the computer players don't research.
2. **Don't edit** the index (`docs/playtest/README.md`; the Director adds the three new pages to it) or the generated parts (`controls.md`, `placeholders.md`).
3. **No question numbers, change-entry numbers or paths to change entries** anywhere in the page; cite design locations only.

## Checks, once each at the end
`cargo test -p space_crystals --test game playtest_docs`; `cargo test --workspace --test sim_game design_citations`; `git status` shows only `docs/playtest/m13.md`.

## Running beside you
**MQ12d** (`docs/playtest/m12.md`) and **MQ14d** (`docs/playtest/m14.md`), the same task for the Syndicate and the Colonists; **M15-PB** being merged. Yours is `docs/playtest/m13.md` only.

## Commit
One commit, `MQ13d: the playtest guide for M13`, amended as you go. Its message ends with:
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
