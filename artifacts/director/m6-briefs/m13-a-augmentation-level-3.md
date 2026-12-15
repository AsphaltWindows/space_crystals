# Task M13-A: the augmentation lines' Level 3 (a Shrine required); the Cults infantry's MaxHP 45

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa5af35e9739fa931/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Cults' two augmentation lines (Enhanced Constitution, Improved Metabolism) are researched at the Temple in two levels today. The design gives each a **Level 3**: Enhanced Constitution +8 Constitution / −4 Metabolism, Improved Metabolism +8 Metabolism / −4 Constitution, each after its Level 2 and needing a finished **Shrine**, 200 SC and 1920 frames each, retroactive as the other levels (the amounts are read from the owner's current level). The net Metabolism range becomes −60% to +120%. And since −4 Constitution is −40 MaxHP, **the four Cults infantry (Recruit, Militant, Gunner, Disciple) go from MaxHP 40 to 45** (the Disciple's illusions copy its MaxHP), so none reaches 0.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/augmentation.md` (`> Increments`: the two increments, the Metabolism range, HP when MaxHP changes, no floors; `> Augmentation Effects`: the Level 3 column; `> Research applies to everyone`); `factions/cults/structures/temple.md > Research (first set)` (the Level 3 rows and their requirement) and its Placeholder stats (costs, times); `factions/cults/units/{recruit,militant,gunner,disciple}.md` (MaxHP); the Disciple's illusions in `disciple.md`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0651-augmentation-level-3.md`.

## The map (on master)
- **The levels:** `crates/sim/src/augmentation/levels.rs` (`Level`, `Level::ALL`, `Level::of_number`, `Levels::line`; a fieldless enum hashes by its declaration index: **new variants at its end**); the amounts and increments in `crates/sim/src/augmentation/stats.rs` (look for any bound on the Metabolism total, and the melee part for unarmed units); a completed level takes the HP of every unit it changes along with its MaxHP in `Sim::complete_research`.
- **The techs:** `crates/sim/src/defs/research.rs` (`Tech`: **your two after the last variant**, the research table's size, the pinning test of saved names and hashes; the latest phase that added techs, `0112c6c29`, `git show --stat 0112c6c29`, is the model), the Temple's in `crates/sim/src/defs/cults/research.rs`; a structure requirement is `requires_structures` (the Gunworks' Gun Tuning levels 2 and 3 are the model).
- **The infantry:** `crates/sim/src/defs/cults/units/{recruit,militant,gunner,disciple}.rs` (their bodies' MaxHP; some share a body); the illusions (`grep -rn -i illusion crates/sim/src/defs/cults`).
- **The client:** `tech_label`'s arms in `crates/game/src/command_ui/interface/commands/table.rs`; the Temple's panel (`crates/game/src/command_ui/interface/templates/cults/temple.rs`: Q and W show each line's next level) and its client tests in `crates/game/src/command_ui/interface/tests/cults.rs`.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The techs:** `Tech::EnhancedConstitutionL3`, `Tech::ImprovedMetabolismL3`, their `TechDef`s (the design's names, 200 SC, 1920 frames, each requiring its Level 2 and a Shrine), on the Temple's research list after the Level 2s.
2. **The amounts:** `Level::L3` and the +8 / −4 amounts of each Augmentation; the Metabolism range −60% to +120% wherever the code bounds it; HP at completion as the design says (MaxHP up: HP up by as much; down: HP kept unless above the new MaxHP).
3. **MaxHP 45** for the four infantry types, the illusions with the Disciple.
4. **Tests** (sim, beside the existing augmentation tests: `grep -rln 'EnhancedConstitutionL2' crates/sim/tests crates/sim/src` for them), per the Verification: with Improved Metabolism 3 a Recruit with that Augmentation has MaxHP 5 and moves at 2.2× its base speed, and its melee hit does the minimum damage; with Enhanced Constitution 3, MaxHP 125 and 40% of its base speed; a unit with both at Level 3 sums them (+4 / +4); a full unit stays full when Level 3 raises its MaxHP, and one whose MaxHP drops keeps its HP unless above; Level 3 refused (`Reject::Requires(Shrine)`) until a Shrine is finished, then queued and completed; each infantry type and an illusion at MaxHP 45 (a def test).
5. **The client:** `tech_label`'s two arms; a client test: after Level 2, the Temple's Q shows Enhanced Constitution 3 greyed "Requires a Shrine" without one, and enabled with one; the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) regenerated if they move: check that only the Temple's lines and the four units' MaxHP moved.
6. **Docs:** where `docs/architecture/` describes the augmentation levels: Level 3. Cite design locations; never quote them.

**Goldens:** MaxHP 45 changes every fight with Cults infantry, so Cults goldens will move. **Don't re-bless any:** list each one that fails; the Director traces the move and re-blesses it. If the computer player now researches Level 3 on its own, say so in your report (don't change it).

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it; list the goldens failing);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-O3** (the Orbital Command's one-offs: the Prism's detection, sight and thrust charges): `crates/sim/src/defs/syndicate/units/prism.rs`, `vision/detection.rs`, `tech_effects.rs`, `sim/producers/`, `capabilities.rs`, `testing/invariants.rs`.
- **M12-F2**, being merged by the Director (Refract for the Phantom and the Specter): `defs/spells.rs` (`OnSelfDef::flying_only`), `sim/cast_self.rs`, `Reject` (a variant at its end), the two aircraft's defs, `crates/sim/tests/refract/`, `docs/architecture/combat.md`.

## Commit
One commit, `M13-A: the augmentation lines' Level 3, and the Cults infantry's MaxHP 45`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The Temple's one-offs** (Fervor, Empowerment: another phase), **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the techs, the amounts and the MaxHP placed (any that differed from its doc, and any bound changed);
- the tests (names), each with what it shows; the existing tests changed, and why;
- the goldens failing;
- the checks (each, green or not).
