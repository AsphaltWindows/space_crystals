# Task MQ8c: the playtest guide's M8 section (the Psion, queued abilities, the stasis's new rule, the Shield Battery's aura), and M7's stale pages brought up to date

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments (here: docs cite locations, never quote the design), context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **Keep your context tight**: read sections, not whole files (`grep -n '^#'`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered. Start no timers or sleeps of your own. Amend your commit after each page.

## Your first command
Your worktree starts at origin/master. Bring in M8-RA (the Shield Regeneration Aura; its gate running; it edits `docs/playtest/m7.md`) unless master has it by now, seed your build cache from an idle one, and build, in the background:
`(git log --format=%s -40 | grep -q '^M8-RA:' || git cherry-pick 4b247f49) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a334a9532ef9416f8/target target && cargo build --workspace -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What M8 built (merged; the design is the source: cite it)
- **The Psion** (`factions/colonists/units/psion.md`): the Bio Portal's, with a Psionic Amplifier; melee; **R Disable** (a tether on an enemy ground vehicle: `systems/mechanics/disable.md`), **F Phase Anchor**, then **F Phase Shift** while the anchor flies (`systems/mechanics/anchored_teleport.md`), **D Preserve** (itself in stasis: `systems/mechanics/stasis.md`); each on its own cooldown (`systems/mechanics/ability_cooldowns.md`); not Groupable (one press, one caster: `systems/mechanics/energy_and_effects.md > Energy pools`).
- **Shift-queueing abilities** (`systems/mechanics/energy_and_effects.md > Queueing`): every unit ability queues with Shift unless its doc says not; energy and cooldown judged at its turn, a step that fails then dropped with its refusal's message (e.g. "cooling down", "Not enough energy"); Shift on a cast greyed only for cooldown or energy still queues it; mode switches and drain toggles (Weapon Conversion, Riot Shield, Sludge, Cover; Amplify) are used at once; buildings have no queue. An Inspire step shows no mark; a Suppress step its point's.
- **Stasis drops orders** (`systems/mechanics/stasis.md > Rules`, design change 0584): every stasis (Preserve, queued or pressed; a Stasis Shield, own or enemy) drops the unit's orders with one "Cannot act in stasis" message; orders given to it during stasis are refused; idle when it ends; modes, processes under way and toggles kept.
- **The Shield Battery's Regeneration Field** (`factions/colonists/units/shield_battery.md > Regeneration Field`, `systems/mechanics/shield_regeneration_aura.md`): passive, always on, no key (its D is empty), +2/s to its owner's **ground units and buildings** within its radius (not aircraft); one bonus at most under several. Overcharge (R) and Stasis Shield (F) queue with Shift.
- QA scripts for the same scenes are being written beside you (`qa/walkthrough/m8/`); not yours.

## Goal
1. **`docs/playtest/m8.md`**, in the form of `m7.md` (its "Starting a playtest", "Not in M8", then one section per thing to try: what to do, the keys, what to see, the design's locations); the Psion (train it, each ability, cooldowns, the tether's and the anchor's rules as the design gives them), Shift-queueing (a few sequences to try, the drops' messages, what Shift does on a mode switch and on a building), stasis (Preserve with orders queued, a Stasis Shield on an attack-moving enemy, ordering a unit in stasis), the Battery's aura (ground units and buildings, not aircraft). Starting commands from `m7.md`'s (e.g. `cargo run -- --game --factions colonists,gdo`; check `docs/architecture/qa-mode.md` for flags). Link it from `docs/playtest/README.md` as the others are.
2. **`docs/playtest/m7.md` brought up to date**: the Shield Battery's section (the Field is no longer a toggle on D: passive, no key, ground units and buildings only), the stasis section (orders dropped, not resumed; an attack under way abandoned; orders in stasis refused), and anything else there that M8's changes made wrong (grep "toggle", "stasis", "Field", "resume").
3. **The checks**: `cargo test -p space_crystals --test game playtest_docs` (if a doc test lists the pages or generates parts, follow it; re-bless with `UPDATE_DOCS=1` only what must change; revert `docs/playtest/placeholders.md` if it changes) and `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M8-7** (the Psion's golden, `docs/architecture` lists, `qa/walkthrough/m8/`). Keep out of `docs/architecture/` and `qa/`.

## Commit
One commit, `MQ8c: the playtest guide's M8 section; M7's pages brought up to date (the Battery's aura, the stasis's drops)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code**, **the design** (a gap or a contradiction between the design and what the game does goes in your report), `docs/architecture/`, `qa/`.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the new page's sections; what changed in `m7.md`; the checks (green or not); anything found.
