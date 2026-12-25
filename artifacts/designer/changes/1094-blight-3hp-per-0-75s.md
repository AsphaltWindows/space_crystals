# 1094 — Blight Payload: 3 HP every 0.75 s

- **Date**: 2026-12-25T14:05:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Blight Payload); `systems/mechanics/blight.md > The patch` (overlap example)

## What changed and why
The user set the Blight Payload's poison to **3 HP every 0.75 s**, i.e. **4 HP per second** (was 3 HP per second).

Designer arithmetic, with the patch still at 96 su:
- a light infantry unit hit squarely at landing carries about 1.7 s of Blight, about 7 HP;
- walking 3 grid units through a fresh patch gives some 13 s, about 53 HP;
- a 3 × 3 building wholly inside gets about 85 s, about **339 HP**, the patch's ceiling.

## Implementation impact
- The poison ticks **3 HP every 0.75 s** while an object's blight timer runs. It still goes straight to HP, ignoring armour and bypassing Shields.
- **Tick details still being settled with the user**: when the first tick falls, and whether a timer ending between ticks deals a partial tick. Until then, treat it as a continuous 4 HP/s.
- The patch size (still 96 su) and lifetime (12 s) are still placeholders under review.

## Verification
- A poisoned object loses 3 HP every 0.75 s for as long as its blight timer runs.
