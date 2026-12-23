# Task M20-GS: the Guard and the Grenadier swap their grenades

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the two grenades' tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af3a3b0c2bc494d2e/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sonic_grenade --test emp_grenade 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
The change entry `artifacts/designer/changes/0712-guard-grenadier-grenade-swap.md` (short: read it whole; its Verification is goal 3). The Grenadier carries the EMP Grenade (`factions/syndicate/units/grenadier.md > EMP Grenade`), the Guard the Sonic Grenade (`factions/syndicate/units/guard.md > Sonic Grenade`). Everything else of each grenade goes with it unchanged: its effect, its numbers, the Vault gate, carrying one, the Vault rearm, the throw as a slow projectile bursting where aimed, Concussive Charges enlarging both (`factions/syndicate/structures/chemical_plant.md > Concussive Charges`). Each is thrown within its thrower's own Range. The Disabled sources (`systems/mechanics/disabled.md`) name the Grenadier's EMP Grenade.

## The map
- **The defs**: `crates/sim/src/defs/syndicate/units/guard.rs` holds the EMP Grenade's numbers (`EMP_GRENADE`) and the Guard's `spells`; `grenadier.rs` the Sonic Grenade's and the Grenadier's `spells`; each with a def test (`the_emp_grenade_follows_the_design`, `the_sonic_grenade_follows_the_design`). Move each grenade's numbers and its def test to its new carrier's file, unchanged. `crates/sim/src/defs/syndicate.rs` (the doc of the numbers `AreaAbility::def` reads) and `defs/syndicate/research.rs` (Concussive Charges) name the carriers.
- **The mechanic**: `crates/sim/src/grenades.rs` (its module doc names the carriers), `orders/throw_grenade.rs` (the approach walks into the thrower's ground weapon's Range: nothing carrier-specific, check it stays so), `sim/gate/reject.rs` (the refusals), `testing/commands.rs`, `sim/tests/hash.rs`.
- **The client**: `crates/game/src/command_ui/feedback.rs` (`NO_SONIC_GRENADE_TEXT`, `NO_EMP_GRENADE_TEXT` and their docs: `No EMP grenade` on the Grenadier, `No sonic grenade` on the Guard), `command_ui/interface/commands/table.rs`, `templates/parts.rs`, `command_ui/orders.rs`, the panel tests (`interface/tests.rs`, `tests/syndicate.rs`, `tests/shadebringer.rs`) and the panels' snapshot (`interface/tests/panels.snapshot.txt`, rewritten by `SC_BLESS=1` on its test, then read its diff: only the two R slots move), `combat_effects/grenade_looks_tests.rs`, `psion_looks_tests.rs`, `buffs.rs`; `crates/game/tests/commands/` (`panel.rs`, `queued_casts.rs`, `riot_shield/groups.rs`).
- **The tests**: `crates/sim/tests/sonic_grenade/` (`main.rs`, `refusals.rs`, `spared.rs`, `vault.rs`), `emp_grenade/main.rs`, `rules/sonic_grenade.rs`, `pairings/soak/grenades.rs` and `fight.rs`, `refract/gate.rs`, `cults_research/last_resort.rs`. The goldens `crates/sim/tests/golden/grenade.rs` and `syndicate_grenade.json` (re-recorded by `SC_BLESS=1` on the golden's test).
- `git grep -nE "Guard's EMP|Grenadier's Sonic|EmpGrenade|SonicGrenade"` finds the rest; a comment naming the old carrier is changed with the code.

## Your goals, in this order (one commit of your own, `M20-GS: the Guard and the Grenadier swap their grenades`, amended after each)
1. **The swap in the defs**: the Grenadier's `spells` the EMP Grenade, the Guard's the Sonic Grenade, each grenade's numbers and def test moved with it, unchanged; the def tests green.
2. **Everything that names a carrier**: the module docs, the refusals, the Disabled sources, the client's panels (the Grenadier's R its EMP Grenade, the Guard's R its Sonic Grenade) and greyed tooltips, the panels' snapshot.
3. **The design's checks as tests** (0712's Verification): a Grenadier, its owner owning a Vault, throws an EMP grenade that disables the ground vehicles in its circle and leaves the infantry in it untouched; a Guard throws a sonic grenade that slows the infantry in its circle and leaves the vehicles in it untouched; each walks into its own Range of the point before throwing (the Grenadier's grenade Range, the Guard's Range: each its ground weapon's); each rearms at a Vault. Most exist with the old carrier: move them to the new one and re-derive each distance and tick from the thrower's Range and speed (the terms in the comment).
4. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: re-derive each moved test the same way; re-record a moved golden, its scene checks holding (re-derive a scene check that rested on the old carrier, and say which); any other failure, report it.
5. **Docs**: `docs/architecture/` and `docs/playtest/` lines naming a grenade's carrier.
6. **The checks**, once each at the end: the workspace green (goal 4's command); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the vehicles' silhouettes (on master: it may re-record the Syndicate's goldens too) and the vehicles' turns (another base), and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Commit as soon as your first test passes, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.

## Don't
- **Anything beyond the goals**: the grenades' mechanics or numbers, any other unit or ability, the AI, the design. A golden game only by its re-recording, never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase or task names or history words ("now", "was", "before", "no longer", "swapped"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the swap (files, consts and tests moved); the carrier-naming places changed (sim, client, snapshot); the design's checks (each test's name); every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the docs; the checks; your commit's hash.
