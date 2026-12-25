# 1052 — Prospector and Outpost: lore and look

- **Date**: 2026-12-25T06:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (new Lore and Look paragraphs); `factions/gdo/structures/outpost.md > Look` (new)

## What changed and why
The user gave the Prospector's lore and look. This starts its pass in the treaded-vehicle numbers review.

**Lore** (not its gameplay use):
- **Military-grade**, not a contractor build, like the Artillery Rig.
- Under a **closed shell** it is loaded to the brim with **electronics that run the Outpost** once deployed.
- No weapons, and no need to look fancy.
- Its equipment is extremely valuable, so it is **well armoured** but still **expects an escort**.

**Look** (look only):
- **Prospector**: a closed shell on treads, plain and functional, **relatively clean, metallic, maybe a little rusty**, with a **small cockpit for the driver**.
- **Deploying**: the **shell opens up** as it becomes the Outpost.
- **Outpost**: a **relatively low-to-the-ground** structure, the Prospector opened up with its electronics exposed.

## Implementation impact
- No gameplay change.
- **For the Art Director**: the Prospector and the Outpost now have a look. The Outpost reads as the Prospector opened up (deploy animation: the shell opens), low to the ground, on its 3 × 3 footprint.
- The Prospector's size (still the 64 × 48 placeholder) is set later in its pass, so the model's proportions should wait for it.

## Verification
- The Prospector reads as a plain, closed, armoured shell on treads with a small driver's cockpit and no weapon.
- Deploying, its shell visibly opens into a low Outpost.
