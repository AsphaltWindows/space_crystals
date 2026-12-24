# Task SP1: Suppress's edge cases pinned

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Suppress has three edge cases (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress, its three edge cases; `systems/mechanics/energy_and_effects.md > Timed effects` and `> Drain toggle`). The code already handles them as the design says, but no test pins them:
- **Mode switches aren't casts**: a suppressed unit can still switch modes. A suppressed Peacekeeper raises its Riot Shield.
- **Drain toggles go off, never on**: a suppressed unit can switch a drain toggle off, but not on. A suppressed Shadebringer with Sludge on switches it off; pressing it again to switch it on is refused (`Reject::Suppressed`) until Suppress ends, and accepted after.
- **Illusions still mirror**: a suppressed illusion still mirrors its unsuppressed parent's Shroud.

This task is **tests only**. If a test fails, the code differs from the design: don't change the code; trace the cause and report it.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the Suppress tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aeb1ea84b5b8d0d65/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo test --workspace --test sim_cults prayer_mobile::suppress 2>&1 | grep -E '^error|^test .* FAILED|^test result' > target/sp1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. `tests/prayer_mobile/` is a module of `sim_cults`; `tests/riot_shield/`, `tests/sludge/`, `tests/mirage/` and `tests/shroud/` are modules of other programs (`grep -n 'mod <name>' crates/sim/tests/sim_*.rs`).
- `crates/sim/tests/prayer_mobile/suppress.rs`: the Suppress tests, your three go here. `vehicle(faction, more)` (~21) builds a Prayer Mobile facing a spawned unit; `a_suppressed_shadebringer_s_cover_keeps_laying_smoke` (~362) suppresses a Shadebringer with a toggle on (`Command::Ability { units, ability: sc_sim::Ability::Cover { on: true } }`); Sludge is `Ability::Sludge { on }`. The helpers in `main.rs`: `id` (~68), `cast_now` (~84), `charge` (~106), `buffs` and `buff` (~115), `SUPPRESS` and `SUPPRESS_TICKS` (~47).
- How other tests do the same things, to copy from: a Riot Shield raised (`tests/riot_shield/main.rs`, `RAISE` ~25, and the tests beside it); a refused toggle press (`tests/sludge/toggle.rs` ~19 to 70, with `Reject::TankEmpty`); illusions made and found (`tests/mirage/main.rs`: `shroud` ~120, `illusions` ~133; `tests/mirage/cast.rs`), and an illusion mirroring its parent's channel (`crate::mirage`, the Shroud mirroring in its module doc; `crates/sim/src/shroud.rs` ~100 to 125).
- Where Suppress refuses: `crates/sim/src/suppress.rs` (~39 to 81) and the gates in `crates/sim/src/sim/cast_self.rs` and `cast_on.rs`; the toggles: `crates/sim/src/toggle.rs`.

## Your goals, in this order (one commit of your own, `SP1: Suppress's edge cases pinned`, amended after each)
1. **The base**: your first command's output.
2. **The three tests**, in `suppress.rs`, each named for what it shows:
   - a suppressed Peacekeeper raises its Riot Shield (its shield up while the Suppress buff lasts);
   - a suppressed Shadebringer with Sludge on switches it off; a press to switch it on while suppressed is refused with `Reject::Suppressed` and no Sludge is laid; the same press once Suppress has ended switches it on;
   - a Disciple channels Shroud with its illusions mirroring; only an illusion is suppressed (place the Prayer Mobile's arc so it covers that illusion and not its parent; say how you placed it), and that illusion keeps mirroring its parent's Shroud while suppressed.
   Each test must fail if the rule it pins were broken: say, for each, which line of the code would have to change for it to fail.
3. **The checks**, once each at the end:
   - `cargo test --workspace --test sim_cults --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on master in their own worktrees: RI1 (round infantry: every infantry kind round; it touches the defs, combat, movement and every golden), RV1 (the Reverse order's planning and the scrape rule for blocked turns: movement, tracked vehicles) and BN1 (the Bastion's numbers, being merged). The Director merges. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2 and amend after goal 3. Its message names the three tests and what each pins. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the three tests**: no code under `crates/*/src`, no other test files except a shared helper in `tests/prayer_mobile/main.rs` if two tests need it, no docs, no design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the base;
- the three tests, what each pins, and the code line each would catch;
- how the illusion test places the arc;
- the checks;
- your commit's hash.
