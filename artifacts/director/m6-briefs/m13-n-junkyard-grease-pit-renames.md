# Task M13-N: the Chop Shop renamed Junkyard and the Machine Shop renamed Grease Pit, everywhere

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always SEED/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The design renamed two Cults buildings, so that they are no longer confused: the vehicle production building **Chop Shop** is now the **Junkyard**, and the vehicle and air research building **Machine Shop** is now the **Grease Pit**. Names only: no rule changed. The design's files moved with them: `factions/cults/structures/chop_shop.md` is now `junkyard.md`, `machine_shop.md` is now `grease_pit.md` (design root `/home/iv/dev/space_crystals/artifacts/designer/design/`). Until the code follows, four tests fail on master: `defs::cults::tests::the_construct_menus_follow_the_design`, `defs::cults::tests::the_cults_kinds_are_every_designed_one`, `design_citations::every_cited_design_path_exists`, `design_citations::copies::comments_quote_no_design_after_a_citation`.

The change entries: `/home/iv/dev/space_crystals/artifacts/designer/changes/0638-chop-shop-renamed-junkyard.md` and `0639-machine-shop-renamed-grease-pit.md` (their Verification: the build menu, the info panel and the requirement messages say the new names; nothing says the old ones).

## Goal, in this order (commit after the first passing step, amend after each)
1. **Every name, every spelling**, in the code (both crates and `crates/ai`), its tests, the docs (`docs/architecture/`, `docs/playtest/`, every guide), `qa/`, `maps/` and every data file: `ChopShop`/`chop_shop`/`CHOP_SHOP`/`Chop Shop` to `Junkyard`/`junkyard`/`JUNKYARD`/`Junkyard`, and `MachineShop`/`machine_shop`/`MACHINE_SHOP`/`Machine Shop` to `GreasePit`/`grease_pit`/`GREASE_PIT`/`Grease Pit`, possessives and plurals included; files and modules renamed with `git mv` (`git grep -l` finds them: about 120 files). The design citations follow the design's new file names. Short labels the client derives or abbreviates follow the new names too.
2. **Old names still read:** `ObjectKind`'s renamed variants accept their old serialized names (`#[serde(alias = ...)]`), so recorded replays, saves and maps written before still load. A test loads a scenario or command naming the old ones.
3. **Nothing moves:** the kinds hash by their declaration index, which doesn't change: every golden passes un-blessed (rewrite the old names inside the golden and scenario JSON files as text; their hashes stay).
4. **The generated files:** the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`), `docs/playtest/controls.md` and `placeholders.md` (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`); keep what they write.
5. `git grep -niE 'chop.?shop|machine.?shop'` finds only the serde aliases and their test.

## Checks, once each at the end
- the four tests above, by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
RUNNING

## Commit
One commit, `M13-N: the Chop Shop renamed Junkyard, the Machine Shop Grease Pit`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Behaviour:** none changes; no number, no rule.
- **The design** (`artifacts/`): it is already renamed.
- **Goldens:** none may be re-blessed.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- what was renamed (files, identifiers, data files), and the aliases;
- anything left with an old name, and why;
- the checks (each, green or not).
