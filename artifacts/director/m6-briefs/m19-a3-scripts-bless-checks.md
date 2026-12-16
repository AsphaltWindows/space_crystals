# Task M19-A3: infantry toughness: the golden scripts left, the re-recording, the checks (finishing M19-A)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code but for the last edits) and build, in the background:
`git cherry-pick de8b037fc && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a2b3cadf1acfdb0bb/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > Infantry relationships > Toughness`; each unit's own doc (MaxHP, MaxShields, PointArmor, FullArmor, and its armour upgrade): `factions/gdo/units/peacekeeper.md`, `rocketman.md`; `factions/syndicate/units/agent.md`, `grenadier.md`, `guard.md`; `factions/colonists/units/legionnaire_sabre.md`, `legionnaire_rifle.md`, `slinger_missile.md`, `slinger_rifle.md`; `factions/cults/units/recruit.md`, `militant.md`, `gunner.md`. What a settled number is: `design/README.md` (Numbers are placeholders). Read only those lines (`grep -n 'MaxHP\|MaxShields\|Armor\|armour' <doc>`).

## The values (all settled: balance values to playtest; never change one to make a test pass)
| Unit | def | MaxHP | MaxShields | armour (Point / Full) |
|---|---|---|---|---|
| Peacekeeper | `crates/sim/src/defs/gdo/units/peacekeeper.rs` | 50 to **75** | none | 1 / 1 |
| Rocketman | `defs/gdo/units/rocketman.rs` | 45 to **55** | none | 1 / 1 to **0 / 0** |
| Agent | `defs/syndicate/units/agent.rs` | 75 to **100** | none | 1 / 1 to **0 / 0** |
| Grenadier | `defs/syndicate/units/grenadier.rs` | 70 to **100** | none | 1 / 1 to **0 / 0** |
| Guard | `defs/syndicate/units/guard.rs` | 80 to **120** | none | 1 / 1 |
| Legionnaire, both forms | `defs/colonists/units/sabre_legionnaire.rs`, `rifle_legionnaire.rs` | 70 to **80** | 10 to **15** | 0 / 0 |
| Slinger, both forms | `defs/colonists/units/slinger_missile.rs` (`SLINGER_DEF`; the Rifle's def takes it) | 40 to **80** | 20 to **15** | 0 / 0 |
| Recruit, Militant, Gunner | `defs/cults/units/` | 45 (as is) | none | 0 / 0 (as is) |
A def built from one of these (`grep -rn '\.\.PEACEKEEPER\|\.\.GUARD\|\.\.AGENT' crates/sim/src/defs | head`; say the Shielded Peacekeeper) takes its numbers as its doc says. The armour upgrades (`armor_upgrade`) of the units whose armour goes to 0: as each doc says now.

## What is done (commit `de8b037fc`, WIP; **not compiled since its last edits**)
- The values; the tests they move, moved and green in the last run (the duel in `rules.rs`, the Raptor's six hits, `popup/cycle.rs`, the client's panels and others); the Shields test's overflow case `a_hit_above_the_shields_overflows_to_the_hp` (a Guard's 18 on a fresh Rifle Legionnaire: 15 to Shields, 3 to HP, 77 left), written, not run.
- The goldens' first differing ticks checked: each at checkpoint 0 or at or after a unit of the table first appears; no fault.
- Golden scripts edited, not run since:
  - simple ones, which still need a run: `golden/main.rs` (the riot shield: the Guard's HP 120, hurt below 75, `ids` [1, 2, 3] as the Guard kills none); `golden/air.rs` (about 165); `golden/units.rs` (about 139, fog_chase); `golden/syndicate_relay.rs` (three surges kill, not two);
  - `golden/syndicate.rs`: `VERSUS_END` 3040 to 3154 (the second Tunnel falls at 2640, the first at 3154); check its assert on `lost`;
  - `golden/syndicate_vehicles.rs`: `END` 1530 to 1572 (the last Guard falls at 1571); its doc not yet updated;
  - `golden/shroud.rs`: `END` 336 to 396 (Disciples [2, 3] alive, Militants [6, 7, 8, 9]; the last Guard falls at 395); its docs not yet updated;
  - `golden/vehicles.rs`: the second Guard taken out of the setup (`GUARDS` one, id 8), `END` 1280 (the Guard falls at 1279); its `expect` (about 186), the docs (about 3, 30, 33, 55, 68 to 69) and `FOCUS` not yet updated;
  - `golden/colonists.rs` (the Warden): **open**: the Warden (id 8) dies at tick 1026 with the attack orders at 900 and 1200 or at 700 and 1000. The last phase left them at 700 and 1000 with no reason. `WARDEN_END` is back at 1800. The last phase also ran `sed 's/during: |t, sim| {/during: |_, sim| {/'` over the file: put back any `t` a closure uses.

## Goal, in this order (amend the commit after each)
1. **It builds**: fix what the last edits broke. Run the tests, goldens aside: the Shields overflow case green.
2. **The Warden** (`golden/colonists.rs`). Find its scenario's point in its doc: "the Warden stands"? Trace the Warden's HP and the Peacekeepers' (ids 5 and 6) every 40 ticks in a throwaway `during`, dropped before committing, and find why it dies now (the Peacekeepers at 75 HP live longer and deal more). Keep the point by the least change of setup, with its reason in the doc: an order's tick, one Peacekeeper fewer, or a later `WARDEN_END` with the point asserted where it holds. Put the orders back at 900 and 1200 unless the change you choose needs them moved.
3. **The other scripts**: `vehicles.rs`'s `expect` (the Junkyard and two Seekers left, its message), its docs and `FOCUS`; its setup change (one Guard where there were two) justified in its doc as the least that keeps its point, or a smaller one found; the docs of `syndicate_vehicles.rs` and `shroud.rs` to their new ends; `syndicate.rs`'s `lost`.
4. **The re-recording**: `SC_BLESS=1 cargo test --workspace --test sim_golden`, and `combat/projectiles/golden.rs` the same way; then a run without blessing, green. Then:
   - the client's replays (`cargo test --workspace --test game replay`) as the goldens;
   - `starting_exploration::an_old_replay...` once `fog_chase` is re-recorded;
   - `docs/architecture/replays-and-golden-hashes.md`: about 151 names the Enhanced Constitution Militant at 80 MaxHP (its base is 45, unchanged); say what that golden holds now; and each changed golden's notes there, if it keeps any.

## Checks, once each at the end
- The full run, green: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M15-AP2b5** (the approach to a firing position: `orders/`, `tests/approach.rs`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the infantry's numbers, the tests and the goldens they move.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M19-A: infantry toughness: the settled MaxHP, Shields and armour`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (speeds, damage, ranges, costs), **any rule**, **the movement**, **the approach to a firing position**, **the client's code**, **the computer players' code**. A settled number is never changed to make a test pass.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the build fixes; the Warden (why it died, the change, its reason); the other scripts (`vehicles.rs`'s setup and its reason); the goldens re-recorded (how many) and the client's replays; the checks (each, green or not); any gap.
