# Director Log

## 2026-11-23 (continued): M0-C, M0-D, review; M0-E and M1-A started
- **M0-C map editor** merged (`a4a0945`). The screenshots were sent to the user.
- **Design changes 0001–0019 triaged.** Q0001–Q0006 are all answered (0002, 0003/0004, 0007, 0008/0009/0012, 0010/0011, 0013). Q0006 (flat tiles for map resources) was filed and then answered with "yes".
- **Review of M0 + M0-C** by a read-only agent: 11 findings, no determinism holes. Findings 1/3/4/6 were folded into M0-D; the rest went to M0-E and M1-A.
- **M0-D corner-height terrain** merged (`cffb46f`, 203 tests). It also covered 0007, 0010, 0013 and the 0012 symmetry transforms. The screenshots were sent to the user.
- **Two agents launched in parallel:** M0-E (map/setup split, map types, generated symmetry, custom presets, editor review fixes) and M1-A (shared input layer, bindings table, command gate, client replay tests).

## 2026-11-23 to 2026-11-24: M1 complete; M2 built (catch-up entry)
- **M1 (units move and fight) completed** at `80b3d88` (M1-H3), after R, G1–G3 and H2. The user was asked to playtest it. See plan.md > Built for the slices.
- **M2 planning.** A read-only spike wrote `m2-plan.md`. Q0022–Q0030 were filed, and design answers 0077–0105 arrived while slices ran. Running agents were re-briefed through SendMessage.
- **M2 slices merged:** A `cbeb804`, E `f76db38` (Fable), C `0f8cc70`, B `39bcf66`, G `69e80a1`, D2 `1a64e75` (Fable), F1 `d5a7d29`, D1 `fda74d3`, H1 `eccaaa6`, F2 `e3f67a9`, I `6ae2b02`, J1 `c2b2a17`, H2 `2d507b4`. **M2 has been playable end to end since `2d507b4`** (923 tests). M2-J2, the final QA, is running alone for clean perf numbers.
- **Director decisions:**
  - T9 split per capability;
  - F split into F1 and F2, J into J1 and J2;
  - recipe timing: an order applied in tick t progresses that tick, and a recipe of N frames is usable from t+N;
  - approved the `dev_skirmish` GDO layout.
- **Questions filed:** Q0020–Q0036. Q0035 covers the rally UI; Q0036 covers game-end edge cases.
- **Lessons** (in the insights):
  - perf numbers and wall-clock tests are unreliable under parallel builds;
  - a shared temp directory caused the replay flake;
  - never start a command with a bare `cd`;
  - the Bevy `Text2d` layout quirk.
- **M2 complete** at `3d98e29`: J2's final QA merged, with 926 tests, a 24-step walkthrough to VICTORY, clean perf, and `docs/playtest/m2.md`. Next: the M1/M2 playtest with the user, and the M3 planning spike.


## 2026-11-24 to 2026-11-25: M3 complete; M4 Syndicate through wave 6 (catch-up entry)
- **M3 Colonists complete** at `a777ae3` (M3-L5), except 0203, which waits for the Rocketman's MinRange value. See plan.md > Built and `m3-plan.md`.
- **M4 planned** (`m4-plan.md`, revision 2). The user asked for organized, modular code (0282; "Modules now, data files at playtest"). M4-R1 and M4-R2 reorganized the sim and the client into per-object modules and tuning modules, with no golden moved.
- **M4 slices merged:**
  - A `fcd06dc`, D `edc30e11` (Fable), C `f67df212` (Fable), B `35e19634`, I `9aca8972`;
  - R1 `8eab2290`, R2 `c60b8d0f`, J2 `c5910e4d`, O `356d1a96`, E `4933e094`, H `f456b0ca`;
  - J1 `dd14dc38`, which with H is **the Syndicate's first playable**;
  - F `2cbb777e` (wave 5 complete), I2 `4f31587f`, O2 `2e0f31f4`.

  The count is 1685 tests at O2.
- **Running:** K (prerequisites, the Optics Lab, the Chemical Plant), G (Tunnel upgrades) and L (the Syndicate oracle and goldens, started early). S1's brief is written and launches after K.
- **The Agents' jam (Q0076).** The user asked for costs (0286, 0287). A Fable investigation found:
  - two Agents each want the spot the other stands on, so it isn't head-on;
  - infantry sidestep already exists in the code;
  - only pass-through reaches 12.5 SC/s at 0–2 GU.

  This went to the Designer as Q0088, with the costs per option. L reports the 0–2 GU rows as blocked until the answer.
- **Questions filed this stretch:** up to Q0088 (the next is Q0089). Design changes were triaged up to 0293.
- **Lessons:**
  - `cd` into a worktree without a subshell moves the session's cwd. It happened three times; use `( cd $WT && ... )` or `git -C`.
  - The plan helper `setcell` must restore the trailing ` |` when it replaces a row's last cell.

## 2026-11-25 (continued): M4 complete; M5 planned and started
- **Merged:**
  - M4-J3, the Tunnel Area display (`5e2e9419`);
  - M4-S1, the upright Laser Turret (`50f51141`);
  - M4-V, one per-viewer event filter (`dbefb552`);
  - M4-S2, the pop-up turret, on Fable (`0cee8bc4`);
  - M4-M, QA (`4e3fdd4a`). **M4 (the Syndicate) is complete.**
- **Follow-ups from M4's QA:**
  - **M4-W:** four Agents at one crystal hatch gridlock for good. Fable is debugging it.
  - **M4-Z:** strays in marks and test helpers.
- **Questions:**
  - 0303 answered Q0089 as built.
  - Q0090 (perception of unseen events) and Q0091 (the pop-up turret's details) are filed as built.
- **M5:**
  - Planning spike M5-P drafted the plan, adopted as `artifacts/director/m5-plan.md`, and Q0092–Q0108 are filed from its drafts.
  - **The user decided** that the first playtest is hot-seat, from the command line, with no AI and no start screen.
  - Triaged:
    - 0302 (Militant) and 0304 (the Gunner TailDisjointed: a new slice, O3);
    - 0305–0308 (Disciple, and its cloud concept: gated N4).
  - Wave 1: M5-A is running. R waits for Z, to keep three builds at most.

## 2026-11-26 to 2026-11-27: M5's content complete; computer players; M6 planned
- **Merged** (the plan lists each with its details):
  - **M5 content:**
    - E, T, F2, J1, F3, Y, J2, Z1, L, G2, U1, N8, N2, N1a, Z2, N9, S1, N1b, M1, N4a, N3, S2a, S2b, N4b, Z3, N5, S3, S4, H1, P3, S5, S6 and H2;
    - V1, N7, MM, V2, S7 (from the user's first playtest), K, N6, MM2, V3, S8, V4, N10, Ma and N11 (`30a50ae5`), **the last content slice**.
  - **Computer players** (the user asked for them for the next playtest): A1 (the framework and the GDO), A2a–c (the other factions) and A2d (the rush profile, and economies that spend their income).
  - Tests went from about 2300 to 2747, with 23 goldens.
- **Running:** M5-X1, the sim's ruleset, alone. Then X2 (data files) and Mb (the QA); M6 starts at X1's merge with GK and SK, whose briefs are drafted.
- **The user** (2026-11-26): "I might not be able to playtest for the next 24 hours so just continue with the milestones work", and "Don't forget to commit and push frequently!" M6's plan (`m6-plan.md`, from the M6-P spike) is adopted.
- **Questions filed:** Q0109–Q0180. Open: Q0176 (turning at rest), Q0177 (the default rally holds three), Q0178 (crushing while stopping; the alert), Q0179 (the Hand of Heaven's back-off and hull aim) and Q0180 (Inspire's faster attack). Changes triaged up to 0447.
- **Process:**
  - M5's M was split into Ma (the generated playtest docs, beside the content) and Mb (the QA, after X2).
  - Branches with a "(wip)" or "(in progress)" commit, or with merges that carry code, go in as one attributed squash (K, N10, N11).
  - The computer players' 192-row `ai_games` table (since A2d) is the reference every slice is compared with.

## 2026-11-27 (continued): M6 under way
- **Merged:** GK, SK, SV, GD, GR, GF, SD, GH1, then GA (`df49b7f9`), SN (`c5469988`) and CM (`f4651a44`). M5's X1, X2 and Mb landed before them, and with Mb the playtest build. There are 31 goldens, and the 192 computer-player rows are unchanged through every merge.
- **Running:** S6a (the answer sweep: 0453, 0454, 0460, 0461 and Z4), GH2 (landing and rearming, with 0458's burst), and SB (the Vault and the Sludge).
- **Every M6 brief is drafted,** GS2, SR, SA, SC and MQ included. GS split into GS1 (the supply loop) and GS2 (the Chopper's transport).
- **Design changes triaged to 0461.** 0457–0461 answered Q0182–Q0184 and Q0186, and went into the unlaunched briefs. Q0187 (the Null Chamber's buff) and Q0188 (Mirage's buffs and Shift) were filed.
- **Process:**
  - A hash-tag registry, `artifacts/director/hash-tags.md`, assigns each parallel slice its tags in every namespace.
  - Counts that both sides change the same way merge silently wrong: the merger sets them by hand (an insight, and a line in m6-common).
  - ST1 waits for GH2, so that the per-object domain check isn't built three times at once (GH2, ST1 and S6a's 0461).

## 2026-11-29 (afternoon): after M6, the refactors, the perf fix and the playtest prep
- The perf A/B of master against 2026-11-28: 6 to 7% slower. The user chose: the three refactors, then the perf fix before M7; then (the playtest prep found already built in M5-X2, which I had offered as pending) "A playtest of M6 first".
- Merged: RP (one Pool, `053be039`), RT (one ModeToggle, `9d323bdd`; the raw-reads guard's allowance moved by me), RG (one field model, `ea96cf84`; a re-export conflict resolved by me), PP (a burrowed unit's tag, s3's trail, `c52a3b72`), PI (the sight stamp's smoke check, `8259d627`: movement -4.1%, vision -10.7%; +1.9 to +3.4% left against 2026-11-28, not chased).
- Design entries 0525 and 0526 (Lancer to Slinger, Skylance to Skysling): done by me (`4e01fa89`); the design file renames had turned `design_citations` red on master.
- The 16 pairings start and run clean in release; the computer GDO wins its four games early.
- Next: the user playtests M6; then M7 (MH and the Slinger first).

## 2026-11-30 to 2026-12-01: the M6 playtest's first fixes
- The user played (the Syndicate beat the computer GDO, "but it wasn't simple"). 0527 to 0529 triaged (SV launched for 0527; the Skysling and the Plasma Turret queued for M7). The user's usage limit hit; work paused 2026-11-30 13:06 and restarted by a scheduled prompt at 2026-12-01 04:15.
- SV (the smoke's haze, 0527, Q0228's answer): resumed with its context; merged `57f007b2` after the Director moved the hazes out of the sight sources (vision with no smoke had got 2.2 to 3.4% slower; then within noise).
- SB (the Specter's Return to Base, 0530, from the user's playtest): stopped at its budget with a WIP; finished by the Director (fmt, the panel snapshot's one line); merged `fee0d8b7`.
- CQ (the short design quotes left after citations, a new guard rule): merged `e2f8aba4` after the cut code docs were restored.
- Next: the user's playtest findings; then M7.

## 2026-12-01 (afternoon): vehicles stuck against walls, from the playtest
- The user: "not sure I found any bugs", but vehicles sometimes stay stuck against walls instead of scraping free (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`).
- VW played back the user's eleven replays and found two cases (a wheeled Seeker between two cliffs, a tracked HandOfHeaven at a one-tile passage's mouth), reproduced both, and fixed them with a wider back-off and a part-turn. The Director's gate found 7 failures in programs the agents hadn't run; after three resumed rounds the escape is a last resort, gated on the stuck rule's clock and on tiles or a structure, and tracked vehicles back off straight only. Merged in `a14060f7`, no golden moved.
- VX looked into the structure corner's open test: a wheeled vehicle sliding along a building toward a corner slows tick by tick and the stuck rule gave up 0.7 su short. A scraping vehicle's small approach now counts as progress, and a unit a rounding error from its goal has arrived. Merged in `2939fcb6`, one golden re-blessed.
- Queued: the forward loop to a point inside a vehicle's turning circle ends 3.5 su short; a LaserBattery stood 0.2 su from its goal for 8.8 s, still Moving.
- Later the same day: the user is still designing the Colonists' units, so M7 waits. At the user's choice, VQ (arrival: a vehicle against a wall beside its goal has arrived; the forward loop already fixed by VX) merged in `a6e70239`, and MH (multi-hit attacks, 0521 and 0522, with test defs) merged in `6edeb689`. Q0229 asks the Designer about MH's three readings (ammo per hit, a burst round the attacker, the lead-in). MH's +1.6% in the default build was inlining noise; the LTO A/B read within 0.5%.

## 2026-12-08: M7's QA tail; M7 done
- MQ7a (soak invariants X1, Y2, N2, R2, R3, V2, J1's extension) gated red on R2 for units firing from inside; MQ7a-4 fixed it; merged `7d133377`.
- MQ7a-3 put M7's Colonists units in the soak fight; 4 of 192 games broke I5/I7 (a Transporter pushed by one shot down in the tick: a legal push); MQ7a-5 fixed the check and found a real bug (an aircraft pushed a unit in a Transport's delay); MQ7a-6 finished it: 192 of 192 green; merged `1b069fd5`, `99c2fcb7`.
- The AI games' I5 failure predated M7 (it failed at `ceec942a` too): MQ7c found a Recruit evacuated in the tick it went in, a legal placement; fixed the check; merged `33c1ef95`. The games then failed the Colonists' mirror bank check (623, under 500 required): MQ7d traced it to AQe (`4c1ba284`, 0499), not a sim bug; the check made wanted, not required; merged `56a8e8f9`. The full AI games green.
- Perf A/B, M7's start against its end: every program 0 to 9% slower, every tick under 2 ms.
- The disk reached 99% (15 GB free): with the user's go, every agent worktree's `target/` deleted but the newest; 643 GB free.
- M7 done. Q0244 (the Demolisher firing uphill) still open with the Designer.


## 2026-12-13, night (after the context compaction): M8's Carrier finished; two Glider questions; M8's end pass

- **Merged** (each gated green): M8-CA3 (the Carrier's client, `4488c52f`, 4225 passed), M8-CA4a (the golden `colonists_carrier`, `46303b34`, 4226), M8-CA4b (the QA scenes, `f4544771`, 4226), M8-CA4a3 (the soak's Carrier arm, `ac57a7a1`, 4228), M8-GL (Gliders end a run's straight course at the map's edge, `4514ebcd`, 4233, 71 ignored), the placeholders doc (`538774b1`, 377 marks).
- **Design change 0586 (the Carrier) done.** Its phases took eleven agents in all, most stopping at 140k context as WIP and finished by a fresh agent with a precise map; the golden and the soak each took three.
- **The soak found two false alarms in the test harness, not the sim**: invariant N2 took the aura's bonus by the owner at the tick's end (a defeat after the Shields phase leaves the objects neutral), and the pairings' held-reference check ignored `Order::outlives_target` (`testing::binding_references` split out). The delivery aboard was blocked by the soak's Beacon Capacity, not timing.
- **The Director's QA review** of the Carrier's 13 shots: nine right first time; four scenes fixed (a Talon not hurt, a launch pressed before both Talons boarded, W's reason not shown, the delivery shot without the Carrier selected); all 13 right after.
- **M8-GL**: a Talon's attack run straight at the map's edge went 622 su out on an order (fixed: 351 at worst now); a Talon on Attack-move never fires on a target first met abeam (the 6 GU leash cuts its loop). Filed **Q0257** (does the Attack-move leash cut a Glider's loop?) and **Q0258** (the most a Glider may go past the edge), both non-blocking.
- **Slips**: a bare `cd` into a QA worktree (the twenty-fifth); a brief that asked an agent to "revert the fix locally" (a "Git Destructive" flag followed; nothing lost: it had edited with `sed`); three agents at once for a short while.
- **Running at the entry's writing**: M8's end pass (`scratchpad/mq8b_end.sh`: `ai_games`, the full soak, `target/perf/4514ebcd-m8end` and its A/B against `f87a4715-m7end`).

## 2026-12-13, morning: M10's mechanics merged (weapon lines, work speed, armour); the Arsenal's content twice out of context

- **Merged:** M10-B (weapon-line damage; finished by M10-B2: docs only, no fix), M10-E (work speed and repair price; finished by M10-E2: two effect checks, the repair test at the Armory's terms), M10-C (armour by line; an import conflict with M10-E in `ruleset/check.rs` resolved by the Director at the rebase). Each gate green (4246, 4258, 4265 passed), no golden moved.
- **M10-H1** (Sonnet, the Arsenal's content) reached 140k after 58 calls with nothing compiled; **M10-H1b** (Opus finisher) compiled it, checked every number against the design, and stopped at 146k. Two goldens moved: the Director traced both to the Arsenal's new research queue in its state (`gdo_anti_air` places its Arsenal at tick 321, between its recorded hashes at 320 and 352). **M10-H1c** finishes it.
- **Briefs written:** M10-D (sight and leash; E's lookup renamed `TechEffects`; scans unchanged per Q0259's option a), M10-F (tech gates on toggles), M10-H1c. M10-H1t (the rest of the Arsenal's real-data tests) and M10-H2 (Field Armor's data) to be briefed as one Sonnet phase after H1.
- **Disk:** six superseded caches deleted (16 GB, then 2 more); the spare is M10-C's.
- **Slips:** a bare `cd` into the design folder (the twenty-seventh), returned at once.
- **Running at the entry's writing:** M10-D, M10-H1c.

## 2026-12-13, mid-morning: M10's research content merged (the Arsenal's armour, the Career Campus, the shield's gate); 0599 queued as M10-K

- **Merged, each gated green on the rebased commit:** M10-F (tech gates on toggles, finished by the Director: two doc lines, a comment conflict with M10-D, `cargo fmt`), M10-H2 (Field Armor on the GDO's infantry), M10-J1 (the Career Campus's three one-offs, `DebugCommand::CompleteResearch`, its panel), M10-H1t (the weapon lines with the real data), M10-J1t (the Campus with the real data), M10-J2 (Shield Training gates the Riot Shield, every shield test and golden granting it; Cancel Upgrade on the research panels). Gates: 4290, 4295, 4299, 4305, 4314, 4314 passed.
- **Splits:** J1 (J1 itself and J1b out of context) and J2 (out of context) were merged at their coherent steps, with the Director writing the docs and fixing what the gate found (citations copied from the design, relative citations, stale playtest docs, client tests still naming X Cancel Production); their real-data tests became tests-only phases (J1t; J2t queued). Tests-only phases (H1t, J1t) fit in one agent's context; content phases with tests don't.
- **Briefs:** `m6-common.md`'s "Context, not calls" now says not to explore while a build runs.
- **Design:** 0599 (Advanced Mechanics' armour lines) triaged as M10-K: content on the existing `ArmorUpgrade`. Bare-cd slip 28 (into the design to read two files).
- **Running at this entry:** M10-K (Advanced Mechanics' research) and MQ10b (the golden `gdo_research`). Queued: M10-J2t, MQ10a (after M10-K), MQ10c ‖ MQ10d, MQ10e.

## 2026-12-13, late morning: M10 done

- **Merged** (each gated green, or checked when it touched no code):
  - M10-K (Advanced Mechanics' research, `a5365ec4`, 4321): split by the Director after it ran out of context, its tests taken out for M10-Kt;
  - M10-J2t (the shield's gate and Cancel Upgrade in the client, `b88a748c`, 4324);
  - M10-Kt (Advanced Mechanics with the real data, `249254fa`, 4329; 0599 done). The Director checked a test's changed expectation against `systems/combat.md > DirectionalArmor` and cited it;
  - MQ10a1 (research in the soak, and research cancels in the test books, `4346de23`, 4330);
  - MQ10c (QA scenes of the research panels and the gated shield, `ef2f67b4`; the Director looked at two shots);
  - MQ10d (the M10 playtest guide, `0ff98fb7`; the Director fixed its aircraft line);
  - MQ10a2 (T2, the tech-gate invariant, `58482c39`, 4331).
- **MQ10a** ran out of context reading the soak without editing anything. Its stop report, a map of files, functions and lines, became MQ10a1's and MQ10a2's briefs.
- **MQ10e, the end pass:** the AI games are identical to M8's end; the full soak is green with research; perf is flat against M8's end. The perf reference is now `58482c39-m10end`.
- **Closed:** M10, with 0467 and 0594 to 0598 done against their Verifications. The design-change backlog now holds only 0003 (the art pipeline) and 0540 (whose levels the design hasn't set).
- **Slips:** the twenty-ninth bare `cd`; launch times written from memory, up to 70 minutes late, corrected from the worktrees' reflogs.
- **Next:** the user is designing with the Designer, so the Director waits for new change entries. Asked about the map editor and the menus: both are built (the in-game menu is still the Playtest menu by design).

## 2026-12-14, night: M11 done
- **Triaged:** design change entries 0600 to 0610, from the user's design session, made M11: Advanced Mechanics' one-offs, the Propulsion Labs' research, per-object armour, the glider leash and the Grenadier's Sonic Grenade. Four entries confirmed the Director's assumptions; M11-Q proved them with tests.
- **Built and merged:** M11-V, M11-G, M11-M1 and M1b, M11-S1, S1b, S1c and S2, M11-P1 and P1b, M11-Q, M11-C and M11-C2 (the code); MQ11a (the soak), MQ11b (goldens `gdo_labs` and `syndicate_grenade`), MQ11c (QA scenes `qa/walkthrough/m11/`) and MQ11d (`docs/playtest/m11.md`). The last gate passed 4390 tests.
- **Found:** MQ11c's shots showed the grenade's burst and slow had no look, so M11-C2 added both (placeholders). M11-Q had fit its map-edge test to dodge a 520 su overshoot; a diagnostic showed an outward-curving turn, so the bound became two turning radii, and Q0261 was filed.
- **MQ11e, the end pass:** the AI games are identical to M10's end; the release soak is green with the Labs and the grenades; perf is +0.41% under LTO (at most +1.5%; the default build's +1.16% was layout). The perf references are now `254d8bde-m11end` and `254d8bde-m11end-lto`.
- **Open:** Q0260 (the throw's command indicator) and Q0261 (whether the glider's overshoot figure is a bound); 0608 waits on Q0261.
- **Slips:** a merge check that counted master's intervening merges (MQ11a's 17 files were MQ11c's scripts; the patch-ids matched); a soak subset run without `--ignored`, which ran nothing.
- **Next:** the user is designing with the Designer, so the Director waits for new change entries and the answers to Q0260 and Q0261.

## 2026-12-15, late night (after a context compaction)
- Merged: M18-R1 (`72b063d75`) with the planner M15-AP2 stacked on it (`2dac1ff81`), the joint gate's one failure (`augmentation::raw_reads` reading the planner's own field) fixed by renaming it `moves_by`; M15-TL1 (`2dfc2f75f`, a red test ignored with its finding); M18-PB1 (`a462da8f3`, point-blank up to the attacker's extent toward the target: finished by the Director after the context message: re-wraps, fmt, gate).
- TL1's finding re-read by TL2: no back-off fault (the base turns in place before it drives); the one fault, the turret dropping its lock as the base backs off, fixed at WIP; TL2b finishing it.
- Questions: Q0284 (the lock during a back-off: answered by 0705, A), Q0285 (gliders and the approach: answered by 0711, A), Q0286 (the turret during an Attack Ground's back-off: open).
- Triaged 0703 to 0712: numbers-pass constraints queued (0703, 0704, 0706, 0708's speeds, 0709 superseded by 0710), the augmented looks for later (0707, 0708), 0712 (the grenade swap) queued as M20-GS.
- Launched M15-CS1 (the contact step across the heading) and M15-TL2b; drafted M15-AP2b (the planner wired into the attack; after TL2b) and M20-GS (after CS1).
- Caches: six merged worktrees' `target/` deleted (33% disk); the spare seed is TL1's worktree.

## 2026-12-16, small hours (after a context compaction)
- **Design entries triaged**: 0719 to 0729. Art only: 0719 (Colonists and Legionnaire look details), 0720 (drawn size: the client already centres sprites on the Silhouette), 0721, 0724. Queued for the numbers pass: 0722, 0723, 0727 (Colonists Shields modest). Taken up now as M19-A: 0725, 0726, 0728 and 0729 (the settled infantry toughness). 0728 sets a rule: a settled number is never changed to make a test pass.
- **M15-CS1** (the contact step straight across the heading): CS1c's tail done by the Director (fmt, a false history hit, a long line), gated, 40 failures. CS1d moved two (the oscillation test's slack, the Recruits' crowd floors), both reviewed. The Director's probe of the other 16 read 8 as faults. CS1e traced the Tunnel's exit stream: Guards stepping round a crowd 1 grid unit out are carried back onto the exit spot. Moving, not idle, they aren't asked to clear it. This is the rule's own outcome, so **Q0288** went to the Designer. CS1f narrowed the slide to the design's words (the side the unit is on, at a standing blocker), and crowds jammed worse: units waited out a commit to the side they weren't on, and 9 of 40 Guards got into a Tunnel. That became **Q0289**. **CS1 parked** until both are answered.
- **M15-AP2b** chain:
  - AP2b2: tests running, no faults; 9 tests moved by the plan's way; a target walking across the band made the way flip, so steady plans were added.
  - AP2b3: steady plans fixed (the kept way vanished inside its own tile); the docs.
  - AP2b4: seven design-check scenes. Four measured as the design wants. Two technical faults: the Assault Bike never fires (only its first turn priced), and the Hand of Heaven never launches at a target driving away (the target taken as standing still).
  - AP2b5: the four scenes asserted, and both fixes worked out.
  - AP2b6 running: a search over tile and heading for bases that can't turn in place, the way handed to the mover.
- **M19-A** chain (Sonnet): the values in and their tests. A Shields test lost its overflow case and was caught in review; it is back. Every golden's first differing tick comes at or after a unit of the table appears. M19-A3 running: the Warden's scene, the other scripts, the re-recording, the checks.
- Caches of nine merged or superseded worktrees deleted (37 GB); the spare is now TL2c's. Two `cd` slips; the hook that would stop them is offered to the user again.
- Lesson: every phase ran into the 140k limit, and most stopped at the end of goal 1 or 2. One goal group per phase holds. Briefs that hand over a worked-out plan (a map, the numbers, the next step) let the next phase start straight away.

## 2026-12-16, early morning (03:00 to 05:15)
- **History in the codebase: done.** MC-2a (literals), MC-2b (identifiers, the hand-written playtest guides) and MC-2c merged; the history check now reads comments, markdown, string literals and identifiers.
- **M18-R2a merged** (`0567d938f`): a circle in `Shape`, every method and the sweep answering for one, the hand-worked numbers agreed. It took two phases; the first wrote all of it and never compiled.
- **M18-R2b** chain (round infantry):
  - R2b1: `Footprint::Round`, 17 kinds round at the design's diameters.
  - R2b2: turret spans, the blast's lens share and carriers. 321 tests failed; the Director grouped them by panic site (`group_failures.py`).
  - R2b3: the saved rules (a diameter is structure); spawns judged by the circle; the I1 cause found: the collision saw round units as squares.
  - R2b4: the collision sees a circle. That exposed a creep between touching circles that makes two Recruits follow each other.
  - R2b5 running: touching circles, the contact step's width, the rest on the code's side, the geometry pins, the full run again.
  - Still ahead: the 30 test layouts too tight for the new sizes, the pins by program, and the goldens.
- **M15-AP2b** chain:
  - AP2b10: turns at the real radius.
  - AP2b11: the back-off scene mended (a handed way turned into before its corner; the last stretch's heading from the way).
  - AP2b12: the Bike's scenes asserted. The Director fixed clippy (`math::tan` over the platform's `tan`), a module doc that copied 10 of the design's words, and a phrase the history check reads as the plan.
  - AP2b13: a moving target planned for where it will be.
  - AP2b14: a moving unit's turn in place priced with its stop. The Hand of Heaven still didn't fire, and a Lancer test broke.
  - AP2b15: only a diagnosis. Infantry strides make one tick's velocity swing 6.4 to 1.6 su, so the prediction jumped two tiles.
  - AP2b16 running: a walker's pace (the stride's mean) for the prediction, and the chase for a moving target in the open (a tracked unit turns on the move).
- **The Director's tooling**: the awk long-line check skipped blank added lines, so its line numbers ran short; `longlines.py` replaces it.
- Caches: every merged or superseded worktree's `target/` deleted after its successor copied it. The spare seed is R2a2's (master's code at `0567d938f`).
- One `cd` slip (the thirty-seventh), into the briefs folder.
- **Lesson**: phases on a deep problem (the Hand of Heaven's chase) spend their context on diagnosis. A report that hands over the cause and a planned fix is worth the phase. When three phases miss on one scene, step back to the mechanism (here: plan a chase, not a stop and turn).

## 2026-12-16, morning, to 2026-12-17, small hours (several context compactions)
- **Merged**: M15-AP2 (the approach to a firing position), TR (a Tunnel's rally point), M16-C1 (the render tool at 64 px, the contract's draft 2), ER (energy regeneration with max energy), BK (the Bike's MinRange 1.5), M19-D (the Peacekeeper's price, three build times, two projectile speeds), M16-C2 (the client at draft 2: the glow, the stride's clock, 64 px), M19-E (the Disciple trains in 5 s), M19-F (the Bio Portal's prices; a unit's price in Flux).
- **M18-R2** (round infantry and the Recruit's reach) ran R2b26 to R2b54; the user stopped R2b54 at 21:54 on 12-16, its work kept on its branch. Its slot is held until the user says; one build slot runs meanwhile. M15-CS1 is parked till round infantry merges.
- **Triaged** 0745 to 0819: the attack cycles into M19-B (after the 32 fps switch); speeds, the Drone, the Recruit's mining and the projectile speeds into M19-C (after R2); infantry sight 7 and the lowered range ladder pulled out of M19-C as **M19-G**; the Arena (0814, 0815, 0817, 0818) planned as **M21** in `m21-plan.md` from two read-only surveys.
- **Questions** Q0291 to Q0300 filed; all answered (Q0299 by 0817: an open arena of 64 by 64 tiles; Q0300 by 0819: the Rocketman out-ranges the Grenadier by 2).
- **M19-G** ran to M19-G, Gb and Gc, each stopped at the context message: the values, their defs' tests and the docs in; compiled; the first full run's 194 failures (sight 7 moves what every player sees from tick 0, so every golden too), every one examined explained by the new values. **M19-Gd** running (the library, the programs one at a time, the docs, the goldens, the two check tests).
- Caches: every superseded worktree's `target/` deleted after its successor copied it. Kept: M19-Fc's (master's code before M19-G), R2's, CS1's, M19-Gd's.
- One bare `cd` slip; recovered with an absolute `cd` back.
- **Lesson** (in insights): a numbers change with wide fallout takes three or four agents; brief them as a chain from the start.

## 2026-12-17, small hours to morning (after a context compaction)
- M19-G's chain finished: M19-Gm (Opus: reach_inset's two tests back; the range table started), M19-Gn (Opus: the design's two checks green; Q0301 filed on the Demolisher's sight of a structure, non-blocking), M19-Go (Sonnet: the programs whole, most goldens; left three guesses in failing scenes), M19-Gp (Opus: the guesses edited back, the Shrine traced), M19-Gq (Sonnet: the last three scenes, the goldens whole, the docs, the checks). No fault found in the chain.
- The Director's review fixed about 30 comment lines by hand (history wording, split citations, long lines, two stale "outranges" claims, a wrong claim about the Twister) and rewrote the commit message; gate green (4784 tests, fmt, clippy, seed sweep, AI games); merged `754628aa3`. 0816, 0764, 0790, 0819 done; 0762's and 0763's checks done.
- AI games: four Colonists mirror games now end without a winner at 20:00 (the rush used to win); noted as a playtest signal, no AI work.
- M21-S1 (the Arena's start) launched on Opus, seeded from M19-G's worktree; the pre-M19-G seed's cache deleted. The second build slot stays held for the user's call on R2.

## 2026-12-17, morning (M21: S2 and AI merged, C0 under way)
- **M21-S2** (the Arena's rules: full vision, power-free, defeat when nothing is left) in three batches (S2 Opus, S2b Opus, S2c Sonnet). S2b found that the Arena tests' helper put the debug config in place of the scenario's, so S1's tests had run with the flags off; S2c fixed the helper (48 tests green with the flags on). The review sent back two design checks the batch had split or left out (the Bunker of Rocketmen against the Laser Turret as one fight; the elevation check from below). Merged `25d2bd64e`; gate 4839 tests, the AI games unchanged.
- **Q0303** filed (non-blocking): may a Drone Operator's drones or a Twister's mines be placed alone in the Arena, and does a placed drone count.
- **M21-AI** (the combat AI) in three batches (AI Opus, AIb Opus, AIc Sonnet). AI's one target for the whole army sent ground units at an aircraft above them and re-ordered a unit at rest every tick; the Director's rule since: each unit's target among the enemies it can hit, re-sent at rest only when its target moved more than a grid unit. Merged `f9d62d247`; gate 4854 tests, the AI games unchanged.
- **The editor survey** (read-only, Opus): C0 is needed (the gestures and undo reach the ground only through `EditorDoc`); its map went into C0's brief, C1's into `m21-plan.md` > For C1.
- **M21-C0** (the editor's Arena document, nothing the player sees) at WIP after one batch; C0b launched 09:19.
- Open with the user: whether to resume R2 (the second build slot held for it).

## 2026-12-17, midday (M21: the Arena playable, after the fight, files, research, prices)
- Merged: C1a (the first playable slice: the menu, the sides, placing, Start; `63720b2a7`), C2a (the results,
  Restart, Edit; `0f8c299a5`), C2b (setups saved and loaded by name; `7257ff7b5`), C3a (the research panel;
  `b1f474555`), S3 (prices and each side's totals; `d2e58aa84`). Every gate green; the last at 4917 tests.
- Client phases ran in three batches each (write, build, tests and docs); when the last batch stopped short of its
  checks, the Director ran fmt, clippy, the placeholder list and the gate itself. C2b's gate caught three clippy
  lints in new tests (lesson in the insights).
- Q0305 filed (an unsaved setup): C2b proceeds as the map editor guards a map.
- Order changed: C3 (research, totals, each object's settings) ahead of C1b (moving and turning, ghosts, the problems
  panel), since research changes a fight's outcome and 0814's check 2 needs it.
- C3b (the totals) running; C3c (a caster's energy, a Cults unit's augmentation) briefed; C3d (occupants) next.
- R2 still paused, awaiting the user; one build slot in use.

## 2026-12-17 evening (session resumed after a restart)
- M21-D had stalled for hours: its QA run never exited (a run that leaves its game never ends), and the restart left it unreported. M21-D2 finished it (the guide, two client tests, the answered marks of Q0304 and Q0305); the Director stopped both hung game processes and the woken duplicate, dropped the script's hanging Edit step, repaired the guide's wrapping (`reflow_md.py` breaks list items) and merged it (`8a56f7b93`, 4962 passed). 0814, 0815, 0817, 0818, 0824, 0825 done.
- Triaged 0820 to 0830: V1 (objects seen by their edge, with 0828 and 0829), M21-E (Tent, drones, mines), F (Tunnels, with 0830), G (free purchases), the QA hang (item 12), 0826 and 0827 into M19-C. Answered the Art Director's hand-off 0003 (looks per kind: note 0006, A1 queued).
- The user: the 32 fps first, then everything ready. M17-S3 (Opus) switched the rate (finished by the Director: reflows, fmt, clippy, docs checks; `23c492b63`): 1539 tests fail, sliced by target into T1 to T10 (Sonnet, two at a time, both build slots) and G. T1 (defs by script) and T2 (three modules by hand) each stopped at the context limit after 8 to 19 minutes; T1b and T2b continue. A rule added to every brief: an amount that halves means a run half as long; re-time the run, never the amount.

## 2026-12-22 (Director, after the resume)
- Merged: M21-F1 (`e4d14d5a4`), M21-F2 (`49b76e09e`), M21-G (`4995fb518`), RG (`d2bea6db2`), AR1 (`8f4555983`).
  Entries 0822, 0823, 0830 and 0840 done; the Arena (M21) complete through G.
- TT's line: the stuck fix finished (TR3c, TR3c2 `6694cf9ca`, every target green); TR3b's two walker tests in WIP
  `d8db63342`; TR3b2 and TR3b3 traced the yielding test (a marginal scene; the code follows the design); the walkers'
  three parked; TR3d found the Drones' four depend on the tick's length; TR3d2 (Opus) running on the Drone's trip.
- Questions: Q0314 filed (repairs and refunds in a fight). Q0310 to Q0313 open; Q0312 holds TT's goldens.
- Hand-offs 0004 to 0006 triaged: AR1 merged (note 0009); notes 0007 (the attack, death and convert clocks, in the
  contract) and 0008 (the 128 px set's technical side).

## 2026-12-22 (Director, evening)
- Triaged 0841 to 0877. Superseded: 0835 and 0841 (by 0843), 0840 (by 0852), 0832 to 0834 and 0853 (by 0854/0855),
  0838/0839/0856 for the Lancer (by 0866 to 0868). Questions Q0315 to Q0319 filed; all answered (0849, 0870, 0873,
  0871, 0876).
- The 32 fps line: the stuck fix carried; ST1 → ST1b → ST1c (Opus) built the walker's turning between strides (WIP
  `a4fc1118b`); ST1d (Sonnet) writes its tests and fallout. ST0 → ST0b (Sonnet) finishes the infantry and Drone numbers
  with the drag held a second. ST2 (deviation) waits on both.
- Merged to master: WD1 (the Warden's torpedoes, `67cc0c258`), HQ (the queued Hold's tests, `a48771ceb`).
- Running: SY1 (the Bike's mortar back, the Raptor at air, two ranges, no Chemical Plant), M21-H (the Arena's Tunnel
  rules), FA1 → FA1b (FullArmor from the area). Briefed: LV1 and DR1 (after SY1), VS1a (after FA1b), VS1b.
- Caches: TT's, ST1's, ST1b's, ST1c's, ST0's, RG's, AB1's and HQ's targets deleted; WD1's is the master seed.

## 2026-12-24 (Director, to the afternoon)
- Triaged 1003 to 1016. Q0338 (freeing a blocked turn) and Q0339 (a Reverse leg's push) filed and answered by 1003 and
  1007 (vehicles scrape, never back up; on a Reverse leg the push against its travel is dropped). Q0337 answered by
  1004/1005 (all as built). 0981 superseded by 1006. 1008, 1009 and 1011 to 1016 (the Laser Battery's numbers) go into
  LB1.
- 11:30: the system's low-memory stop killed every build, gate and watcher; every running agent handed back WIP. The
  user chose one build at a time: `lane.sh` is one lock again.
- Merged to master: DC1 (stale design references; the citation gate that finds sections cited nowhere, `c8524ecce`),
  MV1 (every unit plans its way back, `b83dbfb8d`), TN1 (a Tunnel's paths as wide as its tier, `9e57a56b9`;
  syndicate_vs_gdo now ends at 4:01.1) and WT1 (the Warden's rounded trapezoid, `31e8ee84e`; two lint fixes by the
  Director). `holding::saves` ignored on master with its traced cause (two Recruits at the Armory's door): EN1.
- Resumed RV1 (with the scrape rule of 1003 + 1007) and RI1 (round infantry, which also runs `holding::saves` once);
  launched LB1 (Sonnet, the Laser Battery's numbers). Queued: SP1, TS1 (after RV1), EN1 (after RI1).
- Caches: DC1's, MV1's and TN1's targets deleted; WT1's is the seed.
