# 0687 — Every number is a placeholder unless marked settled; garrison compensations

- **Date**: 2026-12-15T16:40:00-05:00
- **Answers**: —
- **Docs**: `README.md` (new paragraph "Numbers are placeholders"); `factions/cults/structures/garrison.md` (Range bonus); `factions/cults/units/bastion.md` (Weapons inside; Range)

## What changed and why
**1. Placeholder rule** (user, 2026-12-15). **Every number in the design docs is a placeholder until the numbers pass, unless it is marked "settled"**, with who settled it and when.
- This includes numbers the user gave, which were mostly given "for now", and every size, speed, timing and cost.
- Existing "placeholder" and "designer reading" notes stay. But a number with no note is **not** settled.
- Rationale (user): the Art Director must be able to tell what not to build on yet. For example, it shouldn't make walk animations timed to infantry strides while StrideCycle and StridePattern are still to be tuned. Marking the few settled numbers is more reliable than marking hundreds of placeholders.

**For the Art Director, specifically:**
- Don't build anything that depends on an exact number until that number is settled. Examples:
  - walk-animation timing (StrideCycle 0.5 s, StridePattern 40/10/40/10 and TurnRate are all placeholders);
  - exact sizes (Silhouettes, including the new round infantry from 0683, and building footprints);
  - effect durations.
- Proportions and general looks can go ahead.
- If you need a number pinned sooner, ask with an `ANNNN` question.
- **No number is marked settled today.**

**2. Garrison range compensation** (user, 2026-12-15; follows 0683, where Range moved to be measured from the garrison's centre):
- **Cults Garrison**: Recruits get **+1**, the compensation only. This confirms my earlier reading. Militants and Gunners get +2, unchanged since 0683.
- **Bastion**: Militants and Gunners get **+1.4375 grid units**: the old +1 plus 28 su (half its 56 su width). Straight out of its sides they reach as far as before; out of its front and back about 0.125 GU less.
- **Bastion, Recruits**: **+0.4375**, the compensation only. This is my reading, by analogy with the Garrison.

## Implementation impact
- **Placeholder rule**: no code change. It governs how both the Director and the Art Director read numbers.
- **Bastion occupants' range bonus**: Militants and Gunners 92 su (1.4375 GU); Recruits 28 su (0.4375 GU). Measured from the Bastion's centre.
- **Cults Garrison**: Recruits +1 GU, as 0683 already said. Now confirmed by the user.

## Verification
- A Militant in a Bastion fires at a target out of the Bastion's side at the same reach as before 0683: its Range + 1 GU from the Bastion's edge.
- A Recruit in a Bastion reaches 0.4375 GU beyond its Range, measured from the Bastion's centre.
