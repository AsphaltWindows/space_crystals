# Task M10-E2: finish M10-E (work speed and repair price): compile, the checks, the repair test, the docs

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M10-E's work in progress (one commit, `a1836b76`), seed your build cache from its worktree (idle, built at master's code), and build, in the background:
`git cherry-pick a1836b76 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a415b23bda996a502/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M10-E stopped (written, **never compiled**)
- **Data** (`crates/sim/src/defs/research.rs`, re-exported from `defs.rs`):
  - `TechDef::effects: &'static [Effect]`, empty on the Cults' four;
  - `Effect::Work { kinds, job: Job, time: Ratio }` and `Effect::RepairPrice { kinds, price: Ratio }`;
  - `Job` (Build, Repair, Purchase) with `Job::done_by(&UnitDef)`;
  - `Ratio { num, den }` with `ONE`, `then`, `frames` (round to nearest, at least 1), `step` (`ceil(RATIO_ONE × F / F')`, exactly `RATIO_ONE` at 1), `speed()`, `of(x)`, `max`.
- **The lookup:** `crates/sim/src/work_speed.rs`: `WorkSpeeds::of(players)`, queried with `time(owner, kind, job)` and `repair_price(owner, kind)`. It returns 1 at once with no effects or no owner. Also `from_effects` for tests, `NONE`, and `Sim::work_speeds()`.
- **Sites** (`sim/sites.rs`):
  - a held worker's site steps at its worker's rate;
  - a Recruits site adds up each builder's own step (`spot_work::counts` became `spot_work::sums(…, weight)`);
  - `Builder::Tunnel` stays at `RATIO_ONE`.
- **Purchases:** `stock::step` takes `&WorkSpeeds` (callers: `sim/drones.rs`, `stock/tests.rs`).
- **Repairs:** a pure `repair::restore(hp, max, terms, Crew { free, paid, price }, crystals) -> Restored { hp, pays, broke }` in `hp_restoration/repair.rs`, called by `Sim::repair` and the crew sums in `sim/repairs.rs`. Each repairer adds its repair speed; the paying ones pay the dearest of their price ratios (a Placeholder mark).
- **Tests written:** `work_speed/tests.rs` (80 → 53, 160 → 107, 320 → 213; two workers; mid-job; unlisted worker; effects multiplying; no techs), and `stock/tests.rs` `a_purchase_follows_its_owners_work_speed_at_once`.

The phase's design locations: `factions/gdo/structures/career_campus.md > Mechanical Expertise`, `systems/mechanics/hp_restoration.md` (the Repair archetype), `core/tech_and_research.md > Research > Shared Rules`, change entries 0596 and 0597. Cite them; never quote them.

## Goal, in this order (amend after each)
1. **Compile** and fix what fails, without changing what the code does.
2. **No behaviour change without research:** `cargo test --workspace --test sim_golden`, all 61 passing **without re-blessing**. The sites' sums and the repair's restructure must give bit-identical results with no effects: a float summed in another order can differ. If a golden moves, find the difference and make it identical; don't re-bless.
3. **Checks** in `crates/sim/src/ruleset/check.rs` (`tech_bounds`):
   - refuse a `Ratio` with `num` or `den` 0;
   - refuse an effect on a kind whose `UnitDef` can't do its job (`Job::done_by`; a `RepairPrice` needs a repairer).

   One test each in `ruleset/check/tests.rs`.
4. **The repair test** on `repair::restore` (in `hp_restoration/repair/tests.rs` or beside the function), with the Armory's terms (240 frames, price 100, MaxHP 300) and a crew at speed 1.5 and price 2/3:
   - a full repair takes 160 ticks and pays ceil(200 / 3) = 67;
   - the spend per tick is within a crystal of the base (100 over 240 ticks);
   - two such Engineers take 80 ticks.
5. **Docs** (cite design locations, never quote): `docs/architecture/production.md` (the Research bullet, about line 308: the effects), `economy.md` (the repair step, about line 261) and `tick-pipeline.md` (sites about line 182, stocks about line 212).
6. **The checks**, below.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-B** (weapon-line damage): `crates/sim/src/combat*`, `defs/units/attack.rs`, `augmentation/levels.rs`, `economy/defeat.rs`, `testing/invariants/augmentations.rs`. Keep out of those.

## Commit
Amend M10-E's commit as you go. Its subject at the end: `M10-E: work speed and repair price: research that makes building, repairing and buying faster or cheaper`, with ` WIP` dropped only when every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design**; GDO technologies or unit data (M10-J2); client work; AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only M10-E's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the compile fixes;
- the goldens (all 61 without re-blessing, or what you found);
- the checks added and their tests;
- the repair test's numbers;
- the docs changed;
- the checks (each, green or not);
- anything left.
