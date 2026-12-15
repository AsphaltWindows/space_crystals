# Task M14-P: the Psion's energy: Disable and Preservation cost energy instead of cooldowns; Preserve renamed Preservation and gated by its research; Psionic Resonance

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a653fe55ff10cb4d2/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
**This changes existing play.** The Psion's abilities have been free, each on its own cooldown. Now:
- **An energy pool:** MaxEnergy 200, starting at 50, regenerating 0.75 a second, none while in stasis, shown to every player as every energy pool.
- **Disable** costs **50 energy** and **Preservation** **75**; neither has a cooldown any more (Disable's 20 s and Preserve's 30 s go). Phase Anchor keeps its 15 s cooldown and stays free. A shift-queued Disable or Preservation checks its energy when its turn comes.
- **Preserve is renamed Preservation** everywhere, as the design names it.
- **Preservation needs its research**, the Psionic Amplifier's one-off of the same name: D greyed "Requires Preservation" until then.
- **Psionic Resonance**, the Psionic Amplifier's other one-off, raises the Psion's MaxEnergy by 50 (200 to 250): those on the map gain the 50 empty, new ones start at 50 with 250 of room.

Both techs exist (M14-R1 added them, without effects); this phase gives them their effects.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/units/psion.md` (`> Abilities`, `> Preservation`, its Placeholder stats and panel line); `factions/colonists/structures/psionic_amplifier.md > Research`; `systems/mechanics/ability_cooldowns.md`; `systems/mechanics/disable.md` (the Shift-queue check); `systems/mechanics/stasis.md`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0664-psion-energy-psionic-amplifier.md`.

## The map (on master)
- **The Psion's def:** `crates/sim/src/defs/colonists/units/psion.rs`: its spells, in its panel's order: Disable (`SpellDef::OnUnit`, `cost: CastCost::Free`, `cooldown: 320`), Phase Anchor (`SpellDef::Anchor`, 240), Preserve (`SpellDef::OnSelf` with `OnSelfEffect::Stasis`, `gate: None`, `cooldown: 480`); its module docs ("with no energy"). A pool's def: the Prayer-mobile's (`energy: Some(PoolDef { .. })`, `crates/sim/src/defs/cults/units/prayer_mobile.rs`). An energy cost: `CastCost::Fixed` (`crates/sim/src/defs/spells.rs`). Energy already pauses in stasis (`crate::energy`).
- **The techs:** `crates/sim/src/defs/colonists/research.rs` (Psionic Resonance and Preservation, whose doc comments name this phase). Psionic Resonance's effect: `Effect::Capacity { kinds, pool: PoolUse::Energy, points }`, exactly as High-Density Batteries uses it (`HIGH_DENSITY_BATTERIES`, `crates/sim/src/defs/syndicate/research.rs`). Preservation's gate: `OnSelfDef::gate`, refused as `Reject::RequiresTech`, greyed with its reason by the client as the other gated abilities are.
- **The rename:** `grep -rl Preserve crates docs` (some 21 `.rs` files: `command.rs`, `stasis.rs`, `sim/cast_self.rs`, `defs/spells.rs`, `orders/registry.rs`, the client's `command_ui/interface/commands.rs` among them, and docs). No golden's file holds the name. Rename identifiers, labels, docs and tests; regenerate the generated files.
- **Tests:** the Psion's (`grep -rln Psion crates/sim/tests crates/game/src --include=*.rs`). The Psion's goldens: `crates/sim/tests/golden/colonists.rs`.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The rename**, alone first: build, and the goldens unchanged (`cargo test -p sc_sim --test sim_golden`).
2. **The pool, the costs, no cooldowns, the gate**, and Psionic Resonance's effect.
3. **Sim tests** per the Verification: a new Psion reads 50/200, casts Disable at once, then is refused for energy until it has regenerated 50 (about 67 s), with no cooldown; Preservation refused (`RequiresTech`) until researched, then costing 75, with no energy regenerated during its 3 s stasis; Phase Anchor still on its 15 s cooldown; after Psionic Resonance an existing Psion reads its energy of 250 with the 50 empty, and a new one 50/250; a shift-queued Disable after a move that finds too little energy at its turn is dropped as a refusal.
4. **The client:** the Psion's energy bar; D greyed "Requires Preservation"; no cooldown shown on R and D. Tests beside the Psion's panel tests. Regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); check with `git diff --stat` and a grep of the diff that only the Psion's lines moved.
5. **Goldens:** a golden where a Psion casts may move. Prove what moves before you re-bless: with a throwaway edit giving the Psion its old def back (no pool, its abilities free, their cooldowns, no gate), every golden must pass. Undo it. Where a golden's Preservation would now be refused, keep its cast by granting it the research at its start (`grant(player, tech)` in `crates/sim/tests/golden/main.rs`). Re-bless only those that move (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), naming each one's cause. If the computer player casts Disable or Preservation, say which goldens move by it; don't change the computer player.
6. **Docs:** `docs/architecture/` where the Psion, ability cooldowns and energy pools are described. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-S2** (Second Chance: a destroyed Pilgrim's passengers bail out; the Cults' carriers, `crates/sim/src/sim/removal.rs`, the Cults' research effects). It adds no techs.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M14-P: the Psion's energy; Preservation researched; Psionic Resonance`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other Colonists research** (Shield Generators, the other one-offs), **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the rename (files touched); the pool, costs and gate;
- the tests (names), each with what it shows; the client's;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the checks (each, green or not).
