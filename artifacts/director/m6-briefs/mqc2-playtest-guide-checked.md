# Task MQc2: M6's playtest guide, checked and finished

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes on the generated files. Its rules on reading, comments, budget and handoff apply. **Your budget is 60 tool calls, a hard limit.**

MQc wrote `docs/playtest/m6.md`, M6's playtest guide, and linked it from `docs/playtest/README.md`, in one commit, `1c3f2bbc`. Its brief, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mqc-playtest-doc-m6.md`, says what the guide is for. MQc ran out of budget before checking what it wrote:
- **It read only the Built entries' titles,** so each section's "what to expect" is thin, and partly unchecked against what was built.
- **Some lines come from the walkthrough's captions and the design docs' headings, not from what was built:**
  - the Hornet's burst, the Dragonfly's field landing, the Bunker's and the First Aid Tent's behaviour, and the Specter's bombs;
  - the Specter, Bastion, Pilgrim and Inspire sections.
- **The citations** (`path/file.md > Section`) were taken from heading names, unchecked.
- **The generated lists** (`controls.md` and `placeholders.md`) were not regenerated, and the docs' test never ran.

A guide that tells a playtester to expect what wasn't built is worse than none.

## First
Cherry-pick MQc's commit into your worktree: `git cherry-pick 1c3f2bbc`. You amend that commit as you go.

## Goal, in this order
1. **The generated lists:**
   - regenerate `docs/playtest/controls.md` and `docs/playtest/placeholders.md` by the commands at their tops;
   - check that each changed only by M6's additions since its last run, and say what changed.
   - The first build in a fresh worktree is slow: one foreground command with a timeout of at least 30 minutes.
2. **Check each section of `m6.md` against what was built:**
   - **The index:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-built-index.txt` lists M6's Built entries, one per line, as the line number in `artifacts/director/plan.md` and the entry's title. An entry runs from its line to the next entry's line. Read the ones a section needs with `sed -n 'A,Bp' artifacts/director/plan.md`, not the whole plan.
   - **The tests** named in an entry show what a line of play does, when the entry is short.
   - **Each "Expect" line:** keep it if the Built entry or a test says so; correct it if they say otherwise; drop it if nothing built says so.
   - **Begin with the lines MQc flagged** (above), then the other sections.
   - **Citations:** each `path/file.md > Section` must name a heading of that file (`grep -n '^#' <file>`).
   - **The design docs** say how each thing plays: cite them, don't copy their text.
3. **The latest changes**, in their sections and in the known issues:
   - **DS,** merged (`e1c52d5a`): a moving vehicle brakes to a complete stop before its deploy's frames start (`systems/mechanics/modes.md > Archetype: Deploy (an order)`). Its Built entry is in the index. MQc's Artillery Rig section and its known issues hedge on it: make them say it as built.
   - **SU and TE,** in the Director's gate, to be merged while you work. Their rows are 0510 and 0511 in the plan's design change table, and their docs are cited there:
     - **SU:** an unarmed Specter's Attack Ground now flies it home to re-arm first, as an Attack does, and its A is live. Ejected unarmed while its network has no Vault, it stays out, circling, until a Vault exists or it is given orders.
     - **TE:** a burrowed Transport given an Enter where it can't surface drives underground toward the Tunnel, surfaces at the first spot on the way, and drives in.
   - **A known issue, being fixed (GO):** a Specter whose target lies inside its turning circle orbits it and never drops its bomb. Attacking from farther off, or head on, works.
   - **Q0225,** open: with no Tier 3 Tunnel, an unarmed Specter's Attack is refused when given.
   - **SM:** the Shadebringer's smoke is laid clear behind it while it drives, so it keeps its sight; parked, it is blind. Its Built entry is the last one in the index.
   - **DF:** an enemy's paths go round a deploying site while it is seen.
   - **The Prospector's group deploy:** R, then a Shift-click per Prospector, one site each in selection order. Placement ends once every Prospector has one.
   - **Q0224,** open: a unit blocked by an obstacle it can't see, such as a structure in smoke, gives up its Move after its re-plans.
4. **The docs' test:** `cargo test -p space_crystals --test game playtest_docs` checks the guides' links. It must pass.

## Commits
- **One commit,** MQc's amended: `MQc: docs/playtest/m6.md, M6's playtest guide`, with the regenerated lists in it. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Amend after each item. If the budget message comes before the end, amend what you have and list the sections left unchecked.

## Running beside you
- **The Director's gate** on SU and TE (the sim).
- **GO** later: a glider's steering, in the sim.

## Don't
- **Code:** don't change it, except what the generators write. If a generator's test fails, report it rather than fixing code.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the generated lists: what changed;
- the sections checked, and what you corrected or dropped, in a few words each;
- any section left unchecked, and why;
- the docs' test;
- anything left.
