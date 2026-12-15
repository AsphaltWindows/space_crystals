# Task M14-H: every Colonists infantry is HeavyInfantry at 36x36: the Slinger and the Psion

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad5a2e9ccdd1012c0/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The user set a standard: Syndicate and Colonists infantry are HeavyInfantry, GDO and Cults infantry LightInfantry, and every Colonists infantry is 36x36 su, the Legionnaire's size. Two Colonists units differ today:
- **The Slinger** (both forms, one unit in two forms) is LightInfantry at 28x28. It becomes **HeavyInfantry at 36x36**: no longer crushable by tracked vehicles and mechs, and **without the rugged-terrain defence bonus** (50% today). Its other stats are unchanged (MaxSpeed 4.5).
- **The Psion** is already HeavyInfantry; its silhouette goes **32x32 to 36x36**.

This changes existing play.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `systems/units.md > Infantry by faction`; `factions/colonists/units/slinger_missile.md > Physical profile` (and its UnitBase heading: grep `UnitBase`); `factions/colonists/units/slinger_rifle.md` (its UnitBase line); `factions/colonists/units/psion.md` (grep `Silhouette`); `systems/units.md > LightInfantry` (crushing and the rugged bonus). The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0676-colonists-infantry-heavy.md`.

## The map (on master)
- **The Slinger:** `SLINGER_UNIT` and `SLINGER_DEF` in `crates/sim/src/defs/colonists/units/slinger_missile.rs` (`base`, `rugged_terrain_defense_bonus`, `footprint`, the comment naming the base's attributes) and its def tests in the same file (the silhouette, about line 112; the base, about line 121). The Rifle form takes both by `..SLINGER_UNIT` and `..SLINGER_DEF` (`slinger_rifle.rs`): check, don't copy.
- **The Psion:** `crates/sim/src/defs/colonists/units/psion.rs` (`footprint`; its def test's silhouette and doc comment, about lines 139 to 146).
- **Crushing** is the base's (`crushable` on `UnitBaseDef`, `crates/sim/src/defs/units/bases.rs`): a HeavyInfantry isn't crushed, with nothing more to change. **The rugged bonus** is the type's own field: it goes to `None`. Nothing else in the sim tells the two infantry bases apart (the Psion's Disable targets vehicles only; slows and transports take both).
- **Tests to sit beside:** crushing in `crates/sim/tests/crushing/` (a module of `sim_movement`); the rugged bonus in `crates/sim/tests/combat_damage.rs` (`armor_and_the_rugged_terrain_bonus`).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The defs:** the Slinger HeavyInfantry, its rugged bonus gone, 36x36; the Psion 36x36; their def tests; doc comments naming the design's locations. Then `cargo test -p sc_sim --lib -- slinger psion`.
2. **Sim tests** per the Verification:
   - A tracked vehicle that crushes, ordered to drive through a line of Slingers, crushes none of them; the same drive through LightInfantry crushes (the control, so the test can't pass by missing them). Both Slinger forms.
   - A Slinger on a Rugged tile takes the same damage from the same hit as one on open ground; a LightInfantry on Rugged takes half (the control).
   - The Slinger (both forms), the Psion and the Legionnaires (both) have the same footprint, 36x36.
3. **The client:** grep it for a size of its own for these units (`grep -rn -E 'Slinger|Psion' crates/game/src | grep -E '28|32'`); if one exists, read the sim's. Regenerate the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) only if they move; check with `git diff --stat` that only these units' lines moved. Never edit them by hand.
4. **Goldens** (`cargo test -p sc_sim --test sim_golden`): games with Slingers or Psions may move (larger bodies), and one where a vehicle crushes Slingers moves (no longer). Prove what moves before you re-bless: with a throwaway edit restoring the Slinger's LightInfantry, its bonus and 28x28 and the Psion's 32x32, every golden must pass. Undo it by editing, then re-bless only the goldens that move (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), naming each one's cause. A replay or scenario test that moves: fix it the same way, naming the cause.
5. **The computer player:** say whether it treats Slingers as crushable or sizes them anywhere (`grep -rn -E 'Slinger|Psion|crush' crates/ai/src`); don't change it.
6. **Docs:** `docs/architecture/` and `docs/playtest/` wherever they call the Slinger light infantry, crushable or rugged-bonused, or give these sizes (`grep -rn -i -E 'slinger|psion' docs | grep -i -E 'light|crush|rugged|28|32'`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M13-Lb**, building the Cults' Last Resort: a new order kind (`OrderKind::SuicideCharge`), `UnitDef` gaining `suicide_charge`, the Seeker's and the Sparrow's defs, `crates/sim/src/shape.rs`; none of your files.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M14-H: the Slinger HeavyInfantry at 36x36, the Psion 36x36`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Movement** (strides, turn rates, speeds: a later phase), **other units' sizes**, **the GDO's, Cults' or Syndicate's infantry**, **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the defs; the tests (names), each with what it shows;
- the client; the goldens re-blessed, with the proof (or none moved), and any replay or scenario test;
- the computer player; the docs;
- the checks (each, green or not).
