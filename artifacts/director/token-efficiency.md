# A more token-efficient way of working (adopted 2026-11-28)

The Director proposed this, based on measurements of this session's transcripts. The user adopted it as written: "just implement whatever proposal you write up". New agents had been paused until then.

**The aim** (the user's): "introducing a brand new mechanic into a 300k lines of code project shouldn't [be] that much more expensive than introducing a brand new mechanic into a 30k lines of code project as long as the working practices, architecture and documentation are effectively and economically organized and made available." So an agent should read the mechanic's own module, its system doc and its design doc, never the codebase at large. Every item below serves that aim.

## Where the tokens went (measured)
- **About 16B input tokens in five days.** Agents account for 94% of them (14.9B over 67k calls) and the Director for 6% (1.0B over 4.5k calls). Agents use about 3.5B a day.
- **What multiplies it:**
  - An agent carries about 223k tokens of context into every call. Every M6 slice agent averaged 216–235k and peaked at about 367k, where auto-compaction kicks in.
  - A slice cost 94M–227M input tokens. ST1, for example, made 963 calls at a 235k average: 227M.
  - Input tokens ≈ calls × context, and the context only shrinks at compaction. So the longer an agent runs, the more each of its calls costs.
- **What fills the context:**
  - 80–90% of agents' tool output is code they read.
  - 38% of the source's characters are comments, mostly quotes from the design and notes on the code's history.
  - `ARCHITECTURE.md` is 712 KB, and every brief told agents to read it.
  - Test output is small. Waiting on tests costs clock time, not tokens.

## The proposal
1. **Short agents** (the biggest lever).
   - Each agent does one phase, sized for roughly 150–250 calls, then stops and hands off.
   - Phases come from the mechanic-first split. A mechanic phase touches one sim system with unit tests. An entity phase assembles a unit from existing mechanics: its def, recipe, panel, client, golden and docs.
   - A fresh agent starts at about 30k. Judging by ST1's own curve, a phase this size averages about 100k, so each call should cost less than half of today's.
2. **Precise briefs.** Each brief names the exact files, types and functions to touch, from the previous phase's handoff and the Director's own greps, so the agent doesn't explore.
3. **Lean reading.**
   - Split `ARCHITECTURE.md` into a core of at most 30 KB plus per-system docs read on demand (X3).
   - Agents find lines with `grep -n`, then read only those ranges. No whole files, no logs.
4. **Lighter comments** (adopted). Cite design sections by path; no long quotes and no history. Clean up the existing comments once after M6, so every later read is cheaper.
5. **Tests** (adopted).
   - While working, agents run only the tests for the code they touch.
   - At the end of a phase, they run one gate: fmt, clippy, the workspace tests and the 6 s seed sweep.
   - The integration suites (computer-player games, soaks, perf comparisons) run at milestone boundaries and for pure refactors.
6. **The right model per phase:**
   - Opus for mechanic phases, refactors, audits, and anything tricky (an answer sweep that changes behaviour, for example).
   - Sonnet for entity assembly, doc-only tasks and QA screenshot passes.
   - Fable still only for a problem that resists two serious attempts.
7. **A budget per phase.**
   - Each phase gets a call budget in its brief, for example 250 calls.
   - Every phase is measured with `m6-briefs/tools/ctx_stats.py` against the M6 baseline: 225k average context and 94M–227M input tokens per slice.
   - A phase that runs well over its budget is stopped and re-planned rather than left to grow.
8. **One agent at a time** (adopted). A second runs only when the two share no code. There are no merges of master in mid-flight, and no conflicts.
9. **The Director's own share (6%).** The Director batches its tool calls, and starts a fresh session at milestone boundaries, with `insights.md` and `plan.md` as the handoff.
10. **The design side** (Q0193): shared mechanics defined once in their own `systems/` docs, with unit docs that compose them. One mechanic doc then maps to one module.

## Measurements since adoption
- **SP's first phase** (launched under the old brief, 251 calls): mean context 213k, past 300k within its first 63 calls; 53M input tokens. **GS1** (768 calls): mean 222k, 160M.
  - **What this shows:** shorter phases bound the number of calls, but **what an agent reads in its first 60 calls sets its mean context**. A short phase therefore only gets cheap if its start is lean.
  - **SP's reading:** about 384k tokens of tool output, spread over code files: `orders/run.rs`, `sim/gate/orders.rs`, `orders/resolution.rs`, `movement.rs`, the client's templates and feedback, each 30–60k characters, read whole. `ARCHITECTURE.md` was only about a tenth of it.
- **GS1b** (the first phase briefed under the new rules: GS1's merge with master and its QA, 103 calls): mean context 155k against the M6 baseline of 225k; 15.9M input tokens. It read lean, about 54k tokens of tool output in all. Its own output was the larger part of its context: 109k tokens of reasoning and the merge scripts it wrote.
- **X3** (Sonnet, the `ARCHITECTURE.md` split, 53 calls): 5.1M input tokens, mean context 97k, about 30k tokens of tool output. It scripted the split and the 180 reference rewrites, so its context stayed small. The old file was 727 KB, about 180k tokens: every agent before m6-common's lean rule read it whole at the start, which explains most of the large first contexts.
- **X4** (Opus, the read-only mechanics audit, 125 calls, plus two read-only helpers not counted here): 19.2M input tokens, mean context 154k, about 77k tokens of tool output.
- **A1** (Opus, three small design answers, 207 calls against a budget of 200): 43.6M input tokens, mean context 211k, max 367k, one compaction. It read lean, about 104k tokens of tool output in all. Its own output was 177k tokens, much of it 82 Edit calls that re-pointed citations and marks. Two lessons:
  - **Cost grows with the square of a phase's length,** because every call carries all the earlier ones. Two phases of 100 calls cost about half of one of 200. Budgets are now about 120 calls, a hard limit, and the large refactors are split into a data phase and a behaviour phase.
  - **Mechanical sweeps go in one command,** a `sed -i` per pattern, never one Edit per site (m6-common's new rule). Where a sweep needs no judgement, the Director runs it with a script before the phase starts.
- **A2** (Opus, 105 calls): 17.7M input tokens, mean context 169k, output 130k. A brief that misread the design cost a phase: see insights, 2026-11-28. A wrong reading is the most expensive mistake a brief can carry, because the phase does all its work on it.
- **A2b** (Opus, 96 calls): 12.5M, mean context 130k. **A2c** (Opus, 63 calls of a budget of 80): 6.9M, mean context 110k. A short phase with a narrow brief stays cheap: A2c's cost per call was two thirds of A2's.
- **A3** (Sonnet, tests only, 80 calls, counting a 13-call follow-up): 8.6M, mean context 108k.
- **B1** (Opus, a bug, 82 calls): 7.5M, mean context 91k. A bug phase with a narrow brief and one quick repro stays well under the slices' costs.
- **SP2a** (Opus, a mechanic, 147 calls against a budget of 110): 24.5M, mean context 167k, peak 282k. It finished its whole scope instead of stopping at 80% and handing off; its last 40 calls ran at 250k+ of context. Had it stopped at 110 and handed off to a fresh agent, the phase would have cost about 17M.
- **Budgets are enforced from now on** (2026-11-28, after SP2a): the brief's "hard limit" alone doesn't stop an agent. On each launch the Director arms `m6-briefs/tools/watch_budget.sh <agent> <80% of the budget>` as a background command. When it fires, the Director tells the agent to finish at a green point, commit, and hand off the rest. The wake-up and the message cost the Director about two calls, against several million tokens for an overrun. The Director stops the watcher with TaskStop if the agent finishes first.
- **B2** (Opus, a bug, 104 calls, launched before the watcher): 14.9M, mean context 144k. **SP2b** (Opus, a small mechanic, 61 calls, the first phase watched): 7.0M, mean context 114k. The watcher's message at 49 calls brought it in at 61.
- **SP2c** (Sonnet, an entity phase with QA, 79 calls of 120): 9.8M, mean context 124k. M6-SP's phase 2 cost 41.3M in all, over three phases (24.5M, 7.0M, 9.8M), against 94M–227M for a whole slice before the new way of working.
- **R1a** (Opus, a refactor, 119 calls of 120): 18.2M, mean context 153k. Its watcher fired at 100 calls (it checks once a minute), and R1a spent the rest on fixes without finishing its gate, so the Director ran it. Briefs now tell agents to run the full gate before the 80% mark, not after.
- **SLa** (Opus, a mechanic, 102 calls of 100, four of them a commit asked for afterwards): 13.5M, mean context 132k. It ran its gate before the end, but its last call, a chained commit, was refused as too complex to verify. Launch prompts now have agents commit with simple commands (`git add -- <paths>`, then `git commit -F <file>`).
- **R1b** (Opus, a mechanic and refactor, 85 calls of 120): 12.6M, mean context 149k. It ran its full gate with `--no-fail-fast` before finishing, and handed back green.
- **SLb** (Opus, a small mechanic fix, 44 calls of 50): 4.3M, mean context 97k. The SL chain's two mechanic phases cost 17.8M together.
- **The watcher's interval:** it checked once a minute, and SLc (Sonnet) was at 116 calls when it fired at a threshold of 104. It now checks every 20 s.
- **SLc** (Sonnet, an entity phase, 161 calls against 130): 32.7M, mean context 203k, against SP2c's 9.8M. It went on for 45 calls after the 80% message, and still left the QA shots and its last gate undone. Its scope was too big: the unit, a golden, a new beam drawing, the panel, docs in four places, and SLa's leftover tests and docs, folded in by the Director. **Lesson:** don't fold one phase's leftovers into an entity phase that already has a golden, client drawing and QA. Give leftovers a small phase of their own, and keep QA a separate pass (SLqa: 30 calls, no code).
- **SLqa** (Sonnet, a QA pass with no code, 18 calls of 30): 0.9M, mean context 48k, for three screenshots. A separate QA pass costs a few percent of an entity phase.
- **R2** (Opus, a mechanic, 109 calls of 120): 17.0M, mean context 156k. The landing and carrier refactor (R1a, R1b, R2) cost 47.8M in all.
- **GS2** (Sonnet, an entity phase, 81 calls of 120): 11.6M, mean context 144k. With R2's mechanics (17.0M), the Chopper's unit transport cost 28.6M, against 94M–227M for a whole slice before.
- **GS2qa** (Sonnet, a QA pass, 13 calls of 30): 0.6M. **SRa** (Opus, a mechanic, 115 API calls, 124 tool uses of 120): 19.0M, mean context 165k (p90 278k). It ran out before its golden, docs and perf check, so a mechanic with a golden needs more than 120 calls, or its golden in the next phase.
- **AQ** (Opus, 96 API calls of 110): 10.8M, mean 112k; handed back red. **A4** (Opus, 70 API calls): 6.8M, mean 98k. **A4b** (Sonnet, 34 API calls): 2.1M, mean 61k. Three of four phases today stopped before their full test run finished: a mechanic phase needs its gate started by about 60% of its budget.
- **AQb** (Opus, 101 API calls of 120): 14.4M, mean 142k, max 238k; handed back red. **A rule that moves many tests is expensive when the tests write its numbers by hand.** AQ and AQb spent 25M, most of it on scenario tests and goldens set to the old reach. Two remedies:
  - a shared test helper that places units from the rule (AQd's, in `sc_sim::testing`);
  - the finishing work split by file group (AQc the goldens, AQd the tests), so that no context grows much past 150k.
- **R3a** (Opus, 101 API calls of 110): 18.1M, mean 180k, max 315k. A 47-file mechanic phase: its context grew past 300k. A phase that size should be split in two.
- **AQc** (Opus, 75 API calls of 100): 6.9M, mean 92k, max 151k, for 6 goldens re-tuned. That's about a million tokens a golden, with a narrow brief and one file group.
- **AQd** (Opus, 72 API calls of 90): 8.0M, mean 111k, with none of its 8 tests fixed. The brief proposed a per-test tuning that doesn't exist. A brief should check that the mechanism it proposes exists (one grep) before an agent spends its budget finding out.
- **AQc2** (Opus, 48 API calls of 60): 3.4M, mean 70k, for 4 goldens. **R3b** (Opus, 83 API calls): 9.7M, mean 116k, for a 14-file mechanic, green at its own gate. Small, focused phases with a precise handoff cost a third to a half of a broad one.
- **R3c** (Opus, 73 API calls of 80): 8.3M, mean 113k; it never reached the full gate. The Director's fixes after it (the landing spot, the ability rule, the client's two matches, the tests and the citations) took about 25 of his own calls, at about 120k each: 3M, roughly a third of the phase. A brief that names the client's exhaustive matches, and a 60% gate that is actually run, would have saved most of it.
- **The Director's own calls** average about 228k of context (2026-11-28: 501 calls, 114M input tokens); its share of all input tokens is 7%. So a mechanical job of more than about five calls is cheaper as a small Sonnet agent with a precise brief and the sweep tools, at about 50k a call, than done by the Director. The citation sweeps took the Director about 15 calls (about 3.4M); a small agent would have needed about 0.7M.
- **Hub files.** Of 257 slice commits, about 20 central files were edited by 17–37 slices each: `invariants.rs`, `defs.rs`, the panel templates, `sim.rs`, `phase.rs`, `orders/run.rs`, `resolution.rs`, `events.rs`, `feedback.rs`, `gate/orders.rs`, and others. Each is 300–600 lines of long, comment-heavy lines, and every slice reads them whole.
  - That is how a 300k-line project ends up costing more per mechanic than a 30k-line one: a new mechanic is wired through the same central matches and lists.
  - **X4 now also proposes** how a mechanic can register in one place (one module per order kind or ability, behind a trait or a table). The design side matches it: `systems/mechanics/` has one doc per mechanic, with archetypes (0471, 0472).
- **The cause of the large starts** (found 2026-11-28): m6-common replaced only two items of m5-common's "Read first". So every M6 agent was still told to read all of `ARCHITECTURE.md` ("It is binding"), parts of the M5 plan, and the M3 and M4 plans' technical decisions. With `m6-plan.md`'s §A, §C and §D and about 23 question files on top, that is over 200k tokens before the first line of code, which matches the measured starts. **m6-common's "Read first" now replaces all of it:** read what your brief names, found by grep.
- **Levers, in order:**
  1. lean starts: precise briefs naming the exact functions, and no reading lists;
  2. the hub refactor (from X4);
  3. X3;
  4. the comment cleanup, since comments are 38% of the characters read.

- **Effort levels** (the user, 2026-11-28: "You can experiment with the effort level of phase actors"): R3b's brief, run three times from the same base with the same budget of 80 calls.

  | Run | Calls | Input | Output | Result |
  |---|---|---|---|---|
  | The original, `max` | 83 | 9.7M | 75k | gate green after its own fixes |
  | Replay, `high` | 82 | 8.7M | 48k | gate unfinished when stopped; it then fails one test |
  | Replay, `medium` | 76 | 8.5M | 48k | gate unfinished at its budget; it then fails one test |

  - **The code:** all three build the same Docked carrier and test the brief's eight cases; no golden moved.
  - **The failing test** is the same slip in both replays: a relative citation (`> Docked carrier`) in a module whose doc names no file. The original made it too and fixed it in its gate.
  - **Medium** also departs from the design once: it lets any light infantry of the Pilgrim's owner board, where `factions/cults/units/pilgrim.md > Carrying` names the Cults' kinds.
  - **AQe2,** at `high` (74 calls, 115k tokens out), finished its gate green and handed off cleanly.
  - **The saving:** `high` cuts output by a third and input by a tenth, about 10% of a phase's cost, since output is 20–35% of it. `medium` saves nothing more and slips once on the design.
  - **Settled:** Opus phases run at `high` (the Agent tool's `effort`); `max` only for a phase that has failed once. Sonnet phases keep their default.

## When agents resume
1. **X3,** the `ARCHITECTURE.md` split. It runs alone, and mostly by script.
2. **X4,** the read-only audit of mechanics built for one unit, with a context budget.
3. **The rest of GS1 and SP,** from their handoffs, as short phases.
4. **The refactors X4 puts first,** then M6's remaining slices as mechanic and entity phases, in chain order.

## Settled
1. **Agents resume under this way of working.** X3 runs alone once GS1 and SP have handed back; the X4 audit, which is read-only, may run beside it.
2. **Models:** Opus or Sonnet by phase, as in item 6.
3. **The call budget:** 250 calls per phase, given in each brief. An agent that reaches it stops at a green, committed point and hands off.
