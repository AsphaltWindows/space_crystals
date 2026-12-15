# Task M13-T: the Temple's one-offs: Fervor and Empowerment; the Shrine's Perseverance and Empowerment

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad6807665c866a170/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Temple researches two one-offs after its two lines, each 150 SC and 960 frames:
- **Fervor** (E on the Temple's panel; nothing required beyond the Temple): the Disciple's, the Prayer-mobile's and the Shrine's MaxEnergy 200 to 250. Those on the map when it completes gain the 50 empty and fill at their own regeneration (the Shrine's through its Recruits); new ones start as their pool's def says, at the larger maximum.
- **Empowerment** (R; it requires a finished Shrine, checked when it is queued: R greyed "Requires a Shrine" until then): it unlocks the Shrine's Empowerment.

The Shrine's two abilities get their names: **Perseverance** (today's `AreaAbility::HealthRegeneration`) and **Empowerment** (today's `EnergyRegeneration`). **Empowerment changes what is built**: today the Shrine casts it freely. It now needs its owner's Empowerment (its W greyed "Requires Empowerment" until then), and it reaches the caster's Prayer-mobiles as well as its Disciples, never a Shrine. Perseverance needs no research.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/structures/temple.md > Research (one-offs)` (`### Fervor`, `### Empowerment`), its panel line (grep `Panel:`); `factions/cults/structures/shrine.md > Abilities`; the pools: `factions/cults/units/disciple.md > Energy`, the Placeholder stats of `factions/cults/units/prayer_mobile.md` and `factions/cults/structures/shrine.md`; `core/tech_and_research.md > Tech Gates`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0646-fervor.md`, `0647-shrine-energy-ability-prayer-mobile.md`, `0648-perseverance-empowerment.md`, `0649-empowerment-requires-shrine.md` (0649 replaces 0648's requirement).

## The map (on master)
- **The techs:** `crates/sim/src/defs/research.rs`: `Tech` (a fieldless enum hashed by declaration index: **yours after its last variant**), the research table's size, the pinning test of saved names and hashes. The latest commit that added techs is the model of every place a new one goes (`git log --oneline -5 -- crates/sim/src/defs/research.rs`, then `git show --stat` of it). The Cults' techs: `crates/sim/src/defs/cults/research.rs`; `LONG_BARRELS` is the model of a Cults one-off (its fields: `requires_structures` takes the Shrine). `tech_label` (`crates/game/src/command_ui/interface/commands/table.rs`) matches every `Tech`: give each of yours a short label.
- **Fervor's effect:** `Effect::Capacity { kinds, pool: PoolUse::Energy, points }`, exactly as High-Density Batteries uses it (`HIGH_DENSITY_BATTERIES`, `crates/sim/src/defs/syndicate/research.rs`; the room's handling in `crates/sim/src/energy.rs`, module docs, "Room from research"). Check that it reaches the Shrine's pool (refilled by its Recruits) as it reaches the others.
- **The Temple:** `crates/sim/src/defs/cults/structures/temple.rs` (`ResearchDef`: yours after its six, in the panel's key order). Its panel: `crates/game/src/command_ui/interface/templates/cults/temple.rs` (keys from the def's parts; a one-off's button as the Gunworks' Long Barrels shows it).
- **The Shrine's abilities:** `crates/sim/src/defs/cults/abilities.rs` (`AreaAbility`; each `AbilityDef`'s `affects` and `gate`: the gate is the existing mechanism, refused as `Reject::RequiresTech`, greyed with its reason by the client as at the Peacekeeper's). The variants are named in 21 and 15 files (`grep -rl -E 'HealthRegeneration|EnergyRegeneration' crates docs`), the panel's labels among them, and in `crates/sim/tests/golden/cults_shrine.json` and the panels' snapshot.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The rename:** `AreaAbility::HealthRegeneration` to `Perseverance` and `EnergyRegeneration` to `Empowerment`, everywhere: code, docs, tests, and the golden's file by a plain replacement of the two names (`sed -i`, never opened). Keep their declaration order: no hash moves. Build, then `cargo test -p sc_sim --test sim_golden cults_shrine` passes unchanged.
2. **The two techs** (each one's doc comment naming its design location), the Temple's list, Empowerment's Shrine requirement, Fervor's effect, `tech_label`.
3. **The Shrine's Empowerment:** its `gate` and its `affects` (Disciples and Prayer-mobiles).
4. **Sim tests**, beside the Cults' research tests (`grep -rln LongBarrels crates/sim/tests`), per the Verification: after Fervor a Disciple at 200/200 reads 200/250 and regenerates to 250, a Prayer-mobile likewise, a Shrine fills to 250 at its Recruit-driven rate, a new Disciple starts at its def's start with 250 room, the other player's unchanged; Empowerment refused at queueing without a finished Shrine and accepted once Recruits finish one; without the research the Shrine's Empowerment is refused (`RequiresTech`) while Perseverance casts; after it, Empowerment buffs a Disciple and a Prayer-mobile in its circle and not another Shrine there.
5. **The client:** the Temple's E and R (gone once researched; R greyed "Requires a Shrine"), the Shrine's Q Perseverance and W Empowerment (W greyed "Requires Empowerment" until researched): tests beside the Temple's and the Shrine's panel tests (`crates/game/src/command_ui/interface/tests/cults.rs`). Regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); check with `git diff --stat` and a grep of the diff that only the Temple's and the Shrine's lines moved.
6. **Goldens** (`cargo test -p sc_sim --test sim_golden`): `cults_shrine` casts Empowerment, now refused without the research. Keep its cast: grant its player Empowerment at its start (`grant(player, tech)` in `crates/sim/tests/golden/main.rs`). Prove what moves before you re-bless: with a throwaway edit taking the gate off and the Prayer-mobile out of `affects`, and without the grant, every golden must pass. Undo it, add the grant, re-bless only the goldens that move (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), and name each one's cause. If the computer player casts Empowerment, say which goldens move by the gate; don't change the computer player.
7. **Docs:** `docs/architecture/` where the Shrine's abilities, tech gates and the energy pools' room are described (`grep -rln -E 'Shrine|RequiresTech|PoolUse::Energy' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M13-S2 merged just before you** (Second Chance: `Effect::BailOut` at `Effect`'s end; `crates/sim/src/sim/holding/drops.rs`).
- **M14-P**, finishing (the Psion's energy: Disable and Preservation cost energy, Preserve renamed Preservation and gated by its research, Psionic Resonance's room; `crates/sim/src/defs/colonists/`, `crates/sim/src/defs/spells.rs`, `tech_label`'s labels). It adds no techs. The panels' snapshot and `docs/playtest/controls.md` merge when each phase regenerates its own lines: regenerate yours, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M13-T: the Temple's Fervor and Empowerment; the Shrine's Perseverance and Empowerment`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other buildings' research** (the Grease Pit's Blight Payload and Last Resort, the Scrap Hangar's), **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the rename (files touched), the techs (their indices), the Temple's list, the Shrine's gate and reach;
- the tests (names), each with what it shows; the client's;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the checks (each, green or not).
