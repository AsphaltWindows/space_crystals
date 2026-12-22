# M6 (the GDO's and the Syndicate's remaining content): common rules for every M6 slice

These rules apply to every M6 slice. Each slice runs in its own git worktree, and the Director reviews and merges it. Your slice brief adds the current status and anything specific to you.

**Start from M5's rules:** read the sections "Rules", "Done means" and "Report" of `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m5-common.md`, **not its "Read first"**, which this file replaces entirely. Every rule there applies to M6 too, except where this file says otherwise. That includes:
- the shared files;
- the tests and test programs;
- perf;
- the scratchpad;
- the design rules;
- commits;
- "Done means";
- the report.

## How you work (from 2026-11-28)
This section overrides m5-common and the rest of this file where they differ.
- **One phase, one agent.** Your brief names your phase:
  - **mechanic:** a new shared behaviour in `crates/sim`, with unit tests. Shape it for every unit the design gives it (your brief lists them), not for the first one, and drive it from def data rather than from a unit's kind;
  - **entity:** a unit or structure assembled from existing mechanics: its def, recipe and panel, the client, the golden and the docs (the Director takes the QA screenshots);
  - sometimes a refactor that comes first.

  Do your phase only. The Director merges it, then starts the next phase with a fresh agent. Slices run one at a time, so master won't move under you unless the Director says so. **Launch no agents of your own** (no Agent or Task tool, no workflows): the Director paces the machine and watches your context, and its message tells you when to stop.
- **Read lean.** Two phases (2026-12-14) spent 100k of context surveying in their first 40 calls and were stopped before their code compiled. Don't survey: read your brief's model (a commit's `--stat`, then the parts you need), write the first edit, build, and read only what each next edit needs. The design files are long: read only the sections your brief names (`grep -n '^#' file`, then `sed -n` over that section), never a whole design file. Read only what your brief names ("Read first", below). In code, find what you need with `grep -n`, then read just those lines (`sed -n 'A,Bp'`). Never read a whole large file, a planning document or a log.
- **Tests.** While you work, run the tests for the code you touch, such as `cargo test --workspace --lib -- <module>::` or `cargo test --workspace --test sim_<area> -- <file>::` (the sim's tests are in ten programs by area; `crates/sim/Cargo.toml` lists them, and `docs/architecture/sim-scenarios-and-tests-setup.md` says which holds what), and write unit tests for each new module. **Always pass `--workspace`**, and pick the program with `--test` or `--lib`: with `-p sc_sim`, cargo builds the sim a second time with other dependency features, and the gate can't reuse that build. When the work is done, and by about 60% of your budget (the Director reminds you then), run each of these once: fmt, clippy (`-D warnings`), `cargo test --workspace` to the end (`--no-fail-fast`, so that one failing crate doesn't hide the rest) and the seed sweep (about 6 s). Leave room in your budget to fix what they find and run them again. Don't run ai_games, the soaks or perf A/Bs: the Director runs them between milestones.
- **Comments.** Never quote the design: where a reader needs it, give its location only, `path/file.md > Section`. A definition restates none of the design's stats (`// MaxHP 400`): its module doc cites the design file, and a comment after a field is only a citation of another file or a placeholder mark. Mark placeholders `Placeholder (QNNNN point N)` or `Placeholder (not in the design: why)`. Don't record history: no slice or phase names, design change numbers or plan decisions. Say briefly what the code does and why, where the code doesn't say it itself. Don't rewrite other existing comments: a cleanup pass does that.
- **Context, not calls.** Your phase has no call budget and no context limit: carry on until every goal is done. Every call carries everything you have read and written so far, so each call costs more as your context grows: read only what you need, and keep your own notes and scripts short. Commit as soon as your first test passes, and amend as you go, so that your work always has a commit. **While a build or test run goes, don't explore**: read only what your next edit needs, then end your turn and wait for the run's notification (on this loaded machine a build can take ten minutes or more). If your context is compacted, read your brief again and `git show --stat HEAD` before going on.
- **Mechanical edits across many sites** (citations, renames, a field added to many literals): one `sed -i 's|old|new|' <files>` command per pattern, then check `git diff --stat` and a sample of the diff. Never one Edit per site: each Edit stays in your context for the rest of the phase.
- **Handoff.** End your report with **Handoff**, at most 8 lines: what the next phase needs to know, such as the types, functions and files it builds on, and anything left undone.
- **One cargo command at a time** in your worktree. Two share its build lock: the second prints "Blocking waiting for file lock on build directory" and waits for the first. That is your own build, not another agent's: every worktree has its own `target/`. A fresh worktree's first build takes several minutes, more on a busy machine. Run a long build or test in the background, wait for its completion notification, and start nothing else in cargo meanwhile.
- **Start the first build with your first call:** a fresh worktree compiles every dependency (Bevy among them) before it can build anything, 10 to 20 minutes on a busy machine. Your first tool call runs `cargo build --workspace --all-targets` in the background; read your brief and the code while it runs. Then compile as soon as your first piece of code is in, and after each step: two phases (M5a, E2) wrote all their code before their first build finished and ran out of budget uncompiled.
- **Build the whole workspace** before you call your work done (`cargo build --workspace --all-targets`, or the full gate): a new enum variant can break an exhaustive `match` in another crate.
- **No wait loops.** Never write `until` or `while` loops around `pgrep`, `sleep` or `tail --pid`: such a loop can match its own command line and never end. For a long command, run it in the foreground with a `timeout`, or in the background and wait for its completion notification.
- **Waiting is not finishing.** While a cargo run of yours is going in the background, end your turn without any hand-back or report: its notification wakes you, and you go on. Hand back once, with your brief's Report, when the work is done or the Director asks you to stop (M13-RBb handed back "not finished" while its first build ran).
- **Bound every loop in a test.** A test that searches for a tick ("until the unit overlaps", "until it boards") loops at most a fixed number of ticks and then panics naming what it waited for. A test that loops forever hangs your cargo run, and you wait on it forever (MQ8a3b's surfacing test ran 56 minutes before the Director killed it).

## Read first (this replaces m5-common's "Read first" entirely)
Every call you make carries everything you have read so far, so read only what your phase needs. Your brief names it: the design sections and change entries, the code (files, types, functions), and the tests. Find each with `grep -n`, then read just the lines you need.
1. **The architecture.** Read `ARCHITECTURE.md`, the core (20 KB), in full. Of the system docs in `docs/architecture/`, read only those your brief names, and in them only the paragraphs you need: they are long (up to 56 KB) and mostly one section of bold-led paragraphs, so find yours with `grep -n -i '<keyword>' docs/architecture/<file>.md`, then read that range.
2. **Planning documents:** `artifacts/director/m6-plan.md`, `plan.md`, the earlier milestones' plans and the questions. Read only the parts your brief names, found with grep, and never read them whole.
3. **The design sections and change entries** your brief names, and a section they cite when you need it.

## M6 in the ruleset's form (T101): your checklist
M5-X1 made every number the sim reads part of one `Ruleset`, and M5-X2 exports it as JSON data files that the game reloads live. Write M6 in that form from the start:
1. **Numbers live in the defs,** as plain data.
2. **New tunables** go in a field at the end of the right tuning struct in `crates/sim/src/tuning/<system>.rs` (`tunables!`: the field, its doc, its built-in value), read as `rules().tuning.<system>.<field>`.
   - A hot loop reads its tunables once, before the loop (`let tuning = &rules().tuning.movement;`): each `rules()` read is an atomic load and a branch.
   - A `const` context reads the struct's `BUILTIN` (`tuning::movement::BUILTIN.give_up_ticks()`).
   - Never add a new `const` the sim reads, except a technical one (an array size). Each new field keeps its design citation or `Placeholder (...)` doc.
3. **New def fields** go at the end of their struct, with their `NONE` default (T84). They serialize with the def, so X2's files carry them; X2 loads a file as a merge patch over the built-in rules, so they need no `#[serde(default)]`.
4. **Structure is automatic.** `Ruleset::structural_diff` (`crates/sim/src/ruleset/structure.rs`) blanks every number and name of the ruleset's serialization and compares the rest. So every new non-number field is structure without more code: a variant, a flag, an optional part, a list (pairs, carriers, stocks, ammo, batteries, mines, services, abilities, …). A footprint's sizes are structure too (`KEPT`).
   - A non-number field the game reads only as something starts (like `Recipe::requires`) may join `FREE` there, with its reason.
   - Test each new structural field: a ruleset that changes it has a `structural_diff`, and one that changes only its numbers has none.
5. **X2's round-trip test** (export, load, same hash) still passes with your kinds and fields in it.
6. **Client feel tunables** (looks, offsets, beams, trails) go in the client's tuning modules (`crates/game/src/tuning/`, `Res<ClientTuning>`), which X2 loads from `client/*.json`.
7. **The playtest docs:**
   - the controls doc's test fails when your panels change: regenerate it with `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls` and commit it;
   - the placeholders list is regenerated at QA, so don't commit it.

X1's and X2's shapes are summarised below (filled in at launch).

## The computer players
- **The `ai_games` table** (192 rows, about 15 minutes) is checked between milestones, not per slice: don't run it. If your slice changes something every game has, say so in your report.
- **No computer player builds an M6 kind** until A3. Keep it so: the AI crate constructs by kind.

## Goldens
- Name new goldens `gdo_*` and `syndicate_*`.
- The count is in the client test that counts golden games: update it when you add one.

## QA screenshots
The Director takes them after your report; take none unless your brief asks for one.

## X1's and X2's shapes (filled in at launch)
**M5-X1a, merged** (`8372d899`): the ruleset, read on the built-in rules. Read `ARCHITECTURE.md > Tunables` and `crates/sim/src/ruleset.rs`'s module docs.
- **`Ruleset { defs, bases, factions, tuning }`.** Its `BUILTIN` (generation 0) is made of the kind registry's defs (`ObjectKind::BUILTIN_DEFS`), the bases' (`UnitBase::BUILTIN_DEFS`), `FactionRules::BUILTIN` and `tuning::BUILTIN`.
- **The defs stay `const` literals** in their def modules, listed by `kind_registry!` in `defs.rs`. A new kind is a def module and one registry line at the end.
  - `kind.def()` reads the current rules, and `kind.builtin_def()` the built-in ones.
  - The sim's unit tests can give a kind other numbers (`test_defs`).
- **14 tuning modules** (`air`, `combat`, `construction`, `gathering`, `holding`, `movement`, `orders`, `paths`, `production`, `repair`, `shields`, `spells`, `tunnel`, `vision`).
  - A faction's own rules are its struct in `defs/<faction>.rs` (`GdoRules`, `SyndicateRules`, `CultsRules`, `ColonistsRules`), inside `FactionRules`.
- **The state hash leaves the rules out.** A kind's place in the registry is hashed, so new kinds go last.
- **Hash tags** (`artifacts/director/hash-tags.md`, the Director's registry): new optional state hashes only while present, under a tag of its own, so no golden moves. Your brief names your `Object`, `OrderKind` and `Sim` tags. For `Behaviour`, `Mover`, `Place`, `Held` and `Service`, use the number the registry gives your slice. For any other hash you extend, take its next free number. Either way, list every tag you used in your report.
- **Counts after a merge of master:** a count that both sides changed the same way merges once, with no conflict, and comes out short. After each merge, set every count to the true number: the goldens (the client's playback count in `replay.rs`, `golden/main.rs`'s doc and the architecture doc that lists them), and `Planned::ALL`'s length.

**M5-X1b, merged** (`a8e9f9af`): `DebugCommand::SetRules` replaces a game's rules between two ticks.
- It is refused for a structural change (`Reject::RulesStructural`), a number that isn't finite (`RulesNotFinite`), or a 64th ruleset (`RulesFull`).
- It applies at the next tick's start, with `SimEvent::RulesChanged`. HP and Shields follow new maxima, and saves carry the rules.
- Its tests are `tests/rules.rs`. Don't touch the debug commands, saves or replays.

**M5-X2, merged** (`2b2f275c`): the data files. Read `docs/tuning.md`.
- **What it built:**
  - `--export-data <dir>`;
  - `--tuning <dir>`, which reads the files as merge patches, polled live;
  - F8, which restarts the game on the tuned data;
  - `Ruleset::check` (`Reject::RulesInvalid { field, why }`);
  - the client's feel tunables, in `crates/game/src/tuning/{camera,input,feedback,look}.rs` (`Res<ClientTuning>`).
- **Your kinds' files** follow `kind_registry!`: `defs/<faction>/{units,structures}/<kind>.json`. A new form that shares another kind's def module (as `OperatorDrone` shares `drone_operator.rs`) is one line in the list of `the_files_mirror_the_def_modules_and_cover_every_part` (`crates/game/src/data/tests.rs`).
- **New def fields and tunables** export with no more code. After adding them, run `cargo test -p space_crystals data::` and the `tuning` test program.
- **`Ruleset::check` holds each number to its built-in sign:** positive stays positive, 0 may grow but not go negative, and negative stays negative. A new number that may take either sign, or a new bound (like the SeparationRadius over the Silhouette), goes in `ruleset/check.rs`, with a test.
- **A list in a patch replaces the whole list,** so a patch carries complete list items (a recipe without `supplies` is refused). Write QA patches from an export.
