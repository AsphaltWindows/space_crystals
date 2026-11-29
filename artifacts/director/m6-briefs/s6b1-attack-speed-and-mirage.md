# Task S6b1: Attack speed, Metabolism and Inspire as percentages (0455); Mirage copies buffs, and Shift+F queues (0464)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 80 tool calls, a hard limit.**

- **This is the first half of the plan's S6b,** the second answer sweep (`artifacts/director/plan.md`: the queue's S6b line, and the change table's rows 0455 and 0464). S6b2 does 0459, the 0456 and 0457 marks, and a client bug.
- **Two parts.** Commit each as its own finished step, Part 1 first: Part 2's test is written against Part 1's Inspire.

## Start
- **Take R8's work:** your worktree is fresh from master. R8 (one HP restoration module) changed `buffs.rs` and is in the Director's gate, so `git reset --hard worktree-agent-a92b61c6c9539c7b3`. If the Director fixes R8 in the gate, he rebases your work at the merge.

## Part 1. Design change 0455 (answers Q0180): Metabolism and Inspire become percentages; one rule for attack-speed frames
Read `artifacts/designer/changes/0455-attack-and-movement-speed-percentages.md`, and the docs it lists:
- `systems/combat.md > AttackSpeed` (new): all of it;
- `factions/cults/augmentation.md > Increments` (the Metabolism increment, and who counts as unarmed);
- `factions/cults/units/prayer_mobile.md > Abilities > Inspire` (Stacks) and `> Placeholder stats` (Inspire).

**What changes:**
- **A Metabolism increment** gives **+15% movement speed** (MaxSpeed). For unarmed units, today only the Recruit, it also gives **+15% attack speed**. Increments add, from −45% (−3) to +90% (+6).
  - This replaces +0.5 su/frame and −1 frame of FiringDuration per increment.
  - The other infantry get only the movement part, as before: the Militant and the Gunner, which are armed, and the Disciple, which has no attack.
- **Inspire** gives ×1.25 movement speed to every own infantry unit, and ×1.25 attack speed to Recruits. It multiplies after the augmentations.
  - This replaces M5-N11's +1.5 su/frame and its cycle × 0.75 (with its rounding, Firing-only, and no floor).
- **The factor** = (1 + 0.15 × net Metabolism increments) × (1.25 if inspired).
  - **MaxSpeed** = base × factor, unrounded.
  - **The attack cycle** (Aim + Firing + Cooldown + Reload) = base cycle ÷ factor, **rounded once, to the nearest frame, halves up**.
  - **The phases share the new cycle in proportion to their base lengths.** Minimums: Firing at least 2 frames, and Aim, Cooldown and Reload at least 1. A phase at its minimum passes the rest of the change to the others. The shortest cycle is 5 frames.

**How the phases share the frames is the Director's call** (0455: "as long as they sum to the rounded cycle"). Build it this way, and cite it as the Director's choice in the code:
1. **The cycle, in integers.** Write the factor as a fraction: (100 + 15n)/100, times 5/4 if inspired. Then cycle = round-half-up(base cycle × 100 × 4 ÷ ((100 + 15n) × (5 if inspired, else 4))), done in integers: `(2 × num + den) / (2 × den)`. No floats here: the halves must round up exactly, and the sim is deterministic.
2. **Minimums first.** A phase whose exact proportional share is below its minimum gets its minimum and leaves the share-out. The others share the frames left, in proportion to their base lengths. Repeat until no share falls below its minimum.
3. **Largest remainder.** Each remaining phase gets the floor of its exact share. The frames left go one each to the phases with the largest remainders. On a tie, the earlier phase wins: Aim, Firing, Cooldown, Reload. Exact shares and remainders are integer fractions too.

**Worked examples** for your tests (the Recruit's base is 2/8/1/1 = 12):
- **+6 Metabolism, inspired, cycle 5:** the shares are 0.83/3.33/0.42/0.42. Aim, Cooldown and Reload are below 1, so each gets 1. Firing gets the other 2, which is its minimum. Result: 1/2/1/1.
- **0 Metabolism, inspired, cycle 10:** Cooldown and Reload (0.83 each) get 1 each. Aim and Firing share 8 as 1.6/6.4: floors 1/6, and the frame left goes to Aim (0.6 beats 0.4). Result: 2/6/1/1.
- **−3 Metabolism, cycle 22:** the shares are 3.67/14.67/1.83/1.83, none below its minimum. Floors 3/14/1/1 leave 3 frames: one each to Cooldown and Reload (0.83), and one to Aim (0.67, tied with Firing, and first). Result: 4/14/2/2.

**Where** (the refactors may have moved these: find them by name):
- the augmentation module and its augmented stats (M5-N1a) for the increments;
- `buffs.rs`'s `inspired` and the Prayer-mobile's def for Inspire;
- one shared function for the frames, which both use. It doesn't belong to either: `combat` is a good home. A later attack-speed effect should be one more term in the factor.

**Numbers:** 15%, ×1.25 and the minimums are def numbers or tunables, by m6-common's checklist (T101), each with its citation. 0455's are placeholders.

**Acceptance (0455's Verification):**
1. **The Recruit's cycle table,** every row, plain and inspired: −3: 22 (17); −1: 14 (11); 0: 12 (10); +2: 9 (7); +4: 8 (6); +6: 6 (5). Assert the phases too, and that they sum to the cycle.
2. **MaxSpeed:** a Level 2 Improved Metabolism Recruit moves at 7.6 su/frame, and at 9.5 inspired. A plain Militant inspired moves 25% faster.
3. **An armed unit's attack** is unchanged by Metabolism and by Inspire: a Militant's cycle with +6 Metabolism, inspired, is its base cycle.
4. **The tests pinning M5-N11's Inspire placeholders** (×0.75, Firing-only, no floor) are rewritten to 0455, citing it.

**Goldens and the computer players:**
- A golden with an augmented Recruit, or an inspired unit, may move.
  - Check that only 0455 moved it, say which, and re-bless it.
  - Report any golden that moves without one. None should.
- If any of the computer players' test rows (`sc_ai`) moves, say which and why. The Cults' computer player may augment Recruits or cast Inspire.

## Part 2. Design change 0464 (answers Q0188): Mirage copies the parent's buffs, and Shift+F queues
Read `artifacts/designer/changes/0464-mirage-copies-buffs-and-shift-queues.md`, and `factions/cults/units/disciple.md > Spells > Mirage` as it stands (its "Health" and "Shift-queueing" lines). M6-CM built Mirage on two assumptions, which 0464 changes. Read CM's Built entry in `artifacts/director/plan.md` first.

**1. Illusions copy the parent's timed buffs.**
- "Each timed buff the parent has at the cast (e.g. Inspire, a Shrine's regeneration) is copied to every illusion **for the time it has left**, so they keep matching it."
- Every `Buff` is timed (`buffs.rs`: `{ ability, until }`), so a copy keeps the parent's `until`. Copy them where `Sim::cast_mirage` (`sim/mirage.rs`) makes the illusions.
- Part 1 makes Inspire a percentage. Write this test against the rule as part 1 leaves it.

**2. Shift+F queues a Mirage step.**
- Today Mirage is an ability (`Command::Ability(Ability::Mirage)`, `sim/modes.rs`'s `use_ability`), cast at once, and Shift is ignored.
- **Plain F is unchanged:** it casts at once, and ends a Shroud channel.
- **Shift+F adds a Mirage step to the unit's order queue.** For example, a Move and then a Shift+F cast on arrival.
  - When its turn comes, it casts if the unit has enough energy.
  - If not, it is dropped "with the usual refusal feedback". Reuse M6-GA's `SimEvent::OrderDropped` path if it fits, and say what the player sees.
  - The step takes no time: the queue goes on to the next order in the same tick, or the next.
- **Behind a Shroud channel,** a queued Mirage waits for the channel to end, as every Shift-queued order does. The doc notes that in practice it is cast from Shroud with plain F. Don't add a special case.
- **The gate at the press:** it refuses an illusion's Shift+F as it refuses F (`IllusionsCantCast`). Whether it refuses a Shift+F for too little energy *now* is the doc's "when its turn comes" question: accept it at the press, and check the energy when its turn comes.
- **How the step is modelled is your call.** A new `OrderKind` (say `OrderKind::Mirage`) goes in the order registry (`orders/registry.rs`) with the next hash tag there. The client's Shift+F must send it.
- **The controls doc:** regenerate it (`UPDATE_DOCS=1 cargo test -q -p space_crystals --test game playtest_docs::controls`).

**Acceptance (0464's Verification):**
1. Inspire a Disciple, and cast Mirage 4 s later. All five move at the inspired speed, and the illusions' buff ends in the same tick as the parent's.
2. Order a Move, then Shift+F. Mirage casts when the Disciple arrives.
3. With too little energy at that point, nothing is cast, and the player gets the refusal feedback.
- Also: plain F during a Move still casts at once; a Shift+F given by an illusion is refused; and `cults_mirage` doesn't move. If it does, say why.

## Hash tags
State that is hashed must hash the same as before; new state hashes only while present. A new `OrderKind` or other tag takes the next above the highest in its namespace, as you find it in the code. Name it in your report: if another phase takes the same number first, the Director renumbers at the merge.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **R9** (one garrison holder; the Bastion's garrison): `holding.rs`, `combat/occupants.rs`, the Cults' Bastion def. You both touch the Cults' units: keep to your parts.

## Don't
- **S6b2's parts:** 0459 (the Tunnel's exit), the 0456 and 0457 marks, and `shroud_view.rs`.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once a part's tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the augmentation, buff, Inspire, Mirage and Cults tests (`grep -lE 'augment|buff|inspire|mirage|cults' crates/sim/tests/sim_*.rs`);
- `cargo test --workspace --test sim_golden`, `cargo test -p sc_ai`, and `cargo test -p space_crystals` (Shift+F, the controls doc);
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Report
At most 8 lines:
- 0455: the factor, the frames' share-out, the table, MaxSpeed, and what moved (goldens, computer-player rows);
- 0464: the buff copy, how the Mirage step is modelled, its hash tag, and the feedback when it is dropped;
- placeholders for the Director to file as questions, and anything left.

Commit in your worktree: `S6b1: attack speed, Metabolism and Inspire as percentages (0455); Mirage copies buffs, Shift+F queues (0464)` (or one commit per part). Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
