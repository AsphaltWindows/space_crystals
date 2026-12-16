# 0719 — Colonists and Legionnaire look details

- **Date**: 2026-12-16T05:03:27Z
- **Answers**: —
- **Docs**: `factions/colonists/overview.md > Look (species)`; `factions/colonists/units/legionnaire_sabre.md`, `legionnaire_rifle.md` (Sabre / Rifle and Look notes)

## What changed and why
The user answered the Art Director-oriented questions:
- **Height**: a little taller than humans, by natural size; their armour doesn't add much. Syndicate infantry are also taller, through cybernetics and exoskeletons.
- **Head**: has a mouth; the eyes can glow a bit, sometimes. Skull shape is still open.
- **Tail**: somewhat long and functional, matching or slightly exceeding arm's reach. Not as long as Frieza's.
- **Crystals and psionics**: clean and controlled, with some glowing veins showing.
- **Suits**: sleek and form-fitting, like StarCraft Zealots. No recognisable branding; just futuristic.
- **Legionnaire weapons**: **two separate weapons**.
  - **Sabre**: two-handed, curved, an energy blade that switches off when it converts.
  - **Gun**: holstered in Sabre form. Bulky, not too long but thick, like a Halo Covenant launcher.

## Implementation impact
None in code. For the Art Director: species and Legionnaire brief. Both forms share one body and suit; the sabre and gun swap between hands and holster. The Weapon Conversion time is when the swap animation plays.

The tail may reach past the unit's 41 su footprint, which ties to A0001 part 2 (drawn size against the Silhouette), still open with the user.

## Verification
—
