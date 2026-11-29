# Task MQc3: M6's playtest guide, its last sections checked

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work", and its client notes on the generated files. Its rules on reading, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

`docs/playtest/m6.md` is M6's playtest guide: one section per new thing to try, each with what to try, what to expect, the design to cite and how to get it, then the known issues and the open questions. MQc2 checked it against what was built, all but nine sections, for lack of budget. Since then three more changes were merged (IA, VE and GO), and a design question was filed (Q0226). A guide that tells a playtester to expect what wasn't built is worse than none.

## Goal, in this order
1. **The nine unchecked sections:** the Prism, the Laser Battery, the Disciple, the Prayer-mobile, the Radar, the Defense System, the Drone Operator, the Supply Tower and the Vault.
   - **The index:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-built-index.txt` lists M6's Built entries, one per line, as the line number in `artifacts/director/plan.md` and the entry's title. An entry runs from its line to the next entry's line. Read the ones a section needs with `sed -n 'A,Bp' artifacts/director/plan.md`, not the whole plan.
   - **The tests** named in an entry show what a line of play does, when the entry is short.
   - **Each "Expect" line:** keep it if the Built entry or a test says so; correct it if they say otherwise; drop it if nothing built says so.
   - **The design docs** say how each thing plays: cite them, don't copy their text.
2. **The latest changes,** in their sections and in the known issues:
   - **IA (Inspire):** its ×1.25 attack speed now goes to every own infantry unit in the cast, and to the attack a Recruit borrows inside a building. Its Built entry is in the index.
   - **VE:** a vehicle given an Enter into a Tunnel goes in from any side, also one that drove up along the Tunnel's face. If the guide has a known issue about it, remove it. Its Built entry is in the index.
   - **GO** (being merged; this summary is all you need): the Specter's orbit is fixed. A glider whose target on the ground lies inside its turning circle flies on until the target is outside it, then turns in. An airborne target, or a fast one, it turns in on as before. Remove the orbit from the known issues.
   - **A new known issue (Q0226, open):** a lone Specter attacking a close target off its heading can be carried out of sight of the target by its loop, and its Attack then ends. Attacking from farther off, head on, or with another unit's vision of the target works.
   - **The questions list:** add Q0226.
   - **Leave the Specter's Q0225 line as it is.** SD is changing that behaviour now (an unarmed Specter's Attack with no Tier 3 Tunnel is taken, then dropped), and the Director updates the line once SD lands.
3. **The checks:**
   - **the docs' test:** `cargo test -p space_crystals --test game playtest_docs`;
   - **and the sim's citation tests, which check the guides too:** `cargo test -p sc_sim --test sim_game design_citations`. Every citation names its file in full, `path/file.md > Section`, never `> Section` alone, and names a heading of that file (`grep -n '^#' <file>`).
   - Lines within 120 columns.
   - The first build in a fresh worktree is slow: one foreground command at a time, with a timeout of at least 30 minutes.

## Commits
- **One commit:** `MQc3: M6's playtest guide, its last sections checked`. Every commit message ends with:
  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Amend after each item. If the budget message comes before the end, amend what you have and list the sections left unchecked.

## Running beside you
- **SD**, an unarmed Specter's orders (the sim, and the client's command panel).

## Don't
- **Code:** don't change it. Don't regenerate `docs/playtest/controls.md` or `docs/playtest/placeholders.md`: the Director does that at the merge.
- Don't edit anything under `artifacts/`. Don't run the full test suite.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the sections checked, and what you corrected or dropped, in a few words each;
- the latest changes: where each went;
- any section left unchecked, and why;
- the docs' and the citation tests;
- anything left.
