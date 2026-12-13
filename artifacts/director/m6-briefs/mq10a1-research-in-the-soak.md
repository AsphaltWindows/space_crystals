# Task MQ10a1: research in the soak: the GDO side researches; its counters

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**The phase before you ran out of context reading the soak.** The map below is what it found: start from it. Read only the lines each edit needs, and don't read whole functions you won't change.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aeb73ceefc6e9bdd4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 built the GDO's research:
- the **Arsenal**: Missile Weapons, Barrel Weapons, Field Armor, three levels each;
- the **Career Campus**: Shield Training, Mechanical Expertise, Improved Communications, one-offs;
- **Advanced Mechanics**: Vehicle Plating, Reinforced Structures, three levels each;
- a **tech gate**: the Peacekeeper's Riot Shield needs Shield Training (`Reject::RequiresTech`).

The soak (`crates/sim/tests/pairings/soak.rs` and `soak/`) plays every faction pair with random commands and checks the books, the invariants and its counters. Its GDO side doesn't research yet.

## The design (cite locations, never quote)
`core/tech_and_research.md` (Research > Shared Rules; Tech Gates); `factions/gdo/structures/arsenal.md > Research`; `factions/gdo/structures/career_campus.md > Research`; `factions/gdo/structures/advanced_mechanics.md > Research`; `factions/gdo/units/peacekeeper.md > Riot Shield`.

## The map (line numbers on master, approximate)
- **`soak/fight.rs`:**
  - `EXTRAS` (line 46): the structures each side is given. The labs draw 75 power and an Industrial Powerplant gives 60, so the GDO row gets an Arsenal, a Career Campus, an Advanced Mechanics, a Supply Tower, an Industrial Powerplant and two Generators;
  - add the new kinds to `is_structure` (line 856). `commands` (about line 297) puts every army object into `attackers`: give the new kinds an empty branch, as `Skysling` has;
  - the check at line 705 catches an extra that found no spot;
  - `Fight::carriers` (line 483) is called at line 461. Write the research as a sibling, called after it, preferably in a new `soak/labs.rs`;
  - `Fight` draws no random numbers after `Fight::new`. Build its own rng there from `rng.next_u64()`, after the two existing picks: nothing draws from the soak's rng after `Fight::new` (`soak.rs` line 325), so the other games play as before;
  - `Fight::paid` (line 193) is what the fight's commands paid in Space Crystals, for the books. The research's Supplies go beside it;
  - `RESERVE` (line 108): queue only when the bank covers the price plus it, as the Carriers' arm does, so the step's later commands don't fail;
  - `Fight::after` (line 660) takes the pending counts into the `Tally`, as it does `psion_taken`.
- **`soak.rs`:**
  - `Tally` (line 182), its `add` (229) and `summary` (264);
  - the books (lines 339-358): `Books` (Space Crystals) and `SupplyBooks` open before each step and close after it;
  - `soak_sweep` (line 79): the asserts on the total go after line 152.
- **`pairings/main.rs`'s `gate_takes`** (line 273) panics on any command of the step that the gate refuses: issue only what `sim.validate` takes.
- **Commands:**
  - a queue: `Command::Production { objects: vec![lab], command: ProductionCommand::Research(tech) }`, from `Tech::ALL` where `lab.def().structure.research.offers(tech)` and `sim.validate` takes it;
  - a cancel: `ProductionCommand::CancelProduction` takes the queue's last entry. Cancel only from queues of two or more, so the research under way goes on;
  - a press: `Command::Ability { units: vec![pk], ability: Ability::RiotShield { raise } }`. A raise changes the unit's kind at once (`Ability::RiotShield`'s doc).
- **Events:**
  - `SimEvent::ResearchCompleted`;
  - `SimEvent::Hit`. A hit is raised by a weapon line when its attacker (skip it if gone) holds a weapon (`sc_sim::combat::weapons_in_hand(o)`) whose `upgrade` follows a line its owner has a level in (`sim.research().lines_of(o).level(line) > 0`). It lands on armour raised by a line when the target's `def().armor_upgrade` passes the same test.

## Pitfalls
- **Supplies.** The GDO side starts with 1 Supply, and nothing in the soak brings it more. A one-off costs 150 Space Crystals and 4 Supplies. Give it the means once: a `DebugCommand::SetResources` (absolute values: the bank plus a grant) on the first tick the fight plays. A grant isn't a book entry, so skip that player's books on that tick, with a comment saying why.
- **Timing.** Research's frames are ticks (16 a second), so a level or one-off takes 60 s or more, and the fight lasts 150 s. Queue early, putting Shield Training first in some games, and assert over the sweep's total, not per game.

## Goal, in this order
1. **The books learn research cancels** (test support: `crates/sim/src/testing/build_order.rs`'s `refund_in`, line 310).
   - The sim refunds a cancelled research in full, Space Crystals and Supplies (`sim/producers.rs` line 168; `core/tech_and_research.md > Research > Shared Rules` 6 and 7). `SimEvent::ResearchCancelled { producer, tech, refund }` carries the Space Crystals, and `refund_in` doesn't know it.
   - Make `refund_in` answer a research cancel for both resources: `refund` Space Crystals, and the technology's full Supplies (`tech.def()`'s `supplies`, as `refund_in` already reads a site's price from its def). It answers one resource per event today, so reshape it.
   - A unit test beside the module's others shows both. Commit.
2. **The GDO side researches.**
   - Give it the structures and the grant (above).
   - Queue its technologies at random through the real commands (paid), and cancel some.
   - Its Peacekeepers press Raise and Lower at random, before and after Shield Training. A press the gate refuses for want of the technology (`Reject::RequiresTech`) is counted, not issued (`gate_takes`).
3. **Counters**, in the `Tally` and its summary, as the others are:
   - technologies completed;
   - hits raised by a weapon line;
   - hits on armour raised by a line;
   - presses refused by a tech gate;
   - Raises accepted.

   The sweep asserts each is above 0 on its total when one of its games had a GDO side. Commit.
4. **Docs:** `docs/architecture/sim-scenarios-and-tests-systems.md`, where the soak is described (about line 31): the GDO side's research, the new counters, and the books' research cancels. Cite design locations; never quote them.
5. **The checks**, below.

## Checks, once each at the end
- the GDO side's games of the soak, in release (the first release build takes a while): `SOAK_ONLY=gdo cargo test -p sc_sim --release --test sim_game pairings::soak -- --ignored --nocapture`. Grep its output for `panicked`, `test result` and your counters' summary line;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep, `robustness::seed_sweep`, is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M10-Kt** (tests only): `crates/sim/tests/mechanics_research/` and its lines in `tests/sim_gdo_colonists.rs`.
- **MQ10a2** may start beside you (a transition invariant): `crates/sim/src/testing/invariants/`, `testing/invariants.rs`, `crates/sim/tests/invariants_state.rs`, and the invariants' list in `docs/architecture/sim-scenarios-and-tests-setup.md`.

Keep out of their files.

## Commit
One commit, `MQ10a1: research in the soak: the GDO side researches, its counters, and research cancels in the books`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Code outside `crates/sim/tests/pairings/` and `refund_in`:** a bug the soak finds is reported, with its seed and its first tick, not fixed.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the books' change and its test;
- how the GDO side researches and presses;
- the counters, with their totals in the GDO run;
- anything the soak found (seed, tick);
- the checks (each, green or not).
