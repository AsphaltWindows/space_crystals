# Director Insights

## Decisions with the user (2026-11-23, first session)
- **Old prototype deleted** (`artifacts/developer/`, 67K LOC). Nothing salvaged as code. Recoverable from git tag `pipeline-archive`. Survey verdict: its failures were architectural (logic tied to frame time, `Transform` as source of truth, tiles as entities, components used as events, untestable time), not caused by Rust/Bevy.
- **Stack: Rust + Bevy 0.20.1** (was 0.17 in the old docs). Considered Godot+C#, TypeScript/browser, Unity. Chose Rust/Bevy because the user will NOT hand-tune visuals (so an editor adds little), wants max agent QA-ability and strict mistake-catching. Godot's editor value = human visual authoring only; agents tune visuals via file edit → render → screenshot, which needs no editor.
- **Bevy upgrade policy**: stay at most one release behind; upgrade at milestone boundaries soon after each release. Only `crates/game` depends on Bevy, so upgrades stay contained.
- **Rust toolchain pinned** per repo in `rust-toolchain.toml` (1.100.0); the user's global default is untouched. Bump together with Bevy.
- **Edition 2024**, Cargo workspace at the repo root: `crates/sim` (package `sc_sim`) and `crates/game` (package `space_crystals`, the binary).
- **Game logic is a plain Rust library with no Bevy dependency** (`sc_sim`). Bevy only draws, handles input and the HUD. Engine is swappable.
- **Opponents: undecided, kept open.** The sim is deterministic (same inputs → same game) for replays, reproducible bugs and possible lockstep later. During development the user controls all sides via debug keys. AI vs online decided later.
- **Art direction (user, 2026-11-23): 2.5D pixel-art sprites like StarCraft 1 / AoE2.** Sent to the Designer as Q0001 (projection, facings, building orientations). Until then: placeholder shapes, straight-down camera, but client conventions are SC1-style (square grid; y-sorted draw order; sprites anchored at ground position).
- **Generated art with user sign-off**: per-asset review page (claude.ai artifact with a db capability: approve/reject/comment, stills + animations at game speed + in-game context screenshots); agents read verdicts back. Tooling (PixelLab MCP for directional pixel sprites; or Blender+blender-mcp+3D generator; image-model API for textures/icons) is chosen at the art milestone — user must create accounts/keys.
- **Max agent QA-ability is a core requirement**: headless deterministic scenario tests, an in-game QA driver (scripted inputs, fast-forward, state/HUD dumps, screenshots), screenshot checks, replays of the user's sessions.

- **Map editor**: built first as a dev tool (M0-C), then designed by the Designer with the user (`core/map_editor.md`: map types, creation settings, generated symmetry, per-faction Starting Layouts, custom presets). It is now a spec'd feature, so editor behaviour questions go to the Designer.

- **Milestone order (user, 2026-11-24):**
  1. finish M3;
  2. M4 Syndicate;
  3. M5 Cults.

  The user wrote "then M4 Cults", read as M5. The user keeps feeding designs to the Designer, so expect incremental change entries mid-milestone.
- **One playtest, when all four factions are done:** GDO, Colonists, Syndicate and Cults. Until then QA is by the agents: walkthroughs, goldens, soaks and screenshots.
- **The playtest's form (user, 2026-11-25):** hot-seat (one person plays both sides, switching with F2), started from the command line. No AI opponent and no start screen for it; either would be a later decision.
- **The art pipeline waits** until the gameplay design is mostly final.

- **Design principle (user, 0223): default behaviour is predictable, not optimal.**
  - No algorithm that optimises behaviour for the situation. Managing bottlenecks is the player's job.
  - Briefs must not ask agents for clever crowd or flow logic. When a design leaves a case open, propose the simplest predictable rule.
  - M3-G2's indefinite wait was removed for this reason.

## Codebase
- Layout and rules: `ARCHITECTURE.md` at the repo root is the 20 KB core every sub-agent reads in full (X3, `830462ab`; it was 727 KB). The per-system rules are the 29 files of `docs/architecture/`, indexed in the core's *System docs*. Most are one section of bold-led paragraphs, up to 56 KB, so a brief names the file and a grep keyword, never the whole file. The citations gate checks that every architecture reference names a heading.
- `cargo run` = game; `cargo test` = both crates (both are default-members).

## Environment facts
- Fedora 43, X11 session (`DISPLAY=:0.0`), Intel Arc 130V/140V iGPU (laptop), Vulkan ICDs: intel (ANV) + lavapipe (software). 8 cores, 30 GB RAM.
- Missing dev headers: alsa-lib-devel, systemd-devel (libudev), libX11-devel, wayland-devel. → Bevy built with `default-features = false`, no `audio`, no `bevy_gilrs`, no `wayland`. x11 works via dlopen. Audio later needs `sudo dnf install alsa-lib-devel` (ask user).
- Installed: node 22/npm, python3.14 + Pillow, ffmpeg, ImageMagick, vulkaninfo, glxinfo. Not installed: Blender, uv, Xvfb, Godot, dotnet.
- **The scratchpad is on a `/tmp` tmpfs with a 12.6 GB quota** (found 2026-11-26, when M5-N7 hit "Disk quota exceeded" at about 13 GB).
  - Delete merged slices' scratchpad folders after each merge. Keep the briefs, the plan edits and `tools/`.
  - Perf binaries go in the repo's `target/perf/`, never the scratchpad. `m5-common.md` tells agents so.
  - Remove with guarded paths (`"${S:?}"/...`). The safety check refuses an `rm` whose variable could expand to empty.
- Bevy 0.20.1 feature bundles: `default_app`, `default_platform`, `2d_bevy_render`, `ui_bevy_render`, `dev`. `mouse`/`keyboard` input features come transitively via `bevy_winit` → `bevy_window`.
- Bevy release history: 0.17 Sep 2025, 0.18 Jan 2026, 0.19 Jun 2026, 0.20 Oct 2026 (0.20.1 Oct 28). Agents' training knowledge ends ~0.18/0.19 → always verify Bevy APIs against `~/.cargo/registry/src/*/bevy_*-0.20.1/` source.

## Lessons carried over from the old prototype (technical)
- One update must equal one sim tick in tests; never let tests depend on wall-clock time (prototype's fixed-step systems never ran in tests).
- Cache mesh/material handles; never create assets per indicator/projectile (prototype OOM).
- Repath attempts must be capped; A* closed-set/tie-breaking must be correct (prototype exponential open set; zigzag paths from equal-cost parent overwrites — keep a best-cost map).
- Arrival radius must exceed one tick of travel or units overshoot/oscillate.
- One movement pipeline; commands strictly ordered before movement (two pipelines caused races).
- Damage must accumulate (list of hits), never be a single overwritable slot (second hit in the same frame was lost).
- Fog rendering: one texture updated on change, not per-tile materials.
- Occupancy must be domain-aware (underground expansions don't block surface units).
- Bevy: keep systems small (16-param limit hurt the prototype's UI code); use Resources, not `Local`, for state tests must set; direct `ButtonInput` presses get cleared before game systems run headless — inject input through our own input layer.
- Rust: `f32::abs(x)` when inference fails on `(x - 1.0).abs()`; don't have both `foo.rs` and `foo/mod.rs`.

## Working style agreed with the user
- **AI strength is last in priority** (the user, 2026-11-28: "Don't bother working on making the AIs stronger. That's a very last mile priority"). The AI games' outcomes are reported, not required, as of `1f232aba`. A changed outcome is examined only for a regression in the sim.
- **The process from 2026-11-28 (the user's decisions, after the Director measured agent contexts):**
  - **One slice at a time,** each dependency chain in order ("If there's a long chain of dependency requirements we should just do it modularly and sequentially"). A second slice only when the two share no code, and never two of one chain.
  - **Mechanics first:** "most unit additions should more or less be a compilation of existing mechanics into a new entity. If it requires a new behavior [...] that mechanic should be introduced first as a dependency independently". A new behaviour is a **mechanic** phase (sim, generic, driven by def data, shaped for every unit the design gives it, unit-tested); the unit is an **entity** phase (def, recipe, panel, client, QA, golden, docs). When a design change adds a unit with a new mechanic, plan the mechanic as its own slice.
  - **Phases** are run by fresh agents and merged one by one; each report ends with a Handoff for the next phase.
  - **Tests:** agents run targeted tests while working, then fmt, clippy, `cargo test --workspace` and the 6 s seed sweep once at the end. The Director runs the same gate at each merge and stores the perf binary. ai_games, the soaks and perf A/Bs run between milestones (MQ), with the stored perf binaries for bisecting.
  - **Comments:** full-path design citations and `Placeholder (...)` marks; no long design quotes, no history (git and the plan hold it). Existing comments are cleaned in one pass after M6.
  - **`ARCHITECTURE.md`** becomes a short core plus `docs/architecture/` (slice X3). Briefs tell agents to read the core and only the docs their phase touches, with `grep -n` then line ranges. Done (`830462ab`).
- **The way of working since 2026-11-28 is `artifacts/director/token-efficiency.md`** (adopted by the user as written): short phase agents with call budgets (usually 250), precise briefs, lean reading, Opus or Sonnet by phase, one agent at a time. Measure every finished phase with `m6-briefs/tools/ctx_stats.py` (and `token_split.py` for the Director's share), and revise the doc when the numbers say so.
- **Counts merge silently** (SP's merge, 2026-11-28): when both sides change a count to the same number (`Planned::ALL`'s `[Planned; 27]`) while removing different entries, git merges without a conflict and the build breaks. After every merge, check each count against its list. The gate catches it, but only after a full build.
- **`checks.sh <label> <worktree> gate`** runs the merge gate only (fmt, clippy, the workspace tests, the seed sweep); without `gate` it also runs ai_games. Under the new process, ai_games runs between milestones and after a change that moves the computer players' games (A2).
- **The design's `systems/mechanics/`** (0471, 0472, answering Q0193): one doc per shared mechanic, with archetypes and per-unit parameters. Map each to one code module. A slice that uses a mechanic builds on its module, and a refactor phase shapes the module first when it isn't one yet.
- **Agent cost is calls × mean context** (measured 2026-11-28 with `m6-briefs/tools/ctx_stats.py` and `ctx_table.py`, which read a finished agent's transcript in `~/.claude/projects/<project>/<session>/subagents/` and print only aggregates). Every M6 slice agent averaged 216–235k tokens of context and peaked at about 367k, its compaction point: 94M–227M input tokens a slice. Reading code was 80–90% of tool output; test output was small. Shorter sessions (phases) are the main lever; compare each phase's numbers against these.
- **This session is for discussion, planning, triage and short checks.** All hands-on work (code, docs, builds, debugging, reviews) goes to background sub-agents with self-contained briefs that return short reports (≤15–20 lines). Never pull build logs or whole files into this session; grep and tail instead.
- **Models**: sub-agents run on Opus by default. Use Fable for the hardest pieces (M1 pathfinding/movement/collision, stubborn bugs); it costs ~2× Opus per token and runs slower. The user may override.
- **The Opus movement trial** (user, 2026-11-26): H1 (gliders) runs on Opus to test whether movement slices need Fable.
  - Opus does the routine work (scenario scripts, QA runs, screenshots) equally well. Any difference is in designing movement rules and diagnosing stuck units.
  - Until H1 there was no side-by-side comparison. In M1, the one recorded comparison, a Fable slice used about 1.5x the tokens of a similar-length Opus slice, at 2x the price.
  - The rule for the trial: a movement problem that resists two serious attempts becomes an `#[ignore]`d test and a precise report, and only that goes to Fable.
  - If H1 goes well, V1 and V2 run on Opus too.
  - **The result (2026-11-26): passed.**
    - H1 met every acceptance point on Opus, in 617 tool uses over 2 h 14 min.
    - One movement problem took a second attempt (six Sparrows converging; CIRCLE_PULL from 1 to 0.5), and nothing went to Fable.
    - Review found only design questions (Q0148).
    - **V1 and V2 run on Opus.** Fable stays for a problem that resists two serious attempts.
- **Ultracode/workflows: off for now.** Suggest a workflow per task when it fits (milestone review with verification, batches of independent units or sprites); the user opts in with "use a workflow".
- **Parallel coding agents use `isolation: "worktree"`**. They seed `target/` with a reflink copy (btrfs; a cold Bevy build takes ~7 min), commit on their own branch, and the Director reviews and merges.
- **Push frequently** (user, 2026-11-25): "Don't forget to commit and push frequently!"
  - Push `master` to `origin` (GitHub, `AsphaltWindows/space_crystals`) after each merge and each bookkeeping commit.
  - Scan the unpushed diff for secret-like strings first.
  - Never push agent worktree branches.
  - Never push the Designer's uncommitted work. A push only sends commits, and the Designer commits its own.
- **Code organization** (user, through 0282, 2026-11-25), quoted: "keep the code **organized and modular** ... Once testing starts we want to experiment and make changes rapidly and accurately ... per-unit and per-structure definitions living in their own modules, data and tunables kept apart from logic, and shared mechanics (deploy model, toggles, AoE) implemented once and reused." New kinds go in their own modules. Design citations use the per-object doc paths (`factions/<f>/units/<unit>.md`).
- **Tuning data** (user decision, 2026-11-25: "Modules now, data files at playtest").
  - **M4-R, now:** one Rust module per unit and per structure, with tunables in their own modules.
  - **At playtest,** after the four factions, hot-reloadable data files come in so numbers can be tuned live.
  - Keep defs as plain, serde-ready data structs, so that step stays cheap.
- **Economy testing is the user's** (user, 2026-11-26): "So much of it has to do with build orders and optimizations and that would be more effectively tested by me."
  - No more economy comparisons or oracle reruns. The oracle stays as an on-demand tool: its tests are ignored, and its pins aren't maintained (M5-P3).
  - The pairings tests still check that every faction's workers gather, and the goldens still catch sim changes.
  - Q0146 sent the last figures to the Designer and asked to close the Economy check.
- **Computer opponents** (user, 2026-11-26): the user wants basic AIs for the next playtest, since timings are hard to test by switching sides. They are the crate `crates/ai` (`sc_ai`). 0402 (Q0147) made them a playtest tool with fair knowledge. A1 built the framework and the GDO (`168dadc0`); A2a–c added the other factions, and A2d (`0111cc8e`) the rush profile and three economies that spend their income.
  - **The reference table since A2d** is `scratchpad/a2d_ai_games.txt`: 192 rows, 13–18 minutes. Compare every later slice's `ai_games` with it, using `strip()`, not S7's 144-row table. A slice that changes the sim and moves rows becomes the new reference once merged.
  - **Known weak spots, left for A3 or the playtest:** the Syndicate's and the Colonists' standard can't beat the GDO's passive in 20 minutes, and the Cults lose to the GDO's standard.
  - **Adding a faction** is one module behind `FactionAi` plus its `HOOK`. Shared-layer changes must keep the GDO's `ai_games` rows identical (dev_skirmish 10:36, 11:25, 7:16; playtest.json 7:41, 12:28, 5:55); the games are deterministic, so any drift shows.
  - **Judge a computer player by its economy, not only its wins.** A2b and A2c each beat their passive mirror, yet left income unused: the Syndicate gathered at one hatch, and the Colonists sat at their Beacon Capacity cap with 882 SC banked at 3:00. A brief for an AI slice should give income or bank targets. Their behaviour is the Director's placeholder (0402), so such calls are the Director's, not the Designer's.
- **Keep building while the user can't playtest** (user, 2026-11-26): "I might not be able to playtest for the next 24 hours so just continue with the milestones work". The user also approved N7 and K ("N7 and K yes").
  - **The Director's reading:** finish M5's remaining slices in dependency order, then M6 = 0366–0369, the GDO's and the Syndicate's remaining content. The user was told and can redirect.
  - Planning spike M6-P drafts M6's plan meanwhile; it reads and writes only, so it runs as a fourth agent without builds.

## Lessons learned (process)
- **Never start a Bash command with a bare `cd`** into another directory, whether a worktree or a docs folder (`cd dir && grep …`). The session's cwd persists, and it slipped twenty-three times (the twenty-third, 2026-12-07, `cd artifacts/designer/design && wc …` to survey the design: read with paths from the repo root, `wc -l artifacts/designer/design/…`; the twenty-second, 2026-12-01, `cd $S/briefs && python3 - <<EOF` to edit a brief: give python the file's absolute path; the twenty-first, 2026-12-01, `cd $W && python3 - <<EOF` to edit a stopped agent's worktree, then cargo: for an edit, give python the worktree's absolute paths and run cargo in a subshell; the nineteenth and twentieth, 2026-11-29, both to run cargo in a worktree: wrap it as `( cd $W && cargo … )`) (the eighteenth, 2026-11-27, `cd $WT && cargo fmt --all --check` mid-command, after a python edit of the combined Mb+GR worktree: a `cd` anywhere in a command carries over, not only at its start, so a subshell `( cd "$WT" && … )` or `cargo --manifest-path` is the way; the seventeenth, 2026-11-27, `cd artifacts/designer/design/factions/gdo && grep …` to check four GDO docs for Q0182: a skim again, so a `D=<path>; grep … $D/…` variable would have done; the sixteenth, 2026-11-27, `cd <x1a-int> && cargo test --no-run …` to build X1a's perf binary: the harness again made the worktree the primary directory; the fifteenth, 2026-11-27, `cd …/artifacts/designer/design && grep …` for the minimap alert's rule, and the fourteenth into N6's worktree: both were quick skims, so give grep the absolute path; the thirteenth, 2026-11-26, `cd <N2's worktree> && wc … && grep …` while skimming N2's occupants code: the harness then made the worktree the session's primary directory and warned against leaving it, which doesn't apply to the Director, until `cd /home/iv/dev/space_crystals` put it back. Skim a worktree with `git -C $WT …`, `grep … $WT/<path>` or `( cd $WT && … )`; the twelfth, 2026-11-26, `cd <L's worktree> 2>/dev/null; …; cd /home/iv/dev/space_crystals && …` while measuring comment widths: a leftover first `cd` that the same command undid, so the cwd didn't move, but it was still a slip; the eleventh, 2026-11-26, `cd …/artifacts/designer/design && ls systems/controls/; grep …` while finding where 0370 moved U1's turret sections: grep from the repo root with the full path; the tenth, 2026-11-26, `cd …/artifacts/designer/design && for f in …; grep` while listing the headings of the files 0370 split: use `grep … artifacts/designer/design/<path>` from the repo root; the ninth, 2026-11-25, `cd <worktree> && python3 …` while inspecting a golden in M5-B's worktree: use `( cd $WT && … )` or absolute paths; the eighth, 2026-11-25, `cd …/artifacts/designer/design && grep …` while checking question drafts; the seventh a design-path check, 2026-11-25: check paths with `[ -f artifacts/designer/design/$f ]`, never by cd-ing there). Use a subshell `( cd $WT && … )`, `git -C`, `--manifest-path`, or absolute paths. `cd /home/iv/dev/space_crystals && …` is fine. If it slips, run `cd /home/iv/dev/space_crystals` at once.
- **Folding design changes into a running agent with SendMessage works.** M0-D absorbed 0012/0013 and four review findings mid-task. Give exact file:line references and the fix direction.
- **Parallel agents**: give each the other's areas as a "don't touch" list, and carry cross-cutting state (e.g. the debug switch) through a separate type, so the integration merge stays small.
- **Typical cost**: an editor-sized task takes about 1 hour and 150–250k agent tokens; a read-only review takes about 25 minutes and 170k.
- **M1 slice costs**: S (selection, Opus) took 41 min and 350k tokens; D (collision, Fable) 41 min and 520k; W (combat, Opus) 51 min and 210k. Three parallel worktree agents with disjoint areas, each told to merge master before finishing, integrated with no Director-side conflict work.
- **Never `cd` in Bash, not even into `artifacts/director`**: it moves the session's working directory. Use absolute paths or a subshell.
- **Merge pipelines must fail loudly.** `git merge --ff-only X | tail -1 && git worktree remove ... && git branch -D X` took the exit status from `tail`. When master had moved, the merge failed, yet the branch was deleted anyway; the work was recovered from the commit id. Use `set -o pipefail`, or don't pipe the merge.
- **Deferring design changes until they can be verified**: 0033 rotation and 0035 collision response need long or accelerating units to test, so they wait for the vehicles milestone. This is recorded in plan.md.
- **The Bevy default UI font has ASCII glyphs only** ("°" and "×" show as boxes). Use ASCII in UI text until a font is added.
- Agent worktrees (`isolation: "worktree"`) live in `.claude/worktrees/` (gitignored) and showed the last *pushed* commit at creation, then caught up to local master. Briefs tell agents to `git merge --ff-only master` first anyway. Check `git worktree list` after launching.
- `git add -A <dir>` fails for an already-staged deleted directory; pass it only to `git commit -- <paths>`.
- **Tests must not depend on machine speed.** With several agents building in parallel, the load average reaches about 22. Wall-clock assumptions then flake: "one update at Max pace reaches the end" failed under load. So did perf numbers: master's `movement_perf` measured from 0.57 to 3.7 ms mean. Judge a perf change only by interleaved A/B runs against master, and take absolute numbers on a quiet machine.
- **Every test gets its own temp directory.** The "flaky under load" replay test was really two tests sharing `sc_replay_test_<pid>`, so whichever finished first deleted the other's folder. Suspect shared state before blaming timing.
- **Bevy 0.20 quirk:** a `Text2d` changed in a frame in which no camera saw any sprite or text is never laid out. Labels that must update anywhere use `NoFrustumCulling`, stay visible, and are emptied rather than hidden (M2-H2 ghost labels).
- **Agents' "readings to confirm":** sort each into design (a question with the built behaviour as the current behaviour) or technical (decide, and note it in the plan). Don't let them pile up in reports.
- **Split a slice** when part of it can start early (J1 ran during wave 4) or needs a quiet machine (J2's perf).
- **Ignored tests rot silently.** `nav_perf::knowledge_rebuilds_256` failed on master from M2-F2 until M2-J2, because `cargo test` skips `#[ignore]`. After a slice that changes game rules (defeat, economy), and at every milestone end, run `cargo test --release --workspace -- --ignored` with `--test-threads=1` on a quiet machine.

- **The seed sweep** (M5-Z1): `robustness::seed_sweep` (ignored) fuzzes seeds 0–255 against the invariants in about 6 s on the workspace build: `cargo test --workspace -- --ignored seed_sweep`. It is in `m5-common.md`'s checks, and in mine when integrating a slice that adds kinds or rules. It found the F2 bug that the single fixed `SEED` had missed for a wave.
- **Insert a new Built entry just before `\n## In progress`,** never after the previous entry's lines. An entry with a blank line in it (a table or a loose paragraph) ends a `(?:  .*\n)*` match early, so later inserts stranded A1's and N5's tails under N11 (found and moved back 2026-11-27, r151).
- **A split slice's first half is integrated from the Director's own worktree,** `.claude/worktrees/<x>-int`: a branch at its commit with a merge of master, never the agent's busy worktree, and never the scratchpad (the target is 32 GB). X1a was merged so (`4d17cff4`).
- **Launch worktree agents one per message.** Two in one message raced (2026-11-27): the second's `git worktree add` read the first's half-made metadata ("failed to read .git/worktrees/<other>/commondir: Success") and left a stale branch `worktree-agent-<id>`. Delete that branch (after checking `git log master..<branch>` is empty), then relaunch the failed agent alone.
- **Perf A/B tool:** `scratchpad/tools/perfab.sh <cpu> <rounds> <binA> <binB> <tests…>` runs interleaved rounds pinned to one CPU (0–3 are P-cores, 4–7 E-cores) and prints each side's mean figure.
- **Edit plan.md and insights.md through `artifacts/director/tools/plandoc.py`** (asserted exact replacements, table cells, rows). Its docstring gives the cell indexes: a change row's status is cell 1, a question row's is cell 3. Dry-run on a copy first. Three slips in one day (2026-11-26): a status written into the entry cell, a row glued onto the line above, and a second `rep` of a passage the first had already rewritten.
- **Plan-edit scripts are quoted heredocs** (`<<'PYEOF'`): an apostrophe inside a single-quoted Python string is `\'`, one backslash. Writing two broke r74 and r75 (SyntaxError, nothing written). Prefer double-quoted Python strings for text with apostrophes.
- **When 0370-style splits move sections,** short `` `> Section` `` lines under a file header escape a full-path citation search. Check each moved section's name against the lines below any header naming the old file (as for U1's `> AttackingObject` and `> TurretTurning`, fixed 2026-11-26).

- **Quote design text in briefs; don't paraphrase it.** M3-G's brief said "velocity along it zeroed" (per axis) where 0035 says "set velocity to 0" (all of it). The agent built the paraphrase, and had to be resumed to fix it before the merge.
- **Every scripted text replacement asserts it matched exactly once** (`assert s.count(old) == 1`). An unasserted `str.replace` on a brief silently did nothing, and the error only surfaced later.
- **The Designer answers questions within the hour,** often while the slice that raised them is still running. Triage at every hook notice, and fold answers into briefs that haven't launched yet (M3-V took 0169, 0175–0176 and 0183 that way). Slices waiting on a busy area split: M3-L became L1 (vision, now) and L2 (orders, after R).
- **Free slots go to small client or polish slices** (M3-U) when every queued slice waits on one running slice (R).
- **An agent's merge commit with git's default message can't be fixed afterwards:** the permission system refuses `git filter-branch` and other history rewrites, and doing it for the agent would be permission laundering. M5-K's branch went in as one attributed squash commit: built on a `k-squash` branch in the agent's worktree (`git switch -c k-squash master`, `git merge --squash`, `git commit -F`), checked identical to the tested tree with `git diff --quiet`, then fast-forwarded. The squash message lists the branch's commits. `m5-common.md` and the launch prompts now ask for `-m` on every merge. The same squash suits a branch whose merge of master also carries new code, or whose work commit is marked "(wip)": M5-N10 went in so (`eb1e03cf`), since a merge that adds code hides it from `git log -p`.
- **A branch whose merge of master resolved a conflict, followed by a separate fix, goes in as two commits** (M6-SV, 2026-11-27): on a branch from master, `git merge --squash <the commit before the fix>` and commit, then `git cherry-pick <the fix>`. Check that the tree equals the branch's head (`git diff --quiet <head> <new>`), so the agent's checks still hold.
- **The state hash hashes a fieldless enum by its declaration index** (`hash.rs`). Kinds inserted before others (GK's GDO block before SK's) change the hashes of every golden that uses the later kinds, though nothing else moves. The slice re-blesses its golden and shows that only the `"hash"` lines changed.
- **Build the perf binary after every code merge,** with agents running too. I skipped SK's, and SV had to build its own baseline.
- **Two branches that merge cleanly can still not compile together.** Mb's new soak test matched exhaustively over `AreaAbility`'s four Cults abilities, and GR added `Scan`. Each branch was green, and the squash merged without a conflict, but `sc_sim`'s test program didn't build. When two branches finish together, squash the second onto the first and run the checks once, on the combined tree. That caught it, and it costs one run instead of two.
- **Assign hash tags in the briefs** (M6, 2026-11-27): every slice that adds optional state hashes it under the next free tag, so parallel slices pick the same number. The registry is `artifacts/director/hash-tags.md`. Give each brief its `Object`, `OrderKind` and `Sim` tags, and check the merged tags against the registry at every merge.
- **Identical count edits merge silently wrong** (M6-SN's merge of GA, 2026-11-27): when two slices each bump the same count, git takes the line once with no conflict, and the merged count is one short. Two examples were the client's golden playback count (28 → 29 on both sides, where 30 was right) and `Planned::ALL`'s length (32 → 31 on both sides, each removing a different entry, where 30 was right). When the second of two slices merges, check every count both sides edited.
- **Design tripwire tests can turn master red without any code change** (2026-11-27). `defs/cults/tests.rs` reads every unit file in `factions/cults/units/`, so the Designer's new `pilgrim.md` (0462) failed it on master, and every running slice saw the failure. The fix is the Director's list `AWAITING_THEIR_SLICE`, where triage adds each new unit with its slice. When a change entry adds a unit or structure file, run `cargo test -p sc_sim --lib defs::` at triage.
- **A finished agent's branch that only needs master** is merged by the Director in the agent's worktree, with `-m` and the attribution lines, and its checks run on the merged tree (GH2 and SB, 2026-11-27). Resume the agent only when the merge has conflicts.
- **M6's unlaunched briefs, `m6-common.md` and the integration tools** (`launch_fill.py` with `merged.txt`, `checks.sh`, `rows_diff.py`, the 192-row `base_rows.txt`) are mirrored in `artifacts/director/m6-briefs/`, since the scratchpad doesn't survive a reboot. Refresh the mirror after editing briefs. `launch_fill.py <slice> <brief> <perf hash> <running,...>` fills a brief's "Running beside you" and "Landed since"; append a line to `merged.txt` at each merge.
- **Before launching a slice, check what the running branches have already moved.** The plan's ownership lists are written before anyone starts, and a slice may restructure a file early. SD's branch had split `network.rs` (into `network/paths.rs`) before SN, whose plan also splits it, was due to launch. Run `git diff --stat master...<running branch>` against the new slice's Owns list first. If they overlap, launch something else and wait for the merge.
- **After a conflicted merge, `git commit --no-edit` keeps git's "# Conflicts" lines,** after the attribution lines (its cleanup is "whitespace" when the message isn't edited). Commit with `--cleanup=strip --no-edit`, or `-F` a clean message. My MM2 merge needed an amend, which is allowed on an unpushed commit of my own.
- **Agents commit with simple commands** (2026-11-28, SLa): `git add -- <paths>`, then `git commit -F <file>` with the message written by the Write tool. A chained `git -C … add && commit` can be refused as too complex to verify, and an agent at the end of its budget then hands back uncommitted work. When an agent reports a refusal, the Director doesn't run the command for it: if the refusal was on form (too complex), the agent retries in simple commands itself, as its instructions allow; otherwise it goes to the user.
- **Gate before 80%:** agents run the full gate (`--no-fail-fast`) before 80% of their budget, leaving room to fix what it finds (R1a ran out with its gate unfinished).
- **A merge's cleanup belongs inside its `&&` chain** (2026-11-28, R3c): a commit to master after an agent's rebase (even the plan's) makes `--ff-only` refuse, and a worktree removal after `;` then runs anyway. The branch survives, but rebase it in a fresh worktree (`git worktree add`), check the code is unchanged, then merge.
- **Agents that stop short of the full gate leave whole-workspace breaks** (R3c, 2026-11-28): it built only `sc_sim`, so two exhaustive `OrderKind` matches in the client broke, and the citation scan failed. A new `OrderKind` means `grep -rn 'OrderKind::<Neighbour>' crates/game/src` for its neighbours' match arms.
- **Comments: never quote the design** (the user, 2026-11-28: "We want to eradicate the use of these kinds of comments. Never quote from the specs just paste the relevant spec file location if deemed necessary"). No slice tags or change numbers either. In `ARCHITECTURE.md` and `m6-common.md`; a repo-wide cleanup and a test that enforces it come before M6 resumes.
- **Before M6 resumes, tell the user** (the user, 2026-11-28): the round in flight, the build measurements, the comment cleanup, the `sim` test split and the refactor (order registry, panels from capabilities) come first; then notify and wait. See `plan.md > In progress`.
- **Builds, measured on a quiet machine** (2026-11-28): an edit rebuilds the `sim` test program in 8.6 s and runs its 1,587 tests in 21 s; the rest of the workspace rebuilds in 18 s, the client in 3-5 s. So Bevy's `dynamic_linking` isn't worth it. **Always build with `--workspace`** and pick the program with `--test` or `--lib`: `-p sc_sim` builds the sim again with other dependency features (Bevy unifies `glam` and `serde`'s), which cost a full sim compile per new worktree and ~12 s per switch. The cargo setting that would fix it, `resolver.feature-unification`, is still unstable. Test executables live under `target/<profile>/build/<pkg>/<hash>/out/`.
- **Size a judgement task for hand work, or the agent scripts it** (the comment cleanup, 2026-11-28): shares of 500 to 900 comment blocks against 60 calls made most CL agents rewrite by regex, and about a quarter of the rewrites came out broken. A scan of the blocks was 350 to 830 KB a share. Measure the reading first (`comments.py scan | wc -c`), give an agent at most about 150 KB of it, and say that no script may write the text.
- **A comment scanner must read each comment block whole** (the cleanup's finish, 2026-11-28): matching one line at a time missed quotes
  and code spans wrapped across two lines, and 190 blocks survived three passes. Join the block's lines, pair quote marks in order
  (a closing mark never opens the next quote), and skip fenced code (`tools/comments.py scan`, `tools/mdhits.py` for the docs).
- **Told to remove a design quote, an agent may only take its marks off, or move it into backticks**: both keep the design's words,
  and backticks hide them from the scanner. Check each phase with `tools/review.py --risky`'s "quote kept as prose", and list the
  backticked quotes of three words or more.
- **A wrap that cuts before `>` opens a block quote** in rustdoc: the citation's code span breaks and clippy's `doc_lazy_continuation`
  fires. Never cut before `>`, a list marker or a heading (`comments.py`'s `wrap`, `tools/reflow.py`).
- **Prove a whitespace pass**: compare each changed file with its whitespace and comment markers taken out, and count the lines that
  open a list, a heading or a quote before and after. Fix a long line by re-wrapping its paragraph, never by splitting it alone
  (`wrap_long.py` left orphans).
- **A doc wrap keeps each list item's indent, and never starts a line with `1.` or `1)`**, which opens an ordered list
  mid-paragraph (a bullet does too; `3.` doesn't). Clippy stops at the first crate that fails, so its count of
  `doc_lazy_continuation` errors is a floor: `tools/lazy_items.py` lists them all, across crates and tests.
- **A rule test's unit of reading decides what it lets through**: read per trailing comment, a def's stat table
  (`// MaxHP 400` on each field) passes, though its lines together restate the design's table. Pick the unit from
  the rule's intent, not from the prototype's, and say it in the brief.
- **A comment pass's "Done when" includes `cargo fmt --all -- --check`**: deleting trailing comments leaves the
  others' alignment padding, and a spec's lines can lose their indentation; rustfmt sets both, whitespace only. A
  scan tool for the comment rule skips what the rule skips (`docs/playtest/`, the user's playtest docs): CLV5 edited
  them from the worklist, and the Director restored them.
- **Under a call budget, a Sonnet phase scripts a judgment task unless the brief forbids it** (2026-11-28): told to
  read each comment block and keep what the code can't say, CLV1 and CLV2 each wrote a script that dropped every
  sentence sharing words with a copy, in 14 and 23 calls. The count reached 0, but the prose broke (list items merged
  into paragraphs, sentences hanging off colons) and the notes on how the code works went too. Say "by hand, not by
  script" in the brief, and read the report's method line before its numbers.
- **Measure a quote cleanup by its words, not its marks** (2026-11-28): `tools/design_overlap.py` lists every run of 8
  or more words in comments and docs that repeats the design verbatim. After a cleanup declared complete, 29k words in
  749 files were still the design's own sentences: marks taken off, or never put on. Run it at the start of a cleanup
  for the worklist and at its end for the proof; `tools/span_quotes.py` lists the quotes inside backticks.
- **A perf A/B difference of about 1% may be code layout** (2026-11-28): the release profile is Cargo's default (16
  codegen units, no LTO), so any change reshuffles inlining across the crate. Tell it from real cost with
  `perf stat -e instructions:u,cycles:u,branch-misses:u` (same or fewer instructions but more cycles: layout), a
  profile by function (`perf record -e cpu_core/cycles/u`, `perf report --no-children --sort symbol`), and an A/B of
  both sides built with one codegen unit and fat LTO (`tools/build_perf_lto.sh`). This Cargo writes test executables
  under `target/release/build/<pkg>/<hash>/out/`: take the path from its `Executable` line.
- **The perf cases print four formats** (`whole tick` lines with or without a phase name, `N ticks, mean`,
  `N ticks: mean`, `N ticks; whole tick mean`); `tools/perfab.sh` reads them all since 2026-11-28. A 0.0000 figure
  on both sides means the parser missed the case's format, not that it ran in no time.
- **A comment scanner must also read the comments that trail code** (`max: 1, // "holds a maximum of 1"`): the
  cleanup's scanner took only comment-only lines, and the rule test (CLT) found 120 trailing design quotes and change
  numbers in `defs/**` that three passes had missed. The test (`design_citations/history.rs`) reads every comment.
- **Refactors run side by side when their files are disjoint** (2026-11-28): OR2 and CR in the sim, PB1, PB2, PB3 and OC
  in the client, each told the files the others own. Every rebase onto the merge before it applied cleanly; the
  Director gated each rebased branch before its fast-forward.
- **Pin before a refactor of something the tests reach only in part**: PB1 wrote a snapshot of every kind's panel
  (`command_ui/interface/tests/panels.snapshot.txt`, `SC_BLESS=1`) before the panels were rebuilt, and PB2 extended it
  first where its change reached further, then refactored against it unchanged.
- **The 80% budget message works:** each phase told at 80% of its calls committed at a green point and reported; the
  overruns were small (TS 68 of 60, PB2 95 of 100 with its report).
- **`pkill -f` matches its own shell's command line**: write the pattern so that it can't match itself (`'watch_budget[.]sh <id> '`).
- **Effort** (measured 2026-11-28, `token-efficiency.md > Measurements since adoption`): launch Opus phases with `effort: "high"`. It cuts about 10% of a phase's cost against `max` with the same code; `medium` saves no more and slipped on the design. Use `max` only for a phase that has failed once.
- **This machine has 8 cores** (2026-11-28): six whole-workspace builds at once (two gates, two agents, two replays) put the load at 54 and made each about six times slower. Keep at most two or three builds running at once; run the Director's gates one at a time. A reflinked `cp -r` of `target/` into a new worktree rebuilt all its dependencies (new timestamps, out of order); try `cp -a --reflink=always` on a quiet machine before relying on it.
- **Comment cleanup tool**: `$S/tools/comments.py` (`count`, `scan`, `strip`, `apply`). It edits only whole comment lines of `.rs` files, so code can't change; `apply` refuses a block whose lines changed since the scan. The strip alone clears 5.4k lines; 17.2k flagged lines in 1.5k files remain for agents.
- **One cargo command at a time per worktree** (CP, 2026-11-28): CP ran out of budget behind its own stacked builds (four `cargo build` and a test, all waiting on its worktree's build lock), which it took for other agents'. Every worktree has its own `target/`; nothing is shared but the CPU. In `m6-common.md`'s How you work since then, with "build the whole workspace".
- **Three phases in a row overran with their checks undone** (2026-11-29): GMa 117 calls of 100, R5 95 of 90 with nothing committed, CF1 53 of 50 with no screenshots. Their briefs bundled the build, a golden, perf and QA. Size a phase to the build and its tests; put goldens and perf at most one more step; give QA shots a pass of their own. The 80% message now also says: commit your work as WIP if nothing is green yet, so nothing is lost. A follow-up takes the branch by `git reset --hard <branch>` in its own worktree and amends the WIP commit.
- **Four agents and a gate overload the machine** (2026-11-29): with R6's gate, SCa2, R7, GMb and OD's gate running, the load average reached 21 to 33 on 8 cores, and one of SCa2's workspace builds ran past 20 minutes and was killed by its timeout. SCa then SCa2 both stopped at their budgets with their checks undone. Each worktree compiles the whole workspace in its own target directory, so every agent's first build is a full one. Keep to two agents and one gate at a time; launch the next phase when one hands back, and finish a phase's mechanical leftovers (blessing, snapshots, docs) in its worktree with one sequential background script rather than with another agent.
- **A QA brief names the key presses into nested menus** (CPqa, 2026-11-28): the Airstrip's Build Pilgrim is W inside a pool kind's menu (Q Plain, then W), so a shot of the top level missed it, and the agent called it a bug. A QA agent checks the panel snapshot (`interface/tests/panels.snapshot.txt`) before calling a panel wrong, and the Director checks a reported bug in the code or a screenshot before filing a fix (CPqa's other "bug", missing pips, was there in its own shot).
- **Brief a refactor's shared-file neighbours** (R5 beside GMa and CF1, 2026-11-28): each brief's "Running beside you" names the files the others own (a new capability row, `defs.rs`, one function of `combat_effects.rs`), so parallel phases keep to their rows and the rebases stay clean.
- **New hash tags go above the highest** (OR1's registry rule, CR's capability test): a tag reserved below the highest is void, so each brief names the next free numbers at its launch (`hash-tags.md`).
- **A placeholder that invents a rule the design states otherwise is a bug, not a placeholder** (R3c, 2026-11-28): "the nearest walkable spot" became "stay aboard beyond 2 tiles". Check each "Placeholder (not in the design)" mark against the design's text before merging.
- **Never `git commit --amend` in the shared checkout** (2026-11-29): the Designer committed between my commit and my amend, so the amend rewrote the Designer's commit with my plan file inside. `git reset --soft <their commit>` put it back. Amend only in a worktree, or after checking that HEAD is mine.
- **Stack branches that touch the same generated files in one gate** (CB and GB, 2026-11-29): rebase the second onto the first, regenerate the snapshot and the controls doc once, and set the golden count by hand. Fix each commit in place, then `git rebase --onto <new> <old>` for the ones above it. MQd and MQa rode on the same re-gate.
- **A golden's game may not end before its last tick** (GB, 2026-11-29): the client's playback stops at the game's end, so its replay test failed at tick 820, where a debug Remove of player 1's only building defeated it. The sim's harness now fails such a golden. A scene that removes a player's last building spawns another one far off, as the other goldens do.
- **Carry a phase's whole list when splitting it** (MQ, 2026-11-29): MQa's brief took the plan's six soak invariants but not the original QA brief's other four checks. MQe picked them up later.
- **Check a brief's facts against the design doc** (GB, CB, 2026-11-29): the Hornet is a HoverCraft, not a glider, and the Field Engineer builds inside its site, one to a site, ungroupable (Q0163), so its instance commands show as group commands.
- **Big phases overrun; split them** (GB 92 tool calls of 75 and GB3 63 of 60, over three phases): the sim with its tests in one phase, then the golden and the client. A golden's tuning alone cost two Sonnet passes (CB), so give golden tuning to Opus.
- **Smaller habits** (2026-11-29):
  - chain a plan edit and its commit with `&&`;
  - TaskStop an agent that handed back but still waits on its own background runs;
  - find leftover cargo runs by `/proc/<pid>/cwd` of `pgrep -x cargo`, since `pgrep -f` matches my own shell;
  - use subshells for other directories: a `cd` in a compound command carries over, and I slipped twice;
  - a debug `Remove` takes the same `remove_objects` path as a death, evacuation included;
  - command input is off during a replay's playback;
  - each table in `plan.md` has its own column layout: the questions' status is their fourth column.

## M4 plan revision 2 (adopted 2026-11-25)
- `artifacts/director/m4-plan.md` is the planner's revision 2, which folds in 0229–0282. It adds R1 and R2 (code organization), O (combat spike), U (Grenadier), and S1 and S2 (Laser Turrets). The waves and the critical path are in `plan.md`'s M4 entry.
- The common brief, `scratchpad/briefs/m4-common.md`, now binds T29–T54, cites the per-object design paths (0282) and the code-organization rules (T54). Update it whenever the plan's structure changes.
- M4-R runs alone: no other slice beside R1 and R2, since the refactor touches nearly every file. Briefs written after it lands must use its new module layout.
- The next question number is **Q0131**.
- **Build timing (2026-11-25, load 13 on 8 cores):** a full check after a change takes about 72 s to compile and link and 41 s to run the 1877 tests; fmt and a warm clippy take seconds. Agents spend 20–35% of a slice in cargo and most of the rest reasoning. rustc 1.100 already links with LLD by default, so mold would gain little; fewer test binaries (116 today) is the bigger lever, best done between waves.
- **When the Designer moves or splits design files** (0370, 2026-11-26), master's `design_citations` test fails at once.
  - **Fix it on master yourself,** by script, before any agent merges master:
    - map each old (file, first section) to its new file, from the new files' headings and bold labels;
    - hand-map the citations of a whole file;
    - re-flow any comment line pushed past 120 columns;
    - check that the words are unchanged and no code line changed.
  - **Warn the running agents first:** they must not fix other files' citations, and in a conflict they take master's path.
  - Citations are often wrapped across two comment lines (`economy.md >` then `/// RecruitmentHall > …`), so the script must follow the wrap.
  - **Re-flowing doc comments:**
    - Never cut a line so that the next begins with a Markdown marker (`>`, `- `, `#`, `1. `). A line starting with `> ` is a quote, and clippy's `doc_lazy_continuation` fails the build.
    - A short citation (`` `> Section` ``) is allowed only in a module whose doc names exactly one file (`design_citations::rule`). A split that makes such a module name two files breaks it, so write the path in full.
    - Master's rustdoc had 121 warning lines before the rewrite, which is the baseline to compare against.
- **After M5-T (`4ecfc18a`), the test programs and perf:**
  - The integration tests are modules of three programs: `sim`, `perf` and `game`. One file's tests: `cargo test -p sc_sim --test sim <module>::`.
  - The guard `test_programs` fails, naming any test file left out.
  - An edit then `--workspace --no-run` takes about 16 s (sim) or 26 s (client), and the full run about 29 s.
  - **After every merge, build master's perf binary:** `cargo test -p sc_sim --release --test perf --no-run` in the main checkout, then copy the executable (cargo 1.100 puts it at `target/release/build/sc_sim/<hash>/out/perf-<hash>`) to `target/perf/<sha>`, named by the last code commit: `git log -1 --format=%h master -- crates Cargo.toml Cargo.lock`. Agents use it as side A of an A/B (`m5-common.md`).
  - **After a slice that changes the profile,** seed the main checkout's `target/` from its worktree (`cp -a --reflink=auto $WT/target/. target/`) before removing the worktree. Agents copy the main cache at launch, so a stale one costs each of them about 14 minutes.
  - `-p sc_sim` and `--workspace` build the sim with different features, so mixing them compiles it twice.
- **M5 planning started early (2026-11-26).** M5-P, a read-only planning spike on Opus (brief `scratchpad/briefs/m5-planning.md`), drafts `scratchpad/m5/m5-plan-draft.md` while M4's last slices run. M5 ends at the user's first playtest, so the draft also plans playtest readiness for all four factions, and the user's "data files at playtest" step. Adopted as `artifacts/director/m5-plan.md` (2026-11-25), with the Director's decisions at its top; Q0092–Q0108 filed from its drafts. The user's product decisions (the opponent, a start screen) come before M5 starts.
- **Check a planning spike's question drafts with a fresh agent before filing** (M6, 2026-11-26). M6-P's 17 drafts were good, but the read-only check M6-Q (brief `scratchpad/briefs/m6-questions-check.md`) changed all 16 it checked:
  - quotes the docs didn't hold, or missed quotes that supported another option;
  - points the docs or older entries already answered, dropped;
  - the arithmetic of what the placeholder numbers mean in play.

  Also check the spike's plan against the milestone it follows: M6-P found M5 had no slice for tracked movement or crushing, which N10 needs.

## Code layout after M4-R (R1 `8eab2290`, R2 `c60b8d0f`)
`ARCHITECTURE.md > Adding a unit or structure` is the guide. Point every brief at it.
- **The sim:**
  - `defs/<faction>/{units,structures}/<object>.rs` and `defs/map/`. Each faction's own rules (caps, divisor) go in `defs/<faction>.rs`.
  - One `kind_registry!` line per kind, and new kinds go last.
  - Behaviour numbers go in `tuning/<system>.rs`, cited or marked "Placeholder (not in the design)".
  - **The placeholder mark form (M5 standard):** `Placeholder (Q0097 point 2)` for an open question's point, and `Placeholder (not in the design: why)` for a missing number. The colon form `Placeholder: Q00NN` is legacy (one left, cleared by M4-Z). Once the answer arrives, the mark becomes a citation of its change entry.
  - Timers use `progress.rs`; toggles use `toggle.rs`.
- **Serde-ready defs.** Names and lists are `&'static`, and `defs/leak.rs` leaks them once on load. Accepted for the playtest loader.
- **Timers not on `Progress` yet,** because their hashed bytes would change: production, construction, the Extraction Facility cycle, Weapon Conversion, the Riot Shield, mining and unloading, and the network's held units. Each moves at the next re-bless that touches it.
- **The client:**
  - `kinds/<faction>/<object>.rs` (label, `Look`, `ShotStyle`, `PanelTemplate`) behind the exhaustive `kinds::of`;
  - panels in `command_ui/interface/templates/<faction>/<object>.rs`;
  - feel tunables in `crates/game/src/tuning/`.
- **Citations.** `crates/sim/tests/design_citations/` fails on any cited path that doesn't exist. The rule is full paths, with a relative `> Section` only inside a module whose doc names exactly one design file.
- **Files** stay under about 500 lines (`ARCHITECTURE.md`). Splitting is a normal part of every slice.

## Lessons from M4 so far
- **A comments-only pass across the repository** (citations) must run while nothing else does, or every slice gets conflicts in its comments.
- **A golden re-bless is fine when you can explain it.** M4-B re-blessed 8 goldens and proved it by re-running with the new starting banks zeroed and getting the old hashes back. Ask for that kind of proof whenever a slice re-blesses.
- **Ask agents to commit in coherent steps,** each building and passing the tests. R1 did, across 245 files, and review was easy.
- **A bare `cd` into another directory moves the session's working directory** (2026-11-28, four times: into a worktree, the design, the changes). The harness then treats the session as working there, and removing a worktree it stands in breaks the shell. Put paths in variables (`D=`, `WT=`, `S=`) and use `git -C`; the only `cd` is `cd /home/iv/dev/space_crystals &&`.
- **A new unit's design file fails its faction's design-coverage test** (`the_cults_kinds_are_every_designed_one` in `crates/sim/src/defs/cults/tests.rs` reads `factions/cults/units/`) until the Director adds its line to `AWAITING_THEIR_SLICE` with the slice that registers it. Do it when triaging the entry (missed for 0485, fixed in `e5d37b6c`). The test reads the design folder on disk, so in a worktree it sees the design as of the worktree's base.
- **When the design leaves a choice to the Director, take the simplest form its Verification names** (2026-11-28, A2). 0467 said a scan measures "from its centre to the target's edge or centre, as the Director chooses". The A2 brief instead asked for the unit's own eye by vision's tile test, which is stricter: 21 tests broke, and a phase was spent (17.7M tokens). Read the Verification and the Implementation impact ("about half its width later") before writing a brief's reading of a rule, and check the reading against them.
- **Run the AI games before merging a phase that changes how every unit behaves** (2026-11-28, A2). The merge gate (fmt, clippy, tests, the seed sweep) passed, but the first ai_games run after the merge panicked on an invariant (B1). For a phase like that, run `checks.sh <label> <worktree>` without `gate`: that adds ai_games. Merge only when its rc is 0.
- **Agents' wait loops** (2026-11-28): agents write `until ! pgrep -f '<cmd>'` loops, which match their own command line and never end. Twelve from M3–M5 were still running days later, and GS2 left one despite its launch prompt's warning. The common brief now forbids wait loops. A finished agent's leftover loop ends with TaskStop on the agent. Killing the stale shells by PID was refused by the auto-mode classifier on 2026-11-27, so that is the user's call.
- **The `cd` slip again** (2026-11-29, into MQb3b's worktree): even one bare `cd` moves the session's working directory. ExitWorktree does nothing for a session that didn't enter by EnterWorktree, so don't call it; `cd /home/iv/dev/space_crystals` brings the session back. Use `git -C`, absolute paths, or a subshell `( cd <dir> && … )`.
- **Comments: the history rule forbids design change numbers** (2026-11-29). `design_citations` (`comments_quote_no_design_and_record_no_history`) fails on a number such as "0502" in a comment; cite the design file and section instead. `Placeholder (Qnnnn)` marks are allowed until the question is answered.
- **Underground structures can't be targeted by an enemy** (2026-11-29, 0502's Specter tests): a Syndicate structure with `underground: true`, such as the Vehicle Assembly, is invisible to the enemy, so an attack on it is rejected (`Reject::NotVisible`). A test needing a building to bomb uses a surface one (a Factory).
- **QA by the sim first** (2026-11-29, MQb4 and MQb5): every walkthrough fault so far was the scene's: wrong ids (the first spawned id is 27 or 30 by the pairing), wrong owners, Load for Enter, targets dying, the cursor in the shot. Replaying a scene's `commands.json` in a throwaway `TestSim` test finds the cause in a few calls where re-shooting doesn't. MQb5's replay test, `scratchpad/m6mqb5_qa_replay.rs`, takes any scene by env vars.
- **Walkthrough scenes are an Opus task** (2026-11-29): two Sonnet passes (MQb2, MQb3b) left the hard Syndicate and Cults scenes broken; one Opus pass (MQb4) fixed them by the sim-first method.
- **The budget watcher's count is about the agent's tool calls** (2026-11-29): its "AT n API CALLS" line tracks the tool calls closely, so a watcher at 80% of the budget leaves room for a wrap-up.
- **A moved golden breaks the client's replay test too** (2026-11-29, SM): `replay::golden_games_play_back_in_the_client` plays every golden's JSON, so re-blessing the golden fixes both. Re-bless only after the divergence's tick and cause match the change.
- **The client's tests are one target, `game`** (`cargo test -p space_crystals --test game <module path>`); `tuning` is the other. In a client test, a click below the view's lower rows lands on the HUD: no ghost and no order. A scenario's own units on a site make the click invalid too, so read the scenario's spawns before choosing a site.

## Lessons from M6's tail (2026-11-29)
- **After merging docs, run both docs tests:** `cargo test -q -p sc_sim --test sim_game design_citations` (citations name a real file, the guides' a real heading; comments copy no 8-word run of the design) and `cargo test -q -p space_crystals --test game playtest_docs`. Master went red once on the first after only the second was run.
- **Cite headings, not bold labels or bullets:** a change entry's Docs line may name a bold paragraph label (`laser_battery.md > While relaying`) or a bullet (`specter.md > Attack orders and ammo`). Cite the heading over it (`awk 'NR<=n && /^#+ /'`).
- **The gate's text checks catch agents' comments:**
  - `object::tests::no_full_object_literal_outside_the_constructor` flags any line `fuse: None,` (the newest `Object` field's) outside `object.rs`. A client struct's field named `fuse` tripped it (LK): name such fields otherwise.
  - `design_citations::copies::comments_copy_no_design` flags any 8-word run of the design in a comment (LA2's module docs). Agents' own checks rarely include it, so tell them to run `design_citations`.
- **A client label fits 6 characters at 720p** (`every_label_keeps_the_label_size_at_720p`). A design label longer than that goes back to the Designer (Q0227).
- **Bevy 0.20 sorts blended 2D meshes by their entity's translation z,** not their vertices' (ZO). A one-big-mesh layer puts its layer's z in its `Transform`, its vertices relative to it.
- **A Verification test must make the design's scene happen:**
  - In open ground a unit slides round a one-tile obstacle, so "bumps until its re-plans run out" needs a sealed gap.
  - A lowered pop-up turret never blocks.
  - A smoke disc covers a tile only within its radius of the tile's centre.
  - Tests can spawn a structure mid-game (`DebugCommand::Spawn`, `debug_at`), after smoke is laid.
  - Check which unit the test orders: VT's test ordered the scenario's other Militant, and that hid half the cause.
- **Looks wanted by the design can contradict another rule:** fields show over Visible tiles only, and smoke hides its own tiles, so smoke shows in fragments (Q0228). Look at a QA pass's key shots at full size and zoomed; the agent called this one "weak" and blamed the scene.
- **Budgets this round** (tool calls used of given): LK 54/60, LA2 64/60, LA1 40/45, VT 65/71, MF 39/70 (Opus), MQb8 79/70 (Opus), ZO 46/52. A Sonnet task that writes code and never compiles it before its budget ends (LK, LA2) needs +15 to run its checks: tell agents to compile their first part early.

## Lessons from the post-M6 refactors and PI (2026-11-29)
- **Check the plan's items against the code before offering them to the user.** The plan's "Later > Playtest prep" was stale: M5-X2 had built it. I offered it as pending and the user chose it. Grep the code and the Built entries first.
- **A refactor's brief names every format it must keep:** the state hash, the state files (`Object`'s serde shape) and the rules files (the data files' member names). RT's brief named only the hash, and RT changed the state files' shape. RG's named both, and RG kept them. RP's and RG's def renames change the rules files (no file is checked in, so accepted).
- **Guard tests keyed by file path catch moved code:** `augmentation::raw_reads` (in `sim_cults`) allows raw stat reads per file, so a refactor that moves an allowed read must move its allowance. Name `sim_cults` in a sim refactor's checks.
- **A design entry that renames a design file breaks `design_citations` on master at once:** fold it in now, not later (0525, 0526).
- **The perf programs are `#[ignore]`d, and the gate never runs them:** `smoke_perf` panicked on master unnoticed until the A/B. Run every perf program once at each milestone's end.
- **Perf method that worked:** PI built 13 commits' perf binaries and measured them round-robin, then profiled with `perf record` (the regression was one commit's per-tile check in `vision::sight::stamp`). The Director confirms with `perfab.sh` (7 rounds, CPU 2). For a refactor's cost, build the commit before it with a scratch worktree (`git worktree add --detach`) and `CARGO_TARGET_DIR=<main>/target` (reuses the deps; the artifact path is the same as the main checkout's, so copy each binary out at once).
- **A QA item at the end of a list runs out of budget:** PP did items 1 and 2 of 4 (fixes and a scene) and left the 16-pairing check, which the Director then ran with PP's script. Give long mechanical QA runs to the Director or put them first.
- **An Agent worktree starts from the pushed master (origin/master), not the local one.** SV's started at the last push, without the Designer's 0527 commit made after it, so the design text for its task was missing from its worktree. Push before launching an agent whose task depends on a new design commit, or tell the agent to fast-forward (`git merge --ff-only master` in its worktree).
- **A stopped agent can be resumed with its context:** SendMessage to its id after TaskStop. SV, stopped at 22 calls for the user's usage limit, resumed so, which saved re-reading its brief, docs and code. Fast-forward its worktree first if master moved; its uncommitted edits survive a fast-forward that touches other files.
- **Keep display-only derived data out of the structs phase 5f moves every tick.** SV put each sight source's haze in `Source` (+24 bytes), and the vision with no smoke at all got 2.2 to 3.4% slower (11 rounds): every source is moved into a new list each tick, and every restamp handled the haze scratch. Moved into a side map by object id (`Vision::hazes`), touched only by eyes with smoke near them, it measured -0.5 to +0.5%. A/B every change to a hot path, even one called display-only.
- **An agent that hands back while its own background run is going may wake when that run ends:** TaskStop it before taking over its worktree (TaskStop also kills its background runs). Both SB and SV handed back so.
- **SB stopped at its budget with a WIP commit whose client test had never compiled;** the Director finished it (the test passed at once; fmt and the panel snapshot's one line were left). The panel snapshot (`panels.snapshot.txt`, re-blessed with `SC_BLESS=1`) changes whenever a refusal reason does: name it in briefs that touch the gate's rejects.
- **A comment pass that removes by script cuts too much:** CQ's script cut each flagged quote through its sentence's end, and about 15 of 121 sites lost the code's own documentation with it (a constant's meaning, enum variants' fields, a function's result, code references, second citations). Review a removal pass by listing every removed span of 9 words or more (difflib over each hunk's joined comment text, -U0); resumed with the list, CQ restored them in 7 calls. Briefs for removal passes: remove only the flagged clause, and keep code references and other citations.
- **A guard rule as first specified can flag mostly false positives:** "no 4-word design run after a citation's colon" flagged 676 sites, nearly all the authors' glosses in the design's vocabulary; CQ narrowed it to a first clause wholly of design words (121). Ask for the rule's hit count before the fixes start, and narrow it then.
- **Budgets this round** (calls used of given): RP 64/70, RT 75/80, RG 68/70, PP 69/70 (2 of 4 items), PI 81/80, all Opus; then SV 51/80 (22 before the pause), SB 55/55 (WIP), Opus; CQ 60/78, Sonnet.

## Lessons from the playtest's vehicle fix (VW, 2026-12-01)
- **The user's replays are the best repro:** the client records every game in `replays/` (the sim's `Replay` as JSON), and they play back on master while the sim's behaviour hasn't changed. VW's probe (`$S/vw_probe.rs`, an example kept out of commits) found the two stuck vehicles by kind, tick and position.
- **A movement change must run the whole suite in the agent, not only `sim_movement` and `sim_golden`:** VW2's brief left the full suite to the Director's gate, which then found 7 failures in four other programs (hand_of_heaven, factory parking, the Vehicle Assembly's exit, the chopper transport). Every movement brief asks for `cargo test --workspace --no-fail-fast`.
- **A fix for a rare stuck case should be a last resort, gated on the stuck rule's clock:** an un-sticking move applied to every blocked tick changed crowds, doorways and parking (a vehicle parked in a factory's exit lane). Gated on `Mover::is_stuck` and on tiles or a structure as the blocker, it moved no golden and no test but its own.
- **Budgets:** VW 92/100 (WIP), VW2 45/45, then three resumed rounds of about 28, 24 and 9; VX 42/45, then a resumed round of 13; Opus, high.
- **A rule widened for one kind of unit moves goldens for all:** VX's "any approach counts as progress while scraping" moved 4 goldens of openings with no vehicle in them; scoped to wheeled and tracked vehicles, none. Scope a movement rule to the units the bug is about from the start.
- **The inlining noise again (MH, 2026-12-01):** the default release build read +1.6 to +2.0% on a scene MH's code never runs. Its profile showed movement's `Layer::near` and `near_any` no longer inlined, and the LTO A/B (one codegen unit, fat LTO, built in two agent worktrees with `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_LTO=fat`; `tools/build_perf_lto.sh` needs the deleted `cl-integration` worktree) read −0.2 to +0.5%. Go to the LTO A/B as soon as a scene that doesn't run the new code moves; shrinking a struct first (68 bytes again with `u8`s) didn't change the reading.

## Lessons from M7's start (2026-12-07)
- **Keep a merge and its bookkeeping in one `&&` chain:** an ff-merge failed (the Designer had committed since the agent's rebase), and the next line's bookkeeping commit still ran, saying "merged", and was pushed. Rebase the agent's branch onto the current master right before merging (the Designer commits often), and chain the merge, the plan edit and the commit.
- **File questions as soon as a plan finds them:** with the user in the design session, the Designer answered Q0230 to Q0234 within 90 minutes, unblocking every M7 entity the same afternoon.
- **A design rule can make placeholders the Director's to refuse:** `factions/colonists/economy.md > Warp In` keeps a building whose cost is TBD unavailable, so the Director asked for numbers (Q0230) instead of inventing them.
- **Budgets this round** (calls used of given): M7-P 60/75 (read-only spike), MH2 48/45, R1 26/40, M8a 84/80, M1 60/55 (its final checks left to the Director's gate); all Opus, high.
- **A design change can turn master red with no code change:** 0549's new portal text made an old test comment a "design quote" (`design_citations::copies`), and M1's gate caught it. After triaging design entries, run `cargo test -q -p sc_sim --test sim_game design_citations` on master (about a second once built).
- **An entity agent's "builds" isn't "passes":** E1a reported `cargo build --all-targets` green and ran none of the lib tests; 8 failures were left (exhaustive kind matches in tests, lists of every building or every Beacon recipe, the panel snapshot, comments the citation test refuses). Adding a kind breaks those every time: the entity briefs now name them, and the final checks start by about 60% of the budget.
- **The ruleset grows with the kinds:** `Ruleset` held `[ObjectDef; COUNT]` inline (1304 bytes a def, 125 KB at 95 kinds), and debug builds copy it several times on the stack. At 95 kinds the client's F8 tuning restart overflowed a 2 MiB thread. Fixed at the root (R2: tables on the heap), not by raising stacks.
- **Start the first build at once:** M5a wrote its whole mechanic in 56 calls before its first build, which a fresh worktree takes 10+ minutes to finish; the budget ran out uncompiled. Briefs now say: start `cargo build --workspace --all-targets` in the background with the first call, and compile after the first piece of code.
- **Every ability leaves a unit's orders as they are** in the built game (`crates/sim/src/mirage.rs`: "Its other orders stay, as any ability leaves them"), while an order given without Shift replaces the queue (`systems/controls/commands.md`). A targeted cast that must approach falls between the two: Q0235.
- **Seed a new worktree's build** (2026-12-07): the disk is btrfs, so `cp -a --reflink=always <finished worktree>/target target` is instant and shares blocks; cargo then recompiles only the three workspace crates (their package ids hold the worktree's path) and reuses every registry dependency. A cold build was 10–20 minutes under load and cost M5a and E2 their budgets. The launch prompt gives the copy as the agent's first call, with the build after it.
- **109 worktrees** sit under `.claude/worktrees/` (most from merged phases, about 9 GB of `target/` each when built; 233 GB free on 2026-12-07). Clearing the merged ones is housekeeping to raise with the user.
